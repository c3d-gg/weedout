import assert from 'node:assert/strict';
import { chromium } from 'playwright-core';
import { preview } from 'vite';

const server = await preview({ preview: { host: '127.0.0.1', port: 0 } });
const browser = await chromium.launch({ channel: process.env.UI_BROWSER || 'msedge' });
try {
  const page = await browser.newPage();
  page.setDefaultTimeout(3000);
  await page.addInitScript(() => {
    window.isTauri = true;
    let maximized = location.search === '?maximized';
    const callbacks = [];
    let resized;
    window.nativeMaximize = () => {
      maximized = true;
      resized?.({ event: 'tauri://resize', payload: { width: innerWidth, height: innerHeight } });
    };
    window.__TAURI_INTERNALS__ = {
      metadata: { currentWindow: { label: 'main' } },
      transformCallback: handler => callbacks.push(handler),
      invoke: async (command, args) => {
        switch (command) {
          case 'plugin:event|listen':
            if (args.event === 'tauri://resize' && location.search === '?maximized')
              throw new Error('Resize events unavailable');
            if (args.event === 'tauri://resize') resized = callbacks[args.handler - 1];
            if (args.event === 'save-changed') window.saveChanged = callbacks[args.handler - 1];
            return args.handler;
          case 'library_entries':
            window.reads = (window.reads || 0) + 1;
            if (window.persisted) return [{ id: 'saved', name: 'private.png', favorite: false, tags: [], imported_us: 1, revision: window.revision || 0 }];
            return location.search === '?recent'
            ? ['updated', 'two', 'three', 'four', 'five', 'six'].map((id, i) =>
                ({ id, name: id + '.png', favorite: false, tags: [], imported_us: i + 1 }))
            : [];
          case 'library_thumbnail':
          case 'reopen_project': {
            if (command === 'library_thumbnail') window.thumbnails = (window.thumbnails || 0) + 1;
            if (command === 'reopen_project') window.reopened = args.id;
            const canvas = document.createElement('canvas');
            const ctx = canvas.getContext('2d');
            ctx.fillStyle = 'lavender';
            ctx.fillRect(0, 0, canvas.width, canvas.height);
            ctx.fillStyle = 'indigo';
            ctx.fillRect(110, 40, 80, 70);
            return (await new Promise(done => canvas.toBlob(done))).arrayBuffer();
          }
          case 'save_to_library':
            window.request = args;
            window.statusPair = ['saving', 'Saving to Library…'];
            return;
          case 'retry_save': window.statusPair = ['saving', 'Saving to Library…']; return;
          case 'save_status': return window.statusPair || ['safe', ''];
          case 'result_preview': return new ArrayBuffer(0);
          case 'open_photo': {
            const input = new Blob([args]);
            const bitmap = await createImageBitmap(input);
            const canvas = document.createElement('canvas');
            canvas.getContext('2d').drawImage(bitmap, 0, 0);
            return (await new Promise(done => canvas.toBlob(done))).arrayBuffer();
          }
          case 'plugin:window|is_decorated': return location.search === '?native';
          case 'plugin:window|is_maximized': return maximized;
          case 'plugin:window|toggle_maximize': maximized = !maximized; return;
          default: throw new Error(command);
        }
      },
    };
  });
  const header = page.getByRole('banner');
  const button = name => header.getByRole('button', { name, exact: true });
  await page.goto(server.resolvedUrls.local[0]);
  await button('Maximize').waitFor();
  const select = page.getByRole('button', { name: 'Select image', exact: true });
  await page.getByRole('heading', { name: 'Remove a background' }).waitFor();
  await page.getByText(/only in memory/).waitFor();
  await page.getByText('JPEG · PNG · WebP').waitFor();
  await header.getByText('Model status unavailable').waitFor();
  await page.getByRole('button', { name: 'Get started' }).press('Enter');
  await page.getByRole('dialog', { name: 'Welcome to Weedout' }).waitFor();
  await page.getByRole('button', { name: 'Skip tour' }).click();
  await page.waitForFunction(() => document.activeElement?.getAttribute('aria-label') === 'Quick tour', null, { timeout: 3000 });
  await page.evaluate(() => localStorage.removeItem('processing.model'));
  await page.reload();
  await select.waitFor();
  assert.equal(await page.getByRole('button', { name: 'Skip for now' }).count(), 0);
  await page.evaluate(() => localStorage.clear());
  await page.reload();
  await page.getByRole('button', { name: 'Skip for now' }).press('Enter');
  assert.ok(await select.evaluate(el => document.activeElement === el));
  await page.evaluate(() => localStorage.removeItem('processing.model'));
  await page.reload();
  await select.waitFor();
  assert.equal(await page.getByRole('button', { name: 'Skip for now' }).count(), 0);
  assert.ok(await button('Quick tour').isEnabled());
  const processing = page.getByRole('complementary', { name: 'Processing' });
  const panel = await processing.boundingBox();
  const action = await select.boundingBox();
  assert.ok(Math.abs(action.x + action.width / 2 - panel.x / 2) < 12);
  assert.equal(await page.getByRole('group', { name: 'Recent images' }).count(), 0);
  await page.getByRole('button', { name: 'Library', exact: true }).click();
  await page.getByText('No saved photos yet.').waitFor();
  await page.getByRole('button', { name: 'Back to Home' }).click();
  async function checkLayout(width) {
    await page.setViewportSize({ width, height: 360 });
    const bounds = await button('Close').boundingBox();
    assert.equal(bounds.width, width > 760 ? 46 : 36);
    assert.equal(bounds.x + bounds.width, width);
    assert.equal((await header.boundingBox()).height, 40);
    assert.ok(await header.getByRole('button').evaluateAll(controls => controls.every(control => {
      const { top, bottom } = control.getBoundingClientRect();
      return top >= 0 && bottom <= 40;
    })), `Header button outside the caption at ${width}px`);
    assert.ok(await header.evaluate(el => {
      let run = 0;
      for (let x = 0; x < innerWidth; x++) {
        run = document.elementFromPoint(x, 20)?.hasAttribute('data-tauri-drag-region') ? run + 1 : 0;
        if (run >= 48) return true;
      }
      return false;
    }));
  }
  for (const width of [960, 761, 760, 720, 719, 640, 639, 480, 320]) await checkLayout(width);
  for (const name of ['Minimize', 'Maximize', 'Close'])
    assert.equal(await button(name).evaluate(el => el.type), 'button');
  await button('Maximize').hover();
  assert.equal(await button('Maximize').evaluate(el => getComputedStyle(el).backgroundColor), 'rgb(57, 58, 65)');
  await button('Close').hover();
  assert.equal(await button('Close').evaluate(el => getComputedStyle(el).backgroundColor), 'rgb(196, 43, 28)');
  await button('Minimize').focus();
  await page.keyboard.press('Tab');
  assert.ok(await button('Maximize').evaluate(el => el.matches(':focus-visible')));
  await page.keyboard.press('Enter');
  await button('Restore').press('Space');
  await button('Maximize').waitFor();
  // Maximizing an already work-area-sized frame need not resize the CSS viewport.
  await page.evaluate(() => window.nativeMaximize());
  await button('Restore').waitFor();
  const png = await page.evaluate(() => document.createElement('canvas').toDataURL().split(',')[1]);
  await page.locator('input[type=file]').setInputFiles({
    name: 'private.png', mimeType: 'image/png', buffer: Buffer.from(png, 'base64'),
  });
  await button('← Home').waitFor();
  for (const width of [960, 760, 480, 421, 320]) await checkLayout(width);
  await button('← Home').click();
  await page.getByText('Remove a background').waitFor();
  assert.equal(await page.getByRole('group', { name: 'Recent images' }).count(), 0);
  await page.getByRole('button', { name: /Resume edit Private photo/ }).press('Enter');
  await page.getByRole('img', { name: 'private.png' }).waitFor();
  const reads = await page.evaluate(() => window.reads);
  await page.getByRole('button', { name: 'Save to Library', exact: true }).press('Enter');
  await page.getByText('Saving to Library…').waitFor();
  assert.deepEqual(await page.evaluate(() => window.request), { photoId: 1, name: 'private.png' });
  await page.evaluate(() => {
    window.statusPair = ['failed', 'Library unavailable. Reconnect storage and retry.'];
    window.saveChanged({ payload: null });
  });
  await page.getByRole('button', { name: 'Retry save' }).click();
  await page.getByText('Saving to Library…').waitFor();
  assert.equal(await page.evaluate(() => window.reads), reads);
  assert.equal(await page.getByText('Saved to Library').count(), 0);
  await page.evaluate(() => {
    window.persisted = true;
    window.statusPair = ['safe', 'Saved to Library'];
    window.saveChanged({ payload: null });
  });
  await page.getByText('Saved to Library').waitFor();
  await button('← Home').click();
  const savedTile = page.getByRole('group', { name: 'Recent images' }).getByRole('button', { name: 'private.png' });
  await savedTile.focus();
  await page.evaluate(() => { window.revision = 1; window.saveChanged({ payload: null }); });
  await page.waitForFunction(() => window.thumbnails === 2);
  assert.ok(await savedTile.evaluate(el => document.activeElement === el));
  await page.evaluate(() => window.saveChanged({ payload: null }));
  await page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
  assert.equal(await page.evaluate(() => window.thumbnails), 2);
  assert.equal(await page.getByRole('checkbox', { name: /Save new photos/ }).isChecked(), false);
  for (const [event, format] of [['paste', 'jpeg'], ['drop', 'webp']]) {
    await page.reload();
    await select.evaluate(async (el, [event, format]) => {
      const canvas = document.createElement('canvas');
      const type = 'image/' + format;
      const blob = await new Promise(done => canvas.toBlob(done, type));
      const data = new DataTransfer();
      data.items.add(new File([blob], 'import.' + format, { type }));
      el.dispatchEvent(event === 'paste'
        ? new ClipboardEvent('paste', { bubbles: true, clipboardData: data })
        : new DragEvent('drop', { bubbles: true, dataTransfer: data }));
    }, [event, format]);
    await page.getByRole('img', { name: 'import.' + format }).waitFor();
    await page.getByText('Private · in memory only', { exact: true }).waitFor();
  }
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto(server.resolvedUrls.local[0] + '?recent');
  await page.setViewportSize({ width: 320, height: 240 });
  for (const control of [select, page.getByText(/only in memory/)]) {
    const bounds = await control.boundingBox();
    assert.ok(bounds.y >= 40 && bounds.y + bounds.height <= 240, JSON.stringify(bounds));
  }
  const recent = page.getByRole('group', { name: 'Recent images' });
  const tiles = recent.getByRole('button');
  await tiles.first().waitFor();
  assert.deepEqual(await tiles.evaluateAll(items => items.map(el => el.getAttribute('aria-label'))),
    ['updated.png', 'two.png', 'three.png', 'four.png', 'five.png']);
  await recent.locator('img').nth(4).waitFor();
  await recent.locator('img').evaluateAll(images => Promise.all(images.map(img => img.decode())));
  const viewLibrary = page.getByRole('button', { name: 'View library', exact: true });
  await viewLibrary.press('Enter');
  await page.getByRole('button', { name: 'Back to Home' }).press('Enter');
  assert.ok(await viewLibrary.evaluate(el => el.matches(':focus-visible')));
  await tiles.first().hover();
  await page.getByText('updated.png', { exact: true }).waitFor();
  await page.mouse.move(0, 0);
  await tiles.first().focus();
  await page.keyboard.press('Tab');
  assert.ok(await tiles.nth(1).evaluate(el => el.matches(':focus-visible') && el.getAnimations().length === 0));
  await page.getByText('two.png', { exact: true }).waitFor();
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  await page.keyboard.press('Enter');
  await button('← Home').waitFor();
  assert.equal(await page.evaluate(() => window.reopened), 'two');
  await page.goto(server.resolvedUrls.local[0] + '?maximized');
  await button('Restore').waitFor();
  await page.goto(server.resolvedUrls.local[0] + '?native');
  await button('Manage models').waitFor();
  assert.equal(await button('Close').count(), 0);
  assert.equal(await header.getAttribute('data-tauri-drag-region'), null);
} finally {
  await browser.close();
  await server.httpServer.close();
}
