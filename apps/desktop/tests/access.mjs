import assert from 'node:assert/strict';
import { chromium } from 'playwright-core';
import { preview } from 'vite';

const server = await preview({ preview: { host: '127.0.0.1', port: 0 } });
const browser = await chromium.launch({ channel: process.env.UI_BROWSER || 'msedge' });
try {
  for (const [scale, reducedMotion] of [[2, 'reduce'], [1.25, 'no-preference']]) {
    const page = await browser.newPage({
      viewport: { width: 640 / scale, height: 480 / scale }, deviceScaleFactor: scale, reducedMotion,
    });
    page.setDefaultTimeout(2500);
    const button = name => page.getByRole('button', { name, exact: true });
    const press = name => button(name).press('Enter');
    const focused = async locator => assert.ok(await locator.evaluate(el => el.matches(':focus-visible')),
      await page.evaluate(() => document.activeElement.outerHTML.slice(0, 150)));
    await page.addInitScript(() => {
      let folder = 'C:/initial';
      let picks = 0;
      let checks = 0;
      let downloads = 0;
      let runs = 0;
      let edited = true;
      let edge = 'standard';
      let progress;
      const callbacks = [];
      const project = { id: 'sun', name: 'sun.png', tags: [], favorite: false, imported_us: 0 };
      window.isTauri = true;
      window.effects = [];
      window.closes = 0;
      document.addEventListener('animationstart', event => window.effects.push(event.target));
      window.__TAURI_INTERNALS__ = {
        transformCallback: callback => { progress = callback; return callbacks.push(callback); },
        invoke: async (command, args) => {
          switch (command) {
            case 'plugin:event|listen':
              if (args.event === 'request-close') window.requestClose = callbacks[args.handler - 1];
              return 1;
            case 'library_entries': return [project];
            case 'organize_project': Object.assign(project, args); return;
            case 'install_nvidia':
              await new Promise((_, reject) => window.interrupt = () => reject('Check connection and retry.'));
              return;
            case 'nvidia_status': return window.unsupported ? ['Unavailable', 0] : ['Install', 2000000000];
            case 'preload_model':
              window.preload = args;
              return 'BiRefNet General · CPU only';
            case 'model_catalog':
              if (sessionStorage.failCatalog) throw 'Unavailable';
              return [
              { id: 'lite', label: 'BiRefNet General Lite', notice: 'MIT covers the weights.', references: ['BiRefNet v1', 'MIT for weights'], purpose: 'Small', refinement: false },
              { id: 'general', label: 'BiRefNet General', notice: 'Review terms.', references: ['BiRefNet v1'], purpose: 'Full', refinement: false },
              { id: 'portrait', label: 'BiRefNet Portrait', purpose: 'People and headshots', notice: 'Review provenance.', references: ['rembg release'], refinement: false },
              { id: 'extra', label: 'Extra model', notice: 'Extra usage conditions.', references: ['checkpoint card'], purpose: 'Another segmenter', refinement: false },
              { id: 'matte', label: 'ViTMatte', notice: 'Academic, noncommercial access.', references: ['ViTMatte export'], purpose: 'Needs a mask', refinement: true },
            ];
            case 'model_recommendation':
              if (args.cpu) return ['lite', 4, 16, false];
              if (window.capable) return ['general', 4, 16, true];
              if (!checks) throw 'Hardware check failed';
              return ['lite', 4, null, false];
            case 'model_status':
              if (args.model === 'lite' && !checks) throw 'Unavailable';
              if (args.model !== 'lite') checks++;
              return ['https://example.invalid/' + 'x'.repeat(80), 12345, ['extra', 'portrait'].includes(args.model) ? 'invalid' : args.model === 'matte' ? 'verified' : 'missing', false, '0'.repeat(64)];
            case 'open_reference': window.reference = args.url; return;
            case 'download_model':
              window.acquired = args.model;
              if (!downloads++) throw 'Download interrupted.';
              if (args.model === 'extra') {
                progress({ index: 0, message: 6200 });
                await new Promise((_, reject) => window.cancelModel = () => reject('Download cancelled.'));
              }
              return;
            case 'cancel_model': return window.cancelModel();
            case 'reopen_project': {
              if (!window.resumeOpen) await new Promise(done => window.resumeOpen = done);
              const blob = await new Promise(done => document.createElement('canvas').toBlob(done));
              return window.png = await blob.arrayBuffer();
            }
            case 'close_document': window.closes++; return;
            case 'document_status': return window.privateWork ? ['private', 'Discard private photo?'] : ['failed', 'Library offline.'];
            case 'save_status':
              if (window.delaySave) return new Promise(resolve => window.saved = () => resolve(['safe', '']));
              return ['safe', ''];
            case 'result_preview':
              if (window.failPreview) throw 'Preview unavailable.';
              return window.recovered || window.processed ? window.png : new ArrayBuffer(0);
            case 'process_photo':
              window.segmenter = args.model;
              const send = progress;
              send({ index: 0, message: ['Preparing model · BiRefNet General · Trying CUDA…', true] });
              if (!runs) await new Promise(resolve => window.fallback = resolve);
              send({ index: 1, message: ['Preparing model · BiRefNet General · CPU fallback · CUDA unavailable', false] });
              if (!runs++) await new Promise((_, reject) => window.fail = () => reject('Retry the cutout.'));
              return true;
            case 'processing_preview': return window.png;
            case 'accept_processing': return window.processed = args.commit;
            case 'edit_photo':
              edited = args.action === 'redo';
              return window.png;
            case 'refine_photo': {
              const report = progress;
              if (args.edge === 'alpha') {
                report({ index: 0, message: ['Alpha Matting · CPU', false] });
                await new Promise(done => window.finishAlpha = done);
                throw 'Alpha matting did not converge. Try Clean edges.';
              }
              if (args.edge === 'clean') {
                edge = args.edge;
                report({ index: 0, message: ['Cleanup · CPU', false] });
                return window.png;
              }
              report({ index: 0, message: ['ViTMatte · Trying CUDA…', true] });
              await new Promise(done => window.finishMatte = done);
              report({ index: 1, message: ['ViTMatte · ' + window.matteDevice, false] });
              report({ index: 2, message: ['Cleanup · CPU', false] });
              edge = args.edge;
              return window.png;
            }
            case 'edit_state': return { model: 'BiRefNet General', device: 'CPU fallback · CUDA unavailable', corrected: edited, width: 300, height: 150, undo: edited, redo: !edited, reset: edited, settings: [0, 0, 0], edge };
            case 'export_photo': return 'PNG saved.';
            case 'library_location': return folder;
            case 'pick_library_folder':
              if (++picks === 1) return null;
              if (picks === 2) throw 'Couldn’t open the folder picker.';
              return 'C:/Photos';
            case 'choose_library': folder = args.parent + '/Weedout Library'; return;
            default: throw new Error(command);
          }
        },
      };
    });
    await page.goto(server.resolvedUrls.local[0]);
    await press('Library storage');
    const path = page.getByLabel('Parent folder');
    await path.fill('C:/draft');
    await press('Browse…');
    await focused(button('Browse…'));
    assert.equal(await path.inputValue(), 'C:/draft');
    await press('Browse…');
    await page.getByRole('alert').filter({ hasText: 'Type the full path' }).waitFor();
    assert.equal(await path.inputValue(), 'C:/draft');
    await press('Browse…');
    assert.equal(await path.inputValue(), 'C:/Photos');
    await page.getByText('C:/initial').waitFor();
    await press('Use folder');
    await page.getByText('C:/Photos/Weedout Library').waitFor();
    await focused(path);
    await page.keyboard.press('Escape');
    await page.getByRole('dialog').waitFor({ state: 'hidden' });
    await focused(button('Library storage'));
    await press('Library (1)');
    const search = page.getByLabel('Search filenames');
    await focused(search);
    await search.dispatchEvent('dragover');
    await page.getByText('Release to open').waitFor();
    await search.dispatchEvent('dragleave');
    await page.getByText('Release to open').waitFor({ state: 'hidden' });
    await focused(search);
    await page.getByRole('heading', { name: 'Library', exact: true }).waitFor();
    assert.equal(await button('Open photo').count(), 0);
    await search.fill('missing');
    await press('Clear filters');
    await focused(search);
    await press('Tags for sun.png');
    const tags = page.getByLabel('Comma-separated tags');
    await focused(tags);
    await tags.fill('draft');
    await page.keyboard.press('Escape');
    await focused(button('Tags for sun.png'));
    await press('Tags for sun.png');
    assert.equal(await tags.inputValue(), '');
    await tags.fill('Coast');
    await tags.press('Enter');
    await button('Coast').waitFor();
    await focused(button('Tags for sun.png'));
    await press('Back to Home');
    await focused(button('Library (1)'));
    const modal = page.getByRole('dialog');
    const fits = async () => assert.ok(await page.evaluate(() =>
      document.documentElement.scrollWidth <= innerWidth &&
      [...document.querySelectorAll('[role=dialog], dialog[open]')].every(el =>
        el.scrollWidth <= el.clientWidth && el.getBoundingClientRect().bottom <= innerHeight)));
    for (const title of ['Settings', 'Library storage', 'Manage models']) {
      if (title === 'Manage models') await page.keyboard.press('Control+m');
      else await press(title);
      await modal.waitFor();
      await page.keyboard.press('Tab');
      assert.ok(await modal.evaluate(el => el.contains(document.activeElement)));
      if (title === 'Settings') {
        const panel = modal.getByRole('tabpanel', { name: 'General' });
        const install = button('Install NVIDIA acceleration');
        await install.scrollIntoViewIfNeeded();
        assert.ok(await panel.evaluate(el => el.scrollTop > 0 && el.scrollWidth <= el.clientWidth));
        await install.focus();
        await page.keyboard.press('Tab');
        assert.ok(await modal.evaluate(el => el.contains(document.activeElement)));
        await press('Install NVIDIA acceleration');
        await focused(button('Cancel'));
        await fits();
        await press('Accept both and download');
        await modal.getByRole('progressbar').waitFor();
        await fits();
        await page.evaluate(() => window.interrupt());
        await modal.getByRole('alert').waitFor();
        await focused(button('Retry NVIDIA setup'));
      }
      if (title === 'Manage models') {
        await modal.getByText('Could not check the model.').waitFor();
        assert.equal(await modal.getByText('Checking local model…').count(), 0);
        assert.equal(await modal.getByText(/Recommended ·|No eligible GPU/).count(), 0);
        await modal.getByText(/Hardware check failed/).waitFor();
        await press('Retry');
        const model = page.getByLabel('Model', { exact: true });
        await focused(model);
        const groups = () => model.evaluate(el => Object.fromEntries(
          [...el.querySelectorAll('optgroup')].map(group => [group.label, [...group.children].map(option => option.value)])));
        assert.deepEqual(await groups(), { Available: ['lite', 'general', 'portrait', 'extra'], 'Optional refinement': ['matte'] });
        await modal.getByRole('link', { name: 'BiRefNet v1' }).press('Enter');
        assert.equal(await page.evaluate(() => window.reference), 'https://github.com/ZhengPeng7/BiRefNet/releases/tag/v1');
        await modal.getByText('MIT covers the weights.').waitFor();
        await modal.getByRole('link', { name: 'MIT for weights' }).press('Enter');
        assert.equal(await page.evaluate(() => window.reference), 'https://github.com/ZhengPeng7/BiRefNet/issues/316#issuecomment-5120372022');
        assert.equal(await page.evaluate(() => !!window.acquired), false);
        await model.selectOption('general');
        await modal.getByText(/Recommended · BiRefNet General Lite/).waitFor();
        await model.selectOption('extra');
        await modal.getByText('Another segmenter').waitFor();
        assert.equal(await modal.getByRole('link').first().innerText(), 'checkpoint card');
        await modal.getByText('Extra usage conditions.').waitFor();
        assert.equal(await modal.getByText(/DIS5K/).count(), 0);
        await button('Repair').waitFor();
        assert.equal(await page.evaluate(() => localStorage.getItem('processing.model')), 'lite');
        await model.selectOption('portrait');
        await modal.getByText(/people and headshots/i).waitFor();
        await button('Repair').waitFor();
        await press('Use for new photos');
        await focused(model);
        await model.selectOption('matte');
        await modal.getByText('New photos · BiRefNet Portrait').waitFor();
        await modal.getByRole('link', { name: 'ViTMatte export' }).press('Enter');
        assert.equal(await page.evaluate(() => window.reference), 'https://github.com/danielgatis/rembg/pull/846');
        await modal.getByText(/noncommercial/).waitFor();
        assert.equal(await page.evaluate(() => !!window.acquired), false);
        await fits();
        await model.selectOption('general');
        await press('Use for new photos');
        await press('Download');
        await button('Retry').waitFor();
        assert.equal(await page.evaluate(() => window.acquired), 'general');
        await focused(button('Retry'));
        await press('Retry');
        await page.getByText(/Verified · SHA/).waitFor();
        await focused(page.getByLabel('Model', { exact: true }));
        assert.deepEqual(await groups(), { Installed: ['general'], Available: ['lite', 'portrait', 'extra'], 'Optional refinement': ['matte'] });
        await page.evaluate(() => { window.unsupported = true; window.capable = true; });
        await press('Rescan');
        await modal.getByText(/Optional CUDA setup requires/).waitFor();
        assert.equal(await modal.getByText('Check connection and retry.').count(), 0);
        await modal.getByText('Recommended · BiRefNet General', { exact: true }).waitFor();
        await modal.getByText(/NVIDIA eligible · CUDA unconfirmed/).waitFor();
      }
      await fits();
      await page.keyboard.press('Escape');
      await modal.waitFor({ state: 'hidden' });
      await focused(title === 'Manage models' ? page.getByRole('banner').getByRole('button', { name: title }) : button(title));
    }
    const animated = reducedMotion === 'no-preference';
    const drop = page.getByText('Drop an image');
    await drop.dispatchEvent('dragover');
    const release = page.getByText('Release to open');
    await release.waitFor();
    assert.equal(await release.evaluate(el => getComputedStyle(el.parentElement).transitionDuration !== '0s'), animated);
    await release.dispatchEvent('dragleave');
    await drop.waitFor();
    assert.equal(await page.evaluate(() => window.effects.some(el => el.getAttribute('role') === 'dialog')), animated);
    await press('sun.png');
    await page.waitForFunction(() => !!window.resumeOpen);
    await page.evaluate(() => { window.requestClose(); window.requestClose(); window.resumeOpen(); });
    await button('Remove background').waitFor();
    await page.getByRole('alert').filter({ hasText: /try closing again/i }).waitFor();
    assert.equal(await modal.count(), 0);
    assert.equal(await page.evaluate(() => window.closes), 0);
    await page.evaluate(() => { window.requestClose(); });
    await modal.getByText(/Library offline/).waitFor();
    await press('Keep editing');
    await button('Remove background').waitFor();
    await focused(button('← Home'));
    await press('Remove background');
    await page.getByText(/Trying CUDA/).waitFor();
    await page.evaluate(() => window.fallback());
    await page.getByText('CPU fallback · CUDA unavailable').waitFor();
    assert.equal(await page.getByText(/Trying CUDA/).count(), 0);
    await fits();
    assert.equal(await page.evaluate(() => window.segmenter), 'general');
    await page.evaluate(() => window.fail());
    await button('Retry').waitFor();
    await focused(button('Retry'));
    await press('Retry');
    await button('Erase').waitFor();
    await page.keyboard.press('Control+m');
    await page.getByLabel('Model', { exact: true }).selectOption('extra');
    await press('Repair');
    await modal.getByText('Downloading · 50%').waitFor();
    await page.keyboard.press('Escape');
    await modal.waitFor({ state: 'hidden' });
    await page.keyboard.press('Control+m');
    await modal.getByText('Downloading · 50%').waitFor();
    await press('Cancel');
    await modal.getByText('Download cancelled.').waitFor();
    await focused(button('Retry'));
    await press('Retry');
    await focused(button('Cancel'));
    await page.keyboard.press('Escape');
    await modal.waitFor({ state: 'hidden' });
    await page.evaluate(() => window.cancelModel());
    await page.keyboard.press('Control+m');
    await modal.getByText('Download cancelled.').waitFor();
    await press('Rescan');
    await button('Repair').waitFor();
    await focused(page.getByLabel('Model', { exact: true }));
    assert.equal(await modal.getByText('Download cancelled.').count(), 0);
    assert.equal(await page.evaluate(() => localStorage.getItem('processing.model')), 'general');
    await page.getByLabel('Model', { exact: true }).selectOption('lite');
    await press('Use for new photos');
    await page.keyboard.press('Escape');
    await modal.waitFor({ state: 'hidden' });
    await button('Erase').waitFor();
    assert.equal(await page.evaluate(() => localStorage.getItem('processing.model')), 'lite');
    assert.equal(await page.getByLabel('Next model').locator('option:checked').innerText(), 'General');
    await page.getByText('CPU fallback · CUDA unavailable').waitFor();
    await page.getByText('Adjust mask', { exact: true }).press('Enter');
    const device = animated ? 'CUDA' : 'CPU fallback · CUDA unavailable';
    await page.evaluate(label => window.matteDevice = label, device);
    await press('Soft edges');
    await page.getByText('Alpha Matting · CPU', { exact: true }).waitFor();
    await page.evaluate(() => window.finishAlpha());
    await page.getByText(/did not converge/).waitFor();
    assert.equal(await button('Standard').getAttribute('aria-pressed'), 'true');
    // The error arrives before the authoritative PNG and edit state finish loading.
    await button('Clean edges').and(page.locator(':enabled')).waitFor();
    await press('Clean edges');
    await page.getByText('Cleanup · CPU', { exact: true }).waitFor();
    await button('Clean edges').and(page.locator('[aria-pressed=true]')).waitFor();
    // The new preview can still be loading after the mode changes.
    await button('Fine detail').and(page.locator(':enabled')).waitFor();
    await press('Fine detail');
    const attempt = page.getByText(/Trying CUDA/);
    await attempt.waitFor();
    await page.evaluate(() => window.finishMatte());
    await page.getByText(`ViTMatte · ${device} · Cleanup · CPU`, { exact: true }).waitFor();
    assert.equal(await attempt.count(), 0);
    await fits();
    assert.ok(await page.locator('canvas').evaluate(el => el.clientHeight >= 96));
    await button('Undo').and(page.locator(':enabled')).waitFor();
    const hex = page.getByLabel('Preview HEX');
    await hex.fill('#d5fb82');
    const height = await page.locator('canvas').evaluate(el => el.clientHeight);
    await hex.fill('invalid');
    await fits();
    assert.equal(await page.locator('canvas').evaluate(el => el.clientHeight), height);
    const hint = await page.getByRole('alert').filter({ hasText: '#RRGGBB' }).boundingBox();
    assert.ok(hint.x >= 0 && hint.x + hint.width <= page.viewportSize().width);
    await hex.press('Escape');
    await focused(hex);
    await hex.press('Tab');
    await page.keyboard.press('Control+z');
    await button('Redo').and(page.locator(':enabled')).waitFor();
    await page.keyboard.press('Control+y');
    await button('Undo').and(page.locator(':enabled')).waitFor();
    await page.keyboard.press('Control+s');
    await page.getByText('PNG saved.').waitFor();
    if (animated) await page.waitForFunction(() => window.effects.some(el => el.tagName === 'CANVAS') &&
      window.effects.some(el => el.textContent === 'PNG saved.'));
    else assert.equal(await page.evaluate(() => window.effects.length), 0);
    await page.keyboard.press('Escape');
    await focused(button('Resume edit sun.png'));
    await page.evaluate(() => window.privateWork = true);
    const closeDuringReplace = async () => {
      await modal.getByText('Discard private photo?').waitFor();
      await page.evaluate(() => { window.requestClose(); window.requestClose(); });
      await modal.getByRole('alert').filter({ hasText: /try closing again/i }).waitFor();
      await focused(button('Keep editing'));
    };
    await press('View library');
    await focused(search);
    await press('sun.png');
    await closeDuringReplace();
    await fits();
    await page.keyboard.press('Escape');
    await modal.waitFor({ state: 'hidden' });
    await button('sun.png').and(page.locator(':enabled')).waitFor();
    await focused(button('sun.png'));
    await press('Back to Home');
    await focused(button('View library'));
    await button('Resume edit sun.png').waitFor();
    const chooser = page.waitForEvent('filechooser');
    await page.keyboard.press('Control+o');
    await (await chooser).setFiles([]);
    await page.evaluate(() => window.delaySave = true);
    await press('sun.png');
    await closeDuringReplace();
    await press('Discard');
    await button('← Home').waitFor();
    assert.equal(await modal.count(), 0);
    assert.equal(await page.evaluate(() => window.closes), 0);
    assert.equal(await page.getByText('Saved to Library', { exact: true }).count(), 0);
    await page.evaluate(() => window.saved());
    await page.getByText('Saved to Library', { exact: true }).waitFor();
    await press('← Home');
    await page.evaluate(() => { window.failPreview = true; window.delaySave = false; });
    await press('sun.png');
    await press('Discard');
    await button('← Home').waitFor();
    await page.getByRole('alert').filter({ hasText: 'preview' }).waitFor();
    assert.equal(await button('Remove background').count(), 0);
    await page.evaluate(() => { window.failPreview = false; window.recovered = true; });
    await press('Retry preview');
    await button('Erase').waitFor();
    await page.evaluate(() => {
      localStorage.setItem('processing.model', 'general');
      localStorage.setItem('processing.preload', 'true');
      localStorage.setItem('processing.device', 'cpu');
    });
    await page.reload();
    await page.getByText('Preloaded · BiRefNet General · CPU only', { exact: true }).waitFor();
    assert.deepEqual(await page.evaluate(() => window.preload), { model: 'general', cpu: true });
    await page.evaluate(() => {
      localStorage.setItem('processing.model', 'obsolete');
      sessionStorage.failCatalog = 'yes';
    });
    await page.reload();
    await page.getByText(/Catalog unavailable.*preload skipped/i).waitFor();
    assert.equal(await page.evaluate(() => window.preload), undefined);
    await page.keyboard.press('Control+m');
    await modal.getByText('Could not load the catalog.').waitFor();
    await page.evaluate(() => delete sessionStorage.failCatalog);
    await press('Retry');
    await modal.getByText('New photos · BiRefNet General Lite').waitFor();
    await modal.getByText('Recommended · BiRefNet General Lite').waitFor();
    await modal.getByText('4 threads · 16 GiB RAM · CPU only').waitFor();
    await page.getByLabel('Model', { exact: true }).selectOption('extra');
    await press('Use for new photos');
    await page.keyboard.press('Escape');
    await modal.waitFor({ state: 'hidden' });
    await press('sun.png');
    await page.waitForFunction(() => !!window.resumeOpen);
    await page.evaluate(() => window.resumeOpen());
    assert.equal(await page.getByLabel('Next model').locator('option:checked').innerText(), 'Extra model');
    await page.close();
  }
} finally {
  await browser.close();
  server.httpServer.close();
}
