import assert from 'node:assert/strict';
import { chromium } from 'playwright-core';
import { preview } from 'vite';

const server = await preview({ preview: { host: '127.0.0.1', port: 0 } });
const browser = await chromium.launch({ channel: process.env.UI_BROWSER || 'msedge' });
try {
  const page = await browser.newPage({ viewport: { width: 1024, height: 640 } });
  page.setDefaultTimeout(3000);
  await page.addInitScript(() => {
    window.isTauri = true;
    window.requests = [];
    window.matteStatus = 'missing';
    window.__TAURI_INTERNALS__ = {
      transformCallback: () => 1,
      invoke: async (command, args, options) => {
        switch (command) {
          case 'plugin:event|listen': return 1;
          case 'library_entries': return window.saved ? [window.saved] : [];
          case 'library_thumbnail': return window.png;
          case 'save_to_library':
            window.saved = { id: 'saved', name: args.name, favorite: false, tags: [], imported_us: 0 };
            return;
          case 'save_status': return ['safe', ''];
          case 'document_status': return window.saved ? ['safe', ''] : ['private', 'Discard private photo?'];
          case 'reopen_project':
            if (args.id !== window.saved.id) throw 'Unknown project';
            return window.png;
          case 'result_preview': return window.png;
          case 'export_photo':
            window.exported = args;
            return 'PNG saved.';
          case 'model_catalog': return ['general', 'portrait', 'lite', 'matte'].map(id =>
            ({ id, label: id, refinement: id === 'matte', references: [] }));
          case 'model_status': return ['https://example.invalid', 10, args.model === 'matte' ? window.matteStatus : args.model === 'portrait' && !window.downloaded ? 'missing' : 'verified', false, '0'.repeat(64)];
          case 'download_model': window.downloaded = true; return;
          case 'nvidia_status': return ['Unavailable', 0];
          case 'open_photo':
            window.importName = options.headers['x-library-name'];
            return window.png = args;
          case 'process_photo':
            window.requests.push([args.model, args.edge, args.cpu]);
            if (window.matteStatus !== 'verified' && args.edge === 'matte') throw { message: 'Check the refinement weights.', recovery: 'matte' };
            window.candidate = args;
            return true;
          case 'processing_preview': return window.png;
          case 'accept_processing':
            if (args.commit) window.active = window.candidate;
            return args.commit;
          case 'refine_photo':
            window.requests.push(['cached', args.edge, args.cpu]);
            window.active.edge = args.edge;
            return window.png;
          case 'edit_photo': {
            if (args.action === 'undo') {
              window.erased = false;
              return window.png;
            }
            if (args.action !== 'erase' || !args.points.length) throw 'Expected an erase stroke';
            window.erased = true;
            const ctx = document.createElement('canvas').getContext('2d');
            ctx.fillStyle = 'rgba(255,0,0,.5)';
            ctx.fillRect(0, 0, 300, 150);
            ctx.clearRect(120, 45, 60, 60);
            const blob = await new Promise(resolve => ctx.canvas.toBlob(resolve));
            return blob.arrayBuffer();
          }
          case 'edit_state': return {
            width: 300, height: 150, segmenter: window.active.model, model: window.active.model,
            edge: window.active.edge, device: window.active.cpu ? 'CPU only' : 'CPU fallback · CUDA unavailable',
            settings: [0, 0, 0], corrected: !!window.erased, run: null, undo: !!window.erased, redo: false, reset: !!window.erased,
          };
          default: throw Error(command);
        }
      },
    };
  });
  await page.goto(server.resolvedUrls.local[0]);
  const panel = page.getByRole('complementary', { name: 'Processing' });
  const model = panel.getByRole('combobox', { name: 'Next model' });
  await panel.getByText(/GPU unavailable/).waitFor();
  await panel.getByText(/lower memory/i).waitFor();
  await model.press('p');
  await panel.getByText(/people and hair/i).waitFor();
  await panel.getByText(/Download Portrait/).waitFor();
  await panel.getByRole('button', { name: 'Manage models' }).press('Enter');
  await page.getByRole('tab', { name: 'Models', selected: true }).waitFor();
  await page.getByRole('button', { name: 'Download', exact: true }).press('Enter');
  await page.getByText('Verified · SHA-256').waitFor();
  await page.getByRole('dialog').getByRole('button', { name: 'Close' }).press('Enter');
  await page.getByRole('dialog').waitFor({state:'hidden'});
  assert.ok(await panel.getByRole('button', { name: 'Manage models' }).evaluate(el => el === document.activeElement));
  await panel.getByText(/Download Portrait/).waitFor({ state: 'hidden' });
  const edge = name => panel.getByRole('button', { name, exact: true });
  await edge('Fine detail').press('Enter');
  await panel.getByText(/Use Standard or Clean edges/).waitFor();
  await edge('Soft edges').press('Enter');
  const png = await page.evaluate(() => {
    const ctx = document.createElement('canvas').getContext('2d');
    ctx.fillStyle = 'rgba(255,0,0,.5)';
    ctx.fillRect(0, 0, 300, 150);
    return ctx.canvas.toDataURL().split(',')[1];
  });
  await page.locator('input[type=file]').setInputFiles({
    name: 'synthetic.png', mimeType: 'image/png', buffer: Buffer.from(png, 'base64'),
  });
  await edge('Remove background').press('Enter');
  const expected = [];
  for (const id of ['portrait', 'general', 'lite']) {
    if (id !== 'portrait') await model.selectOption(id);
    expected.push([id, 'alpha', false]);
    await panel.getByText('Showing · ' + id + ' · CPU fallback · CUDA unavailable').waitFor();
    if (id === 'portrait') await page.evaluate(() => window.matteStatus = 'verified');
    for (const [name, value] of [['Standard', 'standard'], ['Clean edges', 'clean'], ['Fine detail', 'matte'], ['Soft edges', 'alpha']]) {
      await edge(name).press('Enter');
      await edge(name).and(page.locator('[aria-pressed=true]')).waitFor();
      expected.push(['cached', value, false]);
    }
  }
  assert.deepEqual(await page.evaluate(() => window.requests), expected);
  const save = page.getByRole('button', { name: 'Save PNG' });
  const footer = page.getByRole('contentinfo');
  const canvas = page.locator('canvas');
  const visibleBottom = (await footer.boundingBox()).y;
  for (const control of [save, canvas, edge('Run again')]) {
    const box = await control.boundingBox();
    assert.ok(box.y + box.height <= visibleBottom);
    assert.ok(await control.evaluate(el => {
      const rect = el.getBoundingClientRect();
      return el.contains(document.elementFromPoint(rect.left + 5, rect.bottom - 5));
    }));
  }
  const image = await canvas.boundingBox();
  assert.ok(image.x + image.width <= (await panel.boundingBox()).x);
  // A brush change must leave the photo in place, even in a scrolling panel.
  await page.getByRole('button', { name: 'Mask', exact: true }).click();
  const center = () => canvas.evaluate(el =>
    [...el.getContext('2d').getImageData(el.width / 2, el.height / 2, 1, 1).data]);
  for (const [background, zoom] of [['Checkerboard', '100%'], ['White', '125%']]) {
    if (background === 'White') await canvas.press('=');
    await page.getByRole('group', { name: 'Canvas controls' }).getByText(zoom).waitFor();
    await panel.getByRole('group', { name: 'Preview background' }).getByRole('button', { name: background }).click();
    await edge('Erase').click();
    assert.deepEqual(await canvas.boundingBox(), image);
    assert.deepEqual(await center(), [128, 128, 128, 255]);
    await canvas.hover();
    await page.mouse.down();
    assert.deepEqual(await center(), [0, 0, 0, 255]);
    await page.evaluate(() => window.dispatchEvent(new Event('blur')));
    await page.mouse.up();
    assert.deepEqual(await center(), [128, 128, 128, 255]);
    await edge('Pan').click();
  }
  await page.setViewportSize({ width: 320, height: 240 });
  assert.ok((await panel.boundingBox()).y >= (await canvas.boundingBox()).y + (await canvas.boundingBox()).height);
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  await save.click({ trial: true });
  await panel.getByRole('group', { name: 'Preview background' }).getByRole('button', { name: 'Black' }).press('Space');
  const tools = panel.getByRole('group', { name: 'Painting tools' });
  await tools.getByRole('button', { name: 'Pan', pressed: true }).waitFor();
  assert.ok(await panel.getByLabel('Diameter').isHidden());
  await tools.getByRole('button', { name: 'Erase' }).press('Enter');
  await page.keyboard.press('Tab');
  await page.keyboard.press('Tab');
  const diameter = panel.getByLabel('Diameter');
  assert.ok(await diameter.evaluate(el => el.matches(':focus-visible')));
  await page.keyboard.press('ArrowRight');
  assert.equal(await diameter.getAttribute('aria-valuetext'), '65 source pixels');
  await panel.getByText('Adjust mask', { exact: true }).press('Enter');
  for (const [name, value, description] of [
    ['Diameter', '65 source pixels', 'Brush width in the original image.'],
    ['Hardness', '80%', 'Higher values give a firmer brush edge.'],
    ['Sensitivity', '0%', 'Raise to keep more faint detail.'],
    ['Expansion', '0 px', 'Drag left to shrink or right to expand.'],
    ['Feather', '0 px', 'Soften the outline.'],
  ]) {
    const slider = panel.getByRole('slider', { name, exact: true });
    assert.equal(await slider.getAttribute('aria-valuetext'), value);
    await panel.getByText(description, { exact: true }).waitFor();
    await slider.focus();
    assert.ok(await slider.evaluate(el => {
      const box = el.getBoundingClientRect();
      return document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2) === el;
    }), name);
  }
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  await tools.getByRole('button', { name: 'Pan' }).press('Space');
  assert.ok(await diameter.isHidden());
  await edge('Fine detail').press('Enter');
  await edge('Fine detail').and(page.locator('[aria-pressed=true]')).waitFor();
  await panel.getByLabel('Processing device').selectOption('cpu');
  await page.evaluate(() => window.matteStatus = 'missing');
  await model.selectOption('general');
  await panel.getByRole('alert').filter({ hasText: /Check the refinement weights/ }).waitFor();
  await panel.getByText('Showing · lite · CPU fallback · CUDA unavailable').waitFor();
  assert.ok(await page.getByRole('button', { name: 'Erase', exact: true }).isEnabled());
  await edge('Manage models').press('Enter');
  const modal = page.getByRole('dialog');
  await modal.getByText('Not installed', { exact: true }).waitFor();
  assert.equal(await modal.getByLabel('Model', { exact: true }).inputValue(), 'matte');
  assert.equal(await modal.getByRole('button', { name: /^(Download|Repair|Retry)$/ }).count(), 0);
  await modal.getByText(/conversion rights are under review/).waitFor();
  await page.evaluate(() => window.matteStatus = 'invalid');
  await modal.getByRole('button', { name: 'Rescan', exact: true }).click();
  await modal.getByText('Invalid size or SHA-256').waitFor();
  assert.equal(await modal.getByRole('button', { name: 'Repair', exact: true }).count(), 0);
  await modal.getByRole('button', { name: 'Close' }).press('Enter');
  await modal.waitFor({ state: 'hidden' });
  await panel.getByText(/Use Standard or Clean edges/).waitFor();
  await page.evaluate(() => window.matteStatus = 'verified');
  await edge('Retry').press('Enter');
  await panel.getByText('Showing · general · CPU only').waitFor();
  assert.deepEqual(await page.evaluate(() => window.requests.at(-1)), ['general', 'matte', true]);
  const button = name => page.getByRole('button', { name, exact: true });
  assert.equal(await page.evaluate(() => window.importName), undefined);
  await button('Compare').press('Enter');
  const split = page.getByLabel('Original background');
  await split.press('End');
  assert.equal(await split.inputValue(), '1');
  await button('Mask').press('Enter');
  await edge('Erase').press('Enter');
  await canvas.click();
  await button('Undo').and(page.locator(':enabled')).waitFor();
  assert.deepEqual(await center(), [0, 0, 0, 255]);
  await page.keyboard.press('Control+z');
  await button('Undo').and(page.locator(':disabled')).waitFor();
  await save.click({ trial: true });
  assert.deepEqual(await center(), [128, 128, 128, 255]);
  await page.getByLabel('Export background').selectOption('solid');
  await page.getByLabel('Background color').fill('#2266cc');
  await page.keyboard.press('Control+s');
  await page.getByText('PNG saved.', { exact: true }).waitFor();
  assert.deepEqual(await page.evaluate(() => window.exported), { photoId: 1, copy: false, background: [34, 102, 204] });
  await button('← Home').press('Enter');
  await button('Library').waitFor();
  assert.equal(await button('synthetic.png').count(), 0);
  await button('Resume edit Private photo').press('Enter');
  await button('Save to Library').press('Enter');
  const saved = page.getByText('Saved to Library', { exact: true });
  await saved.waitFor();
  assert.ok(await saved.evaluate(el => el.matches(':focus-visible')), 'Keep keyboard focus at the save confirmation');
  await page.keyboard.press('Escape');
  await button('synthetic.png').waitFor();
  await button('View library').press('Enter');
  await page.getByLabel('Search filenames').fill('SYNTH');
  await button('synthetic.png').press('Enter');
  await panel.getByText('Showing · general · CPU only').waitFor();
  await save.click({ trial: true });
  assert.equal(await button('Save to Library').count(), 0);
} finally {
  await browser.close();
  server.httpServer.close();
}
