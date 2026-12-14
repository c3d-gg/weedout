import { checkEditor } from './fixtures/editor.mjs';
import assert from 'node:assert/strict';
import { checkBackdrop } from './fixtures/backdrop.mjs';
import { chromium } from 'playwright-core';
import { preview } from 'vite';

const server = await preview({ preview: { host: '127.0.0.1', port: 0 } });
let browser;
try {
  browser = await chromium.launch({ channel: process.env.UI_BROWSER || 'msedge' });
  const page = await browser.newPage({ viewport: { width: 960, height: 640 } });
  page.setDefaultTimeout(3000);
  await page.goto(server.resolvedUrls.local[0]);
  const about = page.getByRole('button', { name: 'Help' });
  await page.keyboard.press('Tab');
  assert.ok(await about.evaluate(el => el.matches(':focus-visible')));
  await page.keyboard.press('Enter');
  const dialog = page.getByRole('dialog', { name: 'About Weedout' });
  await dialog.waitFor();
  await page.keyboard.press('Tab');
  assert.ok(await dialog.evaluate(el => el.contains(document.activeElement)));
  await page.keyboard.press('Escape');
  await dialog.waitFor({ state: 'hidden' });
  assert.ok(await about.evaluate(el => el === document.activeElement));
  await page.keyboard.press('Enter');
  const copy = dialog.getByRole('button', { name: 'Copy version' });
  await copy.waitFor();
  await page.evaluate(() => {
    navigator.clipboard.writeText = () => new Promise((_, reject) => {
      window.deny = () => reject(new DOMException('Denied', 'NotAllowedError'));
    });
  });
  await copy.click();
  assert.ok(await dialog.getByRole('button', { name: 'Copying…' }).isDisabled());
  await page.evaluate(() => window.deny());
  await dialog.getByRole('alert').waitFor();
  await page.evaluate(() => {
    navigator.clipboard.writeText = async text => { window.copied = text; };
  });
  await copy.click();
  await dialog.getByText('Version copied').waitFor();
  assert.match(await page.evaluate(() => window.copied), /^Weedout \d+\.\d+\.\d+/);
  await dialog.getByRole('button', { name: 'Close' }).click();
  await page.keyboard.press('Tab');
  assert.ok(await page.getByRole('banner').getByRole('button', { name: 'Manage models' }).evaluate(el => el.matches(':focus-visible')));
  await page.keyboard.press('Tab');
  assert.ok(await page.getByRole('button', { name: 'Quick tour' }).evaluate(el => el.matches(':focus-visible')));
  await page.keyboard.press('Tab');
  const retention = page.getByRole('checkbox', { name: /Save new photos/ });
  assert.equal(await retention.isChecked(), false);
  const open = page.getByRole('button', { name: 'Select image' });
  assert.ok(await open.evaluate(el => el.matches(':focus-visible')));
  await page.keyboard.press('Tab');
  assert.ok(await retention.evaluate(el => el.matches(':focus-visible')));
  const settings = page.getByRole('button', { name: 'Settings' });
  await settings.click();
  const preferences = page.getByRole('dialog', { name: 'Settings' });
  const tab = name => preferences.getByRole('tab', { name, selected: true });
  await tab('General').waitFor();
  await tab('General').press('ArrowLeft');
  await tab('Updates').waitFor();
  await preferences.getByText(/^Weedout \d+\.\d+\.\d+/).waitFor();
  await preferences.getByText(/Update checks are unavailable/).waitFor();
  assert.ok(await preferences.getByRole('button', { name: 'Check now' }).isDisabled());
  assert.ok(await preferences.getByLabel('Install updates automatically').isDisabled());
  await preferences.getByText('Last check: Never').waitFor();
  await page.keyboard.press('Escape');
  await preferences.waitFor({ state: 'hidden' });
  assert.ok(await settings.evaluate(el => el === document.activeElement));
  await settings.click();
  await tab('General').press('ArrowRight');
  await tab('Models').waitFor();
  await preferences.getByText('Background removal', { exact: true }).waitFor();
  await page.keyboard.press('Escape');
  await settings.click();
  await page.getByLabel('Processing device').selectOption('cpu');
  const saveImports = preferences.getByRole('checkbox', { name: /Save imports to Library/ });
  assert.equal(await saveImports.isChecked(), false);
  await saveImports.check();
  await page.getByLabel('Preload model at startup').check();
  await page.addInitScript(() => {
    localStorage.setItem('processing.model', 'matte');
    window.downloads = 0;
    window.__TAURI_INTERNALS__ = {
      transformCallback: callback => { window.progress = callback; return 1; },
      invoke: async (command, args) => {
        if (command === 'library_entries') return [];
        if (command === 'plugin:event|listen') return 1;
        if (command === 'download_model') { window.downloads++; throw 'Unexpected model request'; }
        if (command === 'model_catalog') return [
          { id: 'lite', label: 'BiRefNet General Lite', refinement: false, purpose: 'Removal' },
          { id: 'general', label: 'BiRefNet General', refinement: false, purpose: 'Full' },
          { id: 'portrait', label: 'BiRefNet Portrait', refinement: false, purpose: 'People' },
          { id: 'matte', label: 'ViTMatte', refinement: true, purpose: 'Edges' },
        ];
        if (command === 'preload_model' && args.cpu) {
          window.preloaded = args.model;
          return 'CPU only';
        }
        if (command === 'nvidia_status') { window.checked = true; return [window.repair ? 'Repair' : 'Install', 2000000000]; }
        if (command === 'install_nvidia') {
          window.downloads++;
          if (args.acceptedTerms !== true) throw 'Missing acceptance';
          if (window.downloads === 1) throw 'Check connection and retry.';
          window.progress({ index: 0, message: 500000000 });
          await new Promise((resolve, reject) => {
            window.finish = resolve;
            window.cancel = () => reject('NVIDIA setup cancelled.');
          });
          return;
        }
        if (command === 'cancel_nvidia') return window.cancel();
        throw new Error(command);
      },
    };
  });
  await page.reload();
  await page.getByText(/Preloaded.*CPU only/).waitFor();
  assert.ok(await retention.isChecked());
  await page.getByText(/Saving to Library/).waitFor();
  const fallback = page.getByText(/Preferred model unavailable.*BiRefNet General Lite.*Models/);
  await fallback.waitFor();
  assert.equal(await page.evaluate(() => window.preloaded), 'lite');
  assert.equal(await page.evaluate(() => !!window.checked), false);
  await page.getByRole('banner').getByRole('button', { name: 'Manage models' }).click();
  await tab('Models').waitFor();
  for (const [id, label] of [['general', 'BiRefNet General'], ['lite', 'BiRefNet General Lite']]) {
    await page.getByLabel('Model', { exact: true }).selectOption(id);
    await page.getByRole('button', { name: 'Use for new photos' }).click();
    await page.getByText('New photos · ' + label, { exact: true }).waitFor();
  }
  await page.keyboard.press('Escape');
  await open.waitFor();
  assert.equal(await fallback.count(), 0);
  // Recreate the obsolete preference for the independent editor path.
  await page.reload();
  await fallback.waitFor();
  await settings.click();
  assert.equal(await page.getByLabel('Processing device').inputValue(), 'cpu');
  assert.ok(await page.getByLabel('Preload model at startup').isChecked());
  assert.ok(await saveImports.isChecked());
  await saveImports.uncheck();
  await page.getByLabel('Processing device').selectOption('auto');
  await page.getByLabel('Preload model at startup').uncheck();
  assert.equal(await page.evaluate(() => window.downloads), 0);
  await page.getByRole('button', { name: 'Install NVIDIA acceleration' }).click();
  const accept = page.getByRole('button', { name: 'Accept both and download' });
  await accept.waitFor();
  for (const name of ['CUDA agreement', 'cuDNN agreement']) {
    assert.match(await page.getByRole('link', { name, exact: true }).getAttribute('href'), /^https:\/\/docs\.nvidia\.com\/.+eula/);
  }
  await page.getByRole('button', { name: 'Cancel' }).click();
  await accept.waitFor({ state: 'hidden' });
  await page.evaluate(() => window.repair = true);
  await page.keyboard.press('Escape');
  await settings.click();
  const repair = page.getByRole('button', { name: 'Repair NVIDIA acceleration' });
  await repair.click();
  await accept.waitFor();
  await page.keyboard.press('Escape');
  await settings.click();
  await repair.click();
  assert.equal(await page.evaluate(() => window.downloads), 0);
  await accept.click();
  await page.getByText('Check connection and retry.').waitFor();
  await page.getByRole('button', { name: 'Retry NVIDIA setup' }).click();
  await accept.waitFor();
  assert.equal(await page.evaluate(() => window.downloads), 1);
  await accept.click();
  await page.getByText(/500 of 2000 MB/).waitFor();
  await page.keyboard.press('Escape');
  await page.getByRole('dialog').waitFor({ state: 'hidden' });
  await page.keyboard.press('Control+m');
  await page.getByText(/500 of 2000 MB/).waitFor();
  await page.getByRole('button', { name: 'Cancel download' }).press('Enter');
  await page.getByText('NVIDIA setup cancelled.').waitFor();
  assert.ok(await page.getByRole('button', { name: 'Retry NVIDIA setup' }).evaluate(el => el === document.activeElement));
  await page.getByRole('button', { name: 'Retry NVIDIA setup' }).click();
  await accept.waitFor();
  assert.equal(await page.evaluate(() => window.downloads), 2);
  await accept.click();
  await page.getByText(/500 of 2000 MB/).waitFor();
  await page.evaluate(() => window.finish());
  await page.getByText(/Restart Weedout/).waitFor();
  await page.keyboard.press('Escape');
  await retention.check();
  await page.getByText(/Saving to Library/).waitFor();
  await retention.uncheck();

  await page.setViewportSize({ width: 320, height: 240 });
  await page.evaluate(() => {
    window.commands = [];
    window.__TAURI_INTERNALS__ = {
      transformCallback: callback => { window.report = callback; return 1; },
      invoke: async (command, bytes, options) => {
        if (command === 'save_status') return ['safe', ''];
        if (command === 'document_status') return ['private', 'Discard this private edit?'];
        if (command === 'open_photo') window.discard = options.headers['x-discard'];
        if (command === 'model_status') return ['https://example.invalid', 10, 'verified', false, '0'.repeat(64)];
        if (command === 'nvidia_status') return ['Unavailable', 0];
        window.commands.push(command);
        if (command === 'open_photo') return window.preview = bytes;
        if (command === 'process_photo') {
          if (window.obsolete) return false;
          if (window.racing && bytes.model === 'lite')
            return new Promise(resolve => window.late = () => resolve(true));
          window.confirmed = bytes.confirmed;
          window.model = bytes.model;
          window.report({ index: 0, message: ['Trying CUDA for ' + bytes.model, true] });
          const send = window.report;
          if (window.delay) await new Promise(resolve => window.resumeProcess = resolve);
          send({ index: 1, message: ['Removing background · BiRefNet General · CUDA', false] });
          return true;
        }
        if (command === 'processing_preview') {
          if (window.failDelivery) throw 'Couldn’t display the preview. Try again.';
          return window.badPreview ? new ArrayBuffer(3) : window.preview;
        }
        if (command === 'accept_processing') {
          if (bytes.commit) {
            window.accepted = bytes.request;
            if (window.loseAck) throw 'Lost reply';
          }
          if (window.loseAck) await new Promise(resolve => window.resolveAck = resolve);
          return window.accepted === bytes.request;
        }
        if (command === 'result_preview') {
          if (window.lost) throw 'Offline';
          return window.preview;
        }
        if (command === 'edit_state') {
          if (window.delay) await new Promise((resolve, reject) => {
            window.resumeState = resolve;
            window.failState = reject;
          });
          return { corrected: window.model === 'lite',
            run: '35 ms total · Segmentation · CPU only · 30 ms · Cleanup · CPU · 5 ms',
            model: window.model === 'lite' ? 'BiRefNet General Lite' : 'BiRefNet General', device: 'CPU only',
            width: 300, height: 150, undo: true, redo: false, reset: !window.didReset,
            settings: window.settings ?? [0,0,0], edge: window.edge ?? 'standard' };
        }
        if (command === 'edit_photo') {
          if (bytes.action === 'undo') {
            window.model = 'lite';
            return window.preview;
          }
          window.resetAttempts ??= [];
          window.resetAttempts.push(bytes.action);
          if (window.resetAttempts.length === 1) throw 'Reset rejected';
          window.didReset = true;
          window.settings = [0, 0, 0];
          if (window.lost) throw 'Lost reset reply';
          return window.preview;
        }
        if (command === 'adjust_photo') {
          window.adjustments ??= [];
          window.adjustments.push(bytes);
          if (window.adjustments.length === 1) await new Promise(done => window.release = done);
          if (window.holdPreview && !bytes.commit && !bytes.cancel)
            await new Promise(done => window.releasePreview = done);
          if (bytes.commit) window.settings = bytes.values;
          return window.preview;
        }
        if (command === 'refine_photo') {
          if (bytes.edge !== 'clean') throw 'Check ViTMatte in Models or use Clean edges.';
          window.edge = bytes.edge;
          if (window.lost) throw 'Lost refinement reply';
          return window.preview;
        }
        if (command === 'export_photo') {
          window.lastExport = bytes;
          if (window.delay) await new Promise(resolve => window.resumeExport = resolve);
          if (bytes.copy && window.denyCopy)
            throw 'Couldn’t copy. Retry when the clipboard is available or save a PNG.';
          if (bytes.copy) return 'Copied image.';
          if (!window.cancelled) {
            window.cancelled = true;
            return 'Save cancelled.';
          }
          if (!window.retried) {
            window.retried = true;
            throw 'Choose another folder and retry.';
          }
          return 'PNG saved.';
        }
        throw new Error(command);
      },
    };
  });
  const png = await page.evaluate(async () => {
    const photo = document.createElement('canvas');
    const ctx = photo.getContext('2d');
    ctx.fillStyle = 'rgba(255,0,0,.5)';
    ctx.fillRect(0, 0, photo.width, photo.height);
    const blob = await new Promise(done => photo.toBlob(done));
    return Array.from(new Uint8Array(await blob.arrayBuffer()));
  });
  await page.locator('input[type=file]').setInputFiles({
    name: 'test.png', mimeType: 'image/png', buffer: Buffer.from(png),
  });
  const viewport = page.locator('canvas');
  await viewport.waitFor();
  assert.ok(await viewport.evaluate(el => el.clientHeight >= 60 && document.documentElement.scrollWidth <= innerWidth));
  await viewport.press('=');
  await page.getByText('125%').waitFor();
  await settings.click();
  await saveImports.check();
  await page.keyboard.press('Escape');
  await preferences.waitFor({ state: 'hidden' });
  await page.getByText('Private · in memory only', { exact: true }).waitFor();
  await page.getByText('125%').waitFor();
  assert.deepEqual(await page.evaluate(() => window.commands), ['open_photo']);
  await page.keyboard.press('Escape');
  const resume = page.getByRole('button', { name: /Resume edit/ });
  await resume.waitFor();
  assert.ok(await retention.isChecked());
  await fallback.waitFor();
  await resume.evaluate(el => {
    const clipboardData = new DataTransfer();
    clipboardData.items.add(new File([], 'empty.png', { type: 'image/png' }));
    el.dispatchEvent(new ClipboardEvent('paste', { clipboardData, bubbles: true }));
  });
  await page.getByRole('alert').filter({ hasText: /empty file/i }).waitFor();
  assert.deepEqual(await page.evaluate(() => window.commands), ['open_photo']);
  assert.ok(await resume.evaluate(el => el === document.activeElement));
  const pendingPicker = page.waitForEvent('filechooser');
  await page.keyboard.press('Control+o');
  const picker = await pendingPicker;
  await page.keyboard.press('Enter');
  await page.getByText('125%').waitFor();
  await picker.setFiles({ name: 'late.png', mimeType: 'image/png', buffer: Buffer.from(png) });
  assert.deepEqual(await page.evaluate(() => window.commands), ['open_photo']);
  await viewport.press('ArrowRight');
  assert.ok(await viewport.evaluate(el => el.matches(':focus-visible')));
  await viewport.hover();
  await page.mouse.down();
  await page.mouse.move(210, 120, { steps: 8 });
  await page.mouse.up();
  await page.mouse.wheel(0, -400);
  await page.getByText('250%').waitFor();
  await page.getByRole('button', { name: 'Fit' }).click();
  await page.getByText('100%').waitFor();
  assert.deepEqual(await page.evaluate(() => window.commands), ['open_photo']);
  await page.getByRole('button', { name: 'Remove background' }).click();
  await page.getByText('Cutout ready').waitFor();
  const comparison = page.getByRole('slider', { name: 'Original background' });
  await page.getByRole('button', { name: 'Compare', exact: true }).click();
  await comparison.press('Home');
  assert.equal(await comparison.inputValue(), '0');
  await page.getByRole('button', { name: 'Erase' }).waitFor();
  assert.deepEqual(await page.evaluate(() => window.commands), ['open_photo', 'process_photo', 'processing_preview', 'accept_processing', 'edit_state']);
  await checkBackdrop(page);
  const output = page.getByRole('img', { name: 'PNG preview' });
  const background = page.getByLabel('Export background');
  await background.selectOption('solid');
  await page.getByLabel('Background color').fill('#0000ff');
  await page.getByRole('button', { name: 'White', exact: true }).click();
  for (const view of ['Compare', 'Mask']) {
    await page.getByRole('button', { name: view, exact: true }).click();
    const shot = await output.screenshot({ animations: 'disabled' });
    const pixel = await page.evaluate(async data => {
      const image = new Image();
      image.src = 'data:image/png;base64,' + data;
      await image.decode();
      const ctx = document.createElement('canvas').getContext('2d');
      ctx.drawImage(image, 0, 0);
      return [...ctx.getImageData(image.width / 2, image.height / 2, 1, 1).data];
    }, shot.toString('base64'));
    assert.ok(pixel[0] >= 127 && pixel[0] <= 129 && pixel[1] === 0 &&
      pixel[2] >= 126 && pixel[2] <= 128 && pixel[3] === 255, String(pixel));
  }
  await background.selectOption('transparent');
  await page.getByRole('button', { name: 'Compare', exact: true }).click();
  const next = page.getByRole('combobox', { name: 'Next model' });
  const initial = await next.inputValue();
  const other = initial === 'general' ? 'lite' : 'general';
  await next.selectOption(other);
  const guard = page.getByRole('dialog', { name: 'Replace cutout?' });
  await guard.getByText(/Reprocess with BiRefNet General/).waitFor();
  await guard.getByRole('button', { name: 'Cancel' }).click();
  assert.equal(await next.inputValue(), initial);
  assert.equal(await page.evaluate(() => window.commands.filter(c => c === 'process_photo').length), 1);
  await next.selectOption(other);
  await page.keyboard.press('Escape');
  await guard.waitFor({state: 'hidden'});
  assert.equal(await next.inputValue(), initial);
  await next.selectOption(other);
  await guard.getByRole('button', { name: 'Reprocess' }).click();
  await page.waitForFunction(() => window.confirmed);
  await page.getByText('Showing · BiRefNet General · CPU only', { exact: true }).waitFor();
  assert.equal(await page.evaluate(() => localStorage.getItem('processing.model')), other);
  const save = page.getByRole('button', { name: 'Save PNG' });
  await page.evaluate(() => window.racing = true);
  await next.selectOption('lite');
  await page.waitForFunction(() => window.late);
  assert.ok(await save.isDisabled());
  await next.selectOption('general');
  await page.waitForFunction(() => window.commands.filter(c => c === 'accept_processing').length === 3);
  await page.evaluate(() => { window.racing = false; window.late(); });
  await save.click({ trial: true });
  assert.equal(await page.evaluate(() => window.commands.filter(c => c === 'accept_processing').length), 3);
  const beforeFailure = await page.locator('img.sr-only').last().getAttribute('src');
  await page.evaluate(() => window.badPreview = true);
  await page.getByRole('button', { name: 'Run again' }).click();
  await page.getByRole('alert').waitFor();
  assert.equal(await page.locator('img.sr-only').last().getAttribute('src'), beforeFailure);
  await save.click({ trial: true });
  assert.ok(await page.getByRole('button', { name: 'Erase' }).isEnabled());
  await page.evaluate(() => { window.badPreview = false; window.failDelivery = true; });
  await page.getByRole('button', { name: 'Retry', exact: true }).click();
  await page.getByText('Couldn’t display the preview. Try again.').waitFor();
  assert.equal(await page.locator('img.sr-only').last().getAttribute('src'), beforeFailure);
  await save.click({ trial: true });
  await page.evaluate(() => { window.failDelivery = false; window.loseAck = true; });
  await page.getByRole('button', { name: 'Retry', exact: true }).click();
  await page.waitForFunction(() => window.resolveAck);
  assert.ok(await save.isDisabled());
  assert.ok(await page.getByRole('button', { name: 'Erase' }).isDisabled());
  await page.evaluate(() => window.resolveAck());
  await save.click({ trial: true });
  assert.notEqual(await page.locator('img.sr-only').last().getAttribute('src'), beforeFailure);
  await page.evaluate(() => { window.loseAck = false; window.delay = true; });
  const rerun = page.getByRole('button', { name: 'Run again' });
  const previous = await page.locator('img.sr-only').last().getAttribute('src');
  await page.evaluate(() => window.obsolete = true);
  await rerun.click();
  await rerun.waitFor();
  assert.equal(await page.getByRole('alert').count(), 0);
  assert.equal(await page.locator('img.sr-only').last().getAttribute('src'), previous);
  await page.evaluate(() => window.obsolete = false);
  await page.setViewportSize({ width: 960, height: 720 });
  const erase = page.getByRole('button', { name: 'Erase' });
  const reset = page.getByRole('button', { name: 'Reset Mask' });
  await erase.click();
  assert.ok(await reset.isEnabled());
  await viewport.hover();
  await page.mouse.down();
  assert.ok(await reset.isDisabled());
  await page.evaluate(() => window.dispatchEvent(new Event('blur')));
  await page.mouse.up();
  assert.ok(await reset.isEnabled());
  await page.getByText('Adjust mask', { exact:true }).click();
  async function checkPending() {
    assert.ok(await reset.isDisabled());
    assert.ok(await erase.isDisabled());
    assert.ok(await page.getByLabel('Feather').isDisabled());
    assert.ok(await page.getByRole('button', { name: 'Clean edges' }).isDisabled());
    await viewport.click();
    await page.keyboard.press('Control+z');
    await page.keyboard.press('Control+y');
    assert.ok(!await page.evaluate(() => window.commands.includes('edit_photo')));
  }
  await rerun.click();
  await page.waitForFunction(() => window.resumeProcess);
  await page.getByText('Trying CUDA for general').waitFor();
  await checkPending();
  assert.ok(await save.isDisabled());
  assert.ok(await page.getByRole('button', { name: 'Copy image' }).isDisabled());
  await page.evaluate(() => {
    document.addEventListener('load', event => {
      event.stopImmediatePropagation();
      const image = event.target;
      window.showPreview = () => image.dispatchEvent(new Event('load'));
    }, { capture: true, once: true });
    window.resumeProcess();
  });
  await page.waitForFunction(() => window.showPreview);
  assert.ok(await save.isDisabled());
  await checkPending();
  await page.evaluate(() => window.showPreview());
  await page.waitForFunction(() => window.resumeState);
  await checkPending();
  // A superseded metadata failure must not unlock or hide the current tools.
  await page.evaluate(() => {
    window.staleFailure = window.failState;
    window.resumeState = window.resumeProcess = null;
  });
  await rerun.click();
  await page.waitForFunction(() => window.resumeProcess);
  await page.evaluate(() => window.resumeProcess());
  await page.waitForFunction(() => window.resumeState);
  await page.evaluate(() => window.staleFailure());
  await checkPending();
  await page.evaluate(() => window.failState());
  await page.getByRole('alert').filter({ hasText: 'load the brush' }).waitFor();
  await page.evaluate(() => window.delay = false);
  await rerun.click();
  await page.getByRole('button', { name: 'Compare', exact: true }).click();
  assert.equal(await page.getByRole('alert').count(), 0);
  await page.evaluate(() => window.delay = true);
  await save.click();
  await page.waitForFunction(() => window.resumeExport);
  await page.getByText('Saving PNG…').waitFor();
  assert.equal(await page.getByText('PNG saved.').count(), 0);
  assert.ok(await reset.isDisabled());
  assert.ok(await rerun.isDisabled());
  await page.evaluate(() => { window.delay = false; window.resumeExport(); });
  await page.getByText('Save cancelled.').waitFor();
  assert.deepEqual(await page.evaluate(() => window.lastExport), { photoId: 1, copy: false, background: null });
  await page.getByRole('button', { name: 'White', exact: true }).press('Enter');
  await save.click();
  await page.getByRole('alert').filter({ hasText: 'another folder' }).waitFor();
  await page.getByRole('button', { name: 'Mask', exact: true }).click();
  await page.keyboard.press('Control+s');
  await page.getByText('PNG saved.').waitFor();
  assert.deepEqual(await page.evaluate(() => window.lastExport), { photoId: 1, copy: false, background: null });
  await page.evaluate(() => window.denyCopy = true);
  await page.getByRole('button', { name: 'Copy image' }).click();
  await page.getByRole('alert').filter({ hasText: 'clipboard is available' }).waitFor();
  assert.equal(await page.getByText(/Copied image/).count(), 0);
  await page.evaluate(() => window.denyCopy = false);
  await page.getByRole('button', { name: 'Cutout', exact: true }).click();
  await page.getByLabel('Preview HEX').fill('#abcdef');
  await save.click();
  assert.deepEqual(await page.evaluate(() => window.lastExport), { photoId: 1, copy: false, background: null });
  await page.getByRole('button', { name: 'Copy image' }).click();
  assert.deepEqual(await page.evaluate(() => window.lastExport), { photoId: 1, copy: true, background: null });
  await page.getByLabel('Export background').selectOption('solid');
  assert.equal(await page.getByText(/Copied image/).count(), 0);
  await page.getByLabel('Background color').fill('#123456');
  await save.click();
  assert.deepEqual(await page.evaluate(() => window.lastExport), { photoId: 1, copy: false, background: [18, 52, 86] });
  await page.getByLabel('Preview HEX').fill('c0ffee');
  await save.click();
  assert.deepEqual(await page.evaluate(() => window.lastExport), { photoId: 1, copy: false, background: [18, 52, 86] });
  await page.getByRole('button', { name: 'Copy image' }).click();
  await page.getByRole('status').filter({ hasText: /temporary.*Save PNG/i }).waitFor();
  assert.deepEqual(await page.evaluate(() => window.lastExport), { photoId: 1, copy: true, background: [18, 52, 86] });

  await page.setViewportSize({ width: 960, height: 720 });
  await page.getByText('Adjust mask', { exact:true }).click();
  const feather = page.getByRole('slider', { name: 'Feather' });
  await feather.evaluate(el => {
    el.value = '1';
    el.dispatchEvent(new Event('input', { bubbles:true }));
  });
  await page.waitForFunction(() => window.release);
  assert.ok(await reset.isDisabled());
  await feather.evaluate(el => {
    for (const v of [2, 3, 4]) {
      el.value = String(v);
      el.dispatchEvent(new Event('input', { bubbles:true }));
    }
    el.dispatchEvent(new Event('change', { bubbles:true }));
  });
  assert.ok(await save.isDisabled());
  await page.evaluate(() => window.release());
  await page.waitForFunction(() => window.settings);
  assert.deepEqual(await page.evaluate(() => window.adjustments.map(a => [a.values[2], a.commit])), [[1,false],[4,true]]);
  assert.equal(await feather.inputValue(), '4');
  await page.waitForFunction(() => !document.querySelector('[aria-label="Feather"]').disabled);
  await feather.evaluate(el => {
    window.delay = true;
    window.resumeState = null;
    el.value = '5';
    el.dispatchEvent(new Event('input', { bubbles: true }));
  });
  await page.waitForFunction(() => window.resumeState);
  assert.ok(await feather.isEnabled());
  assert.ok(await page.getByLabel('Expansion').isDisabled());
  assert.ok(await reset.isDisabled());
  await page.evaluate(() => {
    window.delay = false;
    window.failState();
  });
  await page.getByRole('alert').filter({ hasText: 'load the brush' }).waitFor();
  await feather.evaluate(el => {
    for (const v of [6, 4]) {
      el.value = String(v);
      el.dispatchEvent(new Event('input', { bubbles: true }));
    }
    // A range released back at its starting value need not emit change.
    el.dispatchEvent(new PointerEvent('pointerup', { bubbles: true }));
  });
  await page.waitForFunction(() => window.adjustments.at(-1).commit && !document.querySelector('[aria-label="Feather"]').disabled);
  for (const interruption of ['pointercancel', 'lostpointercapture', 'blur', 'window']) {
    await feather.evaluate(el => {
      window.holdPreview = true;
      window.releasePreview = null;
      el.value = '9';
      el.dispatchEvent(new Event('input', { bubbles: true }));
    });
    await page.waitForFunction(() => window.releasePreview);
    await feather.evaluate((el, event) => {
      if (event === 'window') window.dispatchEvent(new Event('blur'));
      else el.dispatchEvent(new Event(event));
      window.holdPreview = false;
      window.releasePreview();
    }, interruption);
    await page.waitForFunction(() => !document.querySelector('button[aria-keyshortcuts="Control+S"]').matches(':disabled'));
    assert.equal(await feather.inputValue(), '4');
    assert.deepEqual(await page.evaluate(() => window.settings), [0, 0, 4]);
    assert.ok(await page.evaluate(() => window.adjustments.at(-1).cancel));
  }
  await feather.press('ArrowRight');
  await page.waitForFunction(() => window.settings[2] === 5);
  await page.getByRole('button', {name:'Fine detail',exact:true}).click();
  await page.getByText(/Check ViTMatte/).waitFor();
  assert.ok(await page.getByRole('button', { name: 'View ViTMatte status' }).isVisible());
  await save.click({ trial: true });
  assert.ok(await page.getByText(/300 × 150.*35 ms total/).isVisible());
  assert.ok(await page.getByRole('button', { name: 'Standard', exact: true }).getAttribute('title').then(text => text?.includes('source colors')));
  assert.ok(await save.isEnabled());

  const clean = page.getByRole('button', { name: 'Clean edges' });
  async function loseReply(button) {
    await page.evaluate(() => window.lost = true);
    await button.click();
    const retry = page.getByRole('button', { name: 'Retry preview' });
    await retry.waitFor();
    assert.ok(await rerun.isDisabled());
    assert.ok(await save.isDisabled());
    assert.ok(await erase.isDisabled());
    await retry.click();
    await retry.click({ trial: true });
    assert.ok(await save.isDisabled());
    await page.evaluate(() => window.lost = false);
    await retry.click();
    await save.click({ trial: true });
  }
  await loseReply(clean);
  assert.equal(await clean.getAttribute('aria-pressed'), 'true');
  await reset.click();
  await page.getByRole('alert').filter({ hasText: 'Reset rejected' }).waitFor();
  await save.click({ trial: true });
  assert.equal(await feather.inputValue(), '5');
  assert.ok(await save.isEnabled());
  await loseReply(reset);
  await page.waitForFunction(() => document.querySelector('[aria-label="Feather"]').value === '0');
  assert.deepEqual(await page.evaluate(() => window.resetAttempts), ['reset', 'reset']);
  for (const name of ['Sensitivity', 'Expansion', 'Feather'])
    assert.equal(await page.getByLabel(name).inputValue(), '0');
  assert.equal(await clean.getAttribute('aria-pressed'), 'true');
  assert.ok(await reset.isDisabled());
  assert.ok(await save.isEnabled());

  // A failed replacement after an edit must allow reprocessing, never export.
  await page.evaluate(() => {
    const invoke = window.originalInvoke = window.__TAURI_INTERNALS__.invoke;
    window.__TAURI_INTERNALS__.invoke = (command, args) =>
      command === 'edit_photo' ? new ArrayBuffer(1) : invoke(command, args);
  });
  await erase.click();
  await viewport.click();
  await page.getByRole('alert').filter({ hasText: 'load the preview' }).waitFor();
  assert.ok(await save.isDisabled());
  await rerun.click();
  await guard.getByRole('button', { name: 'Reprocess' }).click();
  await page.getByRole('button', { name: 'Compare', exact: true }).click();

  await page.evaluate(() => {
    window.delay = true;
    window.failState = null;
    window.__TAURI_INTERNALS__.invoke = window.originalInvoke;
  });
  await page.getByRole('button', { name: 'Undo' }).click();
  await page.waitForFunction(() => window.failState);
  await page.evaluate(() => { window.delay = false; window.failState(); });
  await page.getByRole('alert').filter({ hasText: 'load the brush' }).waitFor();
  assert.equal(await page.getByText(/Trying CUDA|Showing ·|Removing background ·/).count(), 0);
  await page.getByRole('button', { name: 'Retry preview' }).click();
  await page.getByText('Showing · BiRefNet General Lite · CPU only', { exact: true }).waitFor();
  await page.keyboard.press('Escape');
  await resume.waitFor();
  assert.equal(await fallback.count(), 0);
  await resume.click();
  await checkEditor(page, png);

  for (const scale of [1, 1.25, 1.5, 2]) {
    const small = await browser.newPage({
      viewport: { width: Math.floor(640 / scale), height: Math.floor(480 / scale) },
      deviceScaleFactor: scale, reducedMotion: 'reduce',
    });
    small.setDefaultTimeout(2500);
    await small.goto(server.resolvedUrls.local[0]);
    await small.getByRole('button', { name: 'Select image' }).click({ trial: true });
    await small.getByRole('button', { name: 'Library', exact: true }).click({ trial: true });
    const trigger = small.getByRole('button', { name: 'Help' });
    const color = () => trigger.evaluate(el => getComputedStyle(el).backgroundColor);
    const resting = await color();
    await trigger.hover();
    assert.notEqual(await color(), resting);
    await small.mouse.down();
    assert.notEqual(await trigger.evaluate(el => getComputedStyle(el).boxShadow), 'none');
    await small.mouse.up();
    assert.equal(await trigger.evaluate(el => getComputedStyle(el).transitionDuration), '0s');

    const modal = small.getByRole('dialog');
    await modal.waitFor();
    assert.ok(await modal.evaluate(el => {
      const box = el.getBoundingClientRect();
      return box.top >= 0 && box.bottom <= innerHeight && el.scrollWidth <= el.clientWidth
        && document.documentElement.scrollWidth <= innerWidth && document.getAnimations().length === 0;
    }));
    await small.keyboard.press('Escape');
    await small.close();
  }
} finally {
  await browser?.close();
  server.httpServer.close();
}
