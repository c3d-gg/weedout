import assert from 'node:assert/strict';
import { chromium } from 'playwright-core';
import { preview } from 'vite';

const server = await preview({ preview: { host: '127.0.0.1', port: 0 } });
let browser;
try {
  browser = await chromium.launch({ channel: process.env.UI_BROWSER || 'msedge' });
  const page = await browser.newPage({ viewport: { width: 480, height: 600 } });
  page.setDefaultTimeout(3000);
  const button = name => page.getByRole('button', { name, exact: true });
  const choice = name => page.getByRole('checkbox', { name, exact: true });
  async function setup(options = {}) {
    await page.goto(server.resolvedUrls.local[0] + '?' + new URLSearchParams(options));
    await button('Settings').waitFor();
    await page.keyboard.press('Control+m');
    await button('Set up offline use').click();
    await choice('General').waitFor();
  }
  await page.addInitScript(() => {
    const options = new URLSearchParams(location.search);
    if (!options.has('manage')) localStorage.setItem('processing.model', options.get('model') || 'lite');
    let installed = options.has('extras') ? ['lite', 'matte', 'nvidia'] : ['lite', 'general'];
    if (options.has('slowAdvice')) installed.push('portrait');
    const downloaded = new Set();
    window.attempts = 0;
    window.transfers = [];
    window.__TAURI_INTERNALS__ = {
      transformCallback: callback => { window.progress = callback; return 1; },
      invoke: async (command, args) => {
        const sizes = { general: 970, portrait: 970, lite: 220, matte: 40 };
        if (command === 'component_storage' && !options.has('manage')) {
          window.storageReads = (window.storageReads || 0) + 1;
          return [...downloaded].map(id => [id, sizes[id] * 1e6]);
        }
        if (options.has('manage')) {
          if (command === 'install_nvidia') {
            await new Promise(resolve => window.finish = resolve);
            installed.push('nvidia');
            return;
          }
          if (command === 'component_storage') return installed.map(id => [id, id === 'nvidia' ? 3e9 : sizes[id] * 1e6]);
          if (command === 'nvidia_status') return [installed.includes('nvidia') ? 'Verify' : 'Install', 2e9];
          if (command === 'remove_component') {
            if (++window.attempts === 1 && !options.has('extras') && !options.has('slowAdvice')) throw 'Files in use';
            installed = installed.filter(id => id !== args.component);
            return;
          }
          if (command === 'model_status') return ['source', sizes[args.model] * 1e6,
            installed.includes(args.model) ? 'verified' : 'missing', false, 'digest'];
        }
        if (command === 'library_entries') return [];
        if (command === 'plugin:event|listen') return 1;
        if (command === 'model_catalog') return Object.keys(sizes).map(id =>
          ({ id, label: id, purpose: id, refinement: id === 'matte', references: id === 'general' ? ['MIT for weights'] : [], notice: id === 'general' ? 'MIT covers the weights.' : '' }));
        if (command === 'model_recommendation') {
          if (options.has('slowAdvice')) {
            if (window.attempts) await new Promise(resolve => window.releaseAdvice = resolve);
            return ['lite', 0, 4, false];
          }
          if (options.has('rescan')) {
            options.delete('rescan');
            throw 'Hardware unavailable';
          }
          return ['general', 12, 32, true];
        }
        if (command === 'model_status') return ['https://example.org/' + args.model,
          sizes[args.model] * 1e6, downloaded.has(args.model) || options.get('installed') === args.model ? 'verified' : 'missing', false, args.model === 'general' ? 'general-digest' : 'digest'];
        if (command === 'nvidia_status') return options.has('unsupported') ? ['Unavailable', 0] : options.has('cuda') ? ['Verify', 2e9] : ['Install', 2e9];
        if (command === 'cancel_model') {
          if (options.has('earlyCancel')) {
            options.delete('earlyCancel');
            window.progress({ index: 1, message: 1 });
            return;
          }
          return window.cancel();
        }
        if (command === 'download_model' || command === 'install_nvidia') {
          const id = args.model ?? 'nvidia';
          if (id === 'nvidia' && !args.acceptedTerms) throw 'Missing consent';
          window.transfers.push(id);
          const first = window.transfers.filter(value => value === id).length === 1;
          if (options.has('interrupt') && first && id === (options.get('interrupt') === 'portrait' ? 'portrait' : 'lite')) {
            window.progress({ index: 0, message: sizes[id] * 1e6 });
            await new Promise((_, reject) => window.cancel = () => reject('Download cancelled.'));
          }
          if (first && id === options.get('fail')) throw 'Verification failed.';
          window.progress({ index: 0, message: id === 'general' ? 485e6 : 1e6 });
          if (id === 'general') await new Promise(resolve => window.finish = resolve);
          downloaded.add(id);
          return;
        }
        throw new Error(command);
      },
    };
  });
  await page.goto(server.resolvedUrls.local[0] + '?manage');
  await page.getByRole('complementary', { name: 'Processing' }).getByRole('button', { name: 'Models' }).click();
  await page.getByRole('tab', { name: 'Models', selected: true }).waitFor();
  await page.getByText('Installed · 1.19 GB').waitFor();
  await button('Verify').click();
  await button('Remove lite').click();
  await page.getByText(/Free up to 220 MB/).waitFor();
  assert.ok(await button('Keep files').evaluate(el => el === document.activeElement));
  await button('Keep files').press('Enter');
  assert.ok(await button('Remove lite').evaluate(el => el === document.activeElement));
  assert.equal(await page.evaluate(() => window.attempts), 0);
  await button('Remove lite').click();
  await button('Confirm removal').click();
  await page.getByRole('alert').filter({ hasText: 'Files in use' }).waitFor();
  await page.getByText('New photos · lite').waitFor();
  await button('Remove lite').click();
  await button('Confirm removal').click();
  await page.getByText('New photos · general').waitFor();
  await page.getByText('Installed · 970 MB').waitFor();
  await page.getByLabel('Model', { exact: true }).selectOption('general');
  await button('Remove general').click();
  await button('Confirm removal').click();
  await page.getByText(/Install a removal model to process new photos/).waitFor();
  await page.reload();
  await button('Settings').waitFor();
  assert.equal(await page.evaluate(() => localStorage.getItem('processing.model')), 'general');

  await page.goto(server.resolvedUrls.local[0] + '?manage&slowAdvice');
  await page.keyboard.press('Control+m');
  await button('Remove general').click();
  await button('Confirm removal').click();
  await page.waitForFunction(() => !!window.releaseAdvice);
  await page.evaluate(() => window.releaseAdvice());
  await page.getByText('New photos · lite').waitFor();

  await page.goto(server.resolvedUrls.local[0] + '?manage');
  await button('Settings').click();
  await button('Install NVIDIA acceleration').click();
  await button('Accept both and download').click();
  await page.getByRole('tab', { name: 'Models' }).click();
  await page.getByText(/Storage and model status will refresh/).waitFor();
  await page.evaluate(() => window.finish());
  await page.getByText('Installed · 4.19 GB').waitFor();
  await button('Remove NVIDIA acceleration').waitFor();

  await page.goto(server.resolvedUrls.local[0] + '?manage&extras');
  await button('Fine detail').click();
  await page.reload();
  await page.getByRole('button', { name: 'Fine detail', pressed: true }).waitFor();
  await page.getByRole('banner').getByText('Ready to import').waitFor();
  await page.keyboard.press('Control+m');
  await page.getByText('Installed · 3.26 GB').waitFor();
  await button('Remove NVIDIA acceleration').click();
  await page.getByText(/Free up to 3.00 GB/).waitFor();
  await button('Confirm removal').click();
  await page.getByText(/Automatic will fall back to CPU/).waitFor();
  await button('Manage Fine detail').click();
  await button('Remove matte').click();
  await page.getByText(/cannot download a replacement/).waitFor();
  await button('Confirm removal').click();
  await page.getByText(/Fine detail removed/).waitFor();
  await page.keyboard.press('Escape');
  await page.getByRole('button', { name: 'Standard', pressed: true }).waitFor();
  await page.getByText(/NVIDIA acceleration needs a download/).waitFor();

  await page.goto(server.resolvedUrls.local[0]);
  await page.getByRole('banner').getByText('Model needed').waitFor();
  assert.ok(await button('Select image').isEnabled());
  const tour = button('Quick tour');
  await tour.press('Enter');
  await page.getByText(/processed on this PC/).waitFor();
  await button('Skip tour').press('Enter');
  await page.waitForFunction(() => document.activeElement?.getAttribute('aria-label') === 'Quick tour');
  assert.deepEqual(await page.evaluate(() => window.transfers), []);
  await page.reload();
  assert.ok(await button('Select image').isEnabled());
  assert.equal(await page.getByRole('dialog').count(), 0);
  await tour.click();
  await button('Next').press('Enter');
  await page.getByText(/Recommended · General/).waitFor();
  await page.getByText(/NVIDIA eligible · CUDA unconfirmed/).waitFor();
  await page.getByRole('region', { name: 'Offline setup' }).getByText('General Lite for lower memory use.', { exact: true }).waitFor();
  await choice('Portrait').check();
  await button('Back').click();
  await button('Next').click();
  assert.ok(await choice('Portrait').isChecked());
  await choice('Portrait').uncheck();
  await button('Continue').press('Enter');
  await page.getByText(/Compare.*Erase.*Restore/).waitFor();
  await button('Get started').press('Enter');
  await button('Select image').waitFor();
  assert.deepEqual(await page.evaluate(() => window.transfers), []);

  await page.goto(server.resolvedUrls.local[0] + '?installed=lite&fail=portrait');
  await button('Settings').click();
  const replay = button('Replay tour');
  await page.getByRole('dialog').getByRole('checkbox', { name: /Save imports/ }).check();
  await replay.press('Enter');
  await page.getByText(/Save imports is on/).waitFor();
  await button('Next').click();
  assert.ok(await choice('Light').isDisabled());
  assert.ok(await choice('Fine detail / ViTMatte').isDisabled());
  await page.getByText(/conversion rights are under review/).waitFor();
  await choice('Portrait').check();
  await button('Download selected').click();
  await page.getByText(/Verification failed/).waitFor();
  await page.getByText('Active model · Light').waitFor();
  await button('Retry unfinished').click();
  await page.getByText(/Download total.*0 MB/).waitFor();
  await button('Continue').click();
  await button('Get started').click();
  await replay.waitFor();
  assert.ok(await replay.evaluate(el => el === document.activeElement));
  assert.ok(await page.getByRole('dialog').getByRole('checkbox', { name: /Save imports/ }).isChecked());
  assert.deepEqual(await page.evaluate(() => window.transfers), ['portrait', 'portrait']);

  const names = ['General', 'Portrait', 'Light', 'NVIDIA acceleration'];
  await page.goto(server.resolvedUrls.local[0] + '?rescan');
  await tour.click();
  await button('Next').click();
  await page.getByText(/Hardware check failed/).waitFor();
  await choice('Portrait').check();
  await button('Rescan').click();
  await page.getByText(/Recommended · General/).waitFor();
  assert.ok(await choice('Portrait').isChecked());
  for (const name of names) await choice(name).check();
  await page.getByText(/Download total.*4.16 GB/).waitFor();
  const accept = button('Accept both and download');
  await accept.click();
  await page.getByText(/Downloading · 50%/).waitFor();
  await page.evaluate(() => window.finish());
  await page.getByText('Active model · General').waitFor();
  await button('Continue').click();
  await button('Get started').click();
  assert.equal(await page.getByRole('combobox', { name: 'Next model' }).inputValue(), 'general');
  assert.deepEqual(await page.evaluate(() => window.transfers), ['general', 'portrait', 'lite', 'nvidia']);

  await page.goto(server.resolvedUrls.local[0] + '?installed=general&model=portrait');
  await button('Settings').click();
  await replay.click();
  await button('Next').click();
  await choice('General').waitFor();
  await button('Skip tour').click();
  await replay.waitFor();
  await page.keyboard.press('Escape');
  assert.equal(await page.getByRole('combobox', { name: 'Next model' }).inputValue(), 'portrait');
  assert.deepEqual(await page.evaluate(() => window.transfers), []);

  await setup();
  await page.getByText('MIT covers the weights.', { exact: true }).waitFor();
  assert.equal(await page.getByRole('link', { name: 'MIT for weights' }).getAttribute('href'),
    'https://github.com/ZhengPeng7/BiRefNet/issues/316#issuecomment-5120372022');
  await page.getByText(/970,000,000 bytes.*SHA-256.*general-digest/).waitFor();
  assert.deepEqual(await page.evaluate(() => window.transfers), []);
  for (const name of names) await choice(name).check();
  await page.getByText(/Download total.*4.16 GB/).waitFor();
  await choice('Light').uncheck();
  await page.getByText(/Download total.*3.94 GB/).waitFor();
  await page.getByText(/example.org\/portrait/).waitFor();
  await page.getByText(/PyPI/).waitFor();
  await page.getByText(/installed model storage.*0 MB/i).waitFor();
  await choice('Light').check();
  const submit = button('Download selected');
  await accept.dblclick();
  await page.getByText(/Downloading · 50%/).waitFor();
  await page.evaluate(() => window.finish());
  await page.getByText('Active model · General').waitFor();
  assert.deepEqual(await page.evaluate(() => window.transfers), ['general', 'portrait', 'lite', 'nvidia']);
  await page.getByText(/Download total.*0 MB/).waitFor();
  await button('Continue').click();
  await page.getByText('New photos · general').waitFor();
  await setup({ fail: 'nvidia' });
  await choice('Portrait').check();
  await choice('NVIDIA acceleration').check();
  for (const attempt of [1, 2]) {
    for (const name of ['CUDA agreement', 'cuDNN agreement'])
      await page.getByRole('link', { name, exact: true }).waitFor();
    assert.equal(await submit.count(), 0);
    await accept.click();
    if (attempt === 1) await page.getByText(/Verification failed/).waitFor();
  }
  await page.getByText(/Download total.*0 MB/).waitFor();
  assert.deepEqual(await page.evaluate(() => window.transfers), ['portrait', 'nvidia', 'nvidia']);

  await setup({ unsupported: true });
  assert.ok(await choice('NVIDIA acceleration').isDisabled());
  await page.getByText(/Requires a supported NVIDIA/).waitFor();
  assert.ok(await choice('Fine detail / ViTMatte').isDisabled());
  await page.getByText(/Extras alone cannot remove backgrounds/).waitFor();
  await button('Continue').click();
  assert.deepEqual(await page.evaluate(() => window.transfers), []);

  await setup({ installed: 'lite', cuda: true });
  assert.ok(await choice('Light').isDisabled());
  assert.ok(await choice('NVIDIA acceleration').isDisabled());
  await page.getByText(/Installed model storage · 220 MB/).waitFor();
  await choice('General').check();
  await page.getByText(/Download total.*970 MB/).waitFor();
  await submit.click();
  await page.waitForFunction(() => !!window.finish);
  await page.evaluate(() => window.finish());
  await button('Continue').click();
  await page.getByText('New photos · lite').waitFor();
  assert.deepEqual(await page.evaluate(() => window.transfers), ['general']);
  await setup({ installed: 'general' });
  await page.getByText('Active model · General').waitFor();
  await button('Continue').click();
  await page.getByText('New photos · general').waitFor();
  assert.deepEqual(await page.evaluate(() => window.transfers), []);

  await setup({ interrupt: true, earlyCancel: true });
  await choice('Light').check();
  await submit.click();
  await button('Cancel downloads').click();
  await page.getByText('Download cancelled.').waitFor();

  await setup({ interrupt: 'portrait' });
  for (const name of ['General', 'Portrait', 'Light']) await choice(name).check();
  await submit.click();
  await page.waitForFunction(() => !!window.finish);
  await page.evaluate(() => window.finish());
  await page.getByText('Verifying…').waitFor();
  await button('Cancel downloads').click();
  await page.getByText('Download cancelled.').waitFor();
  await page.getByText('Cancelled before download').waitFor();
  await page.getByText('Active model · General').waitFor();
  assert.deepEqual(await page.evaluate(() => window.transfers), ['general', 'portrait']);
  await button('Retry unfinished').click();
  await page.getByText(/Download total.*0 MB/).waitFor();
  assert.deepEqual(await page.evaluate(() => window.transfers), ['general', 'portrait', 'portrait', 'lite']);

  await page.keyboard.press('Escape');
  await page.getByRole('dialog').waitFor({ state: 'hidden' });
  const panel = page.getByRole('complementary', { name: 'Processing' });
  await panel.getByText(/Objects, pets and scenes/).waitFor();
  assert.equal(await panel.getByText(/Download General/).count(), 0);

  await setup({ fail: 'lite' });
  for (const name of ['Portrait', 'Light', 'NVIDIA acceleration']) await choice(name).check();
  await accept.click();
  await page.getByText('Verification failed.', { exact: false }).waitFor();
  await page.getByText('Active model · Portrait').waitFor();
  await button('Retry unfinished').click();
  await page.getByText(/Download total.*0 MB/).waitFor();
  assert.deepEqual(await page.evaluate(() => window.transfers), ['portrait', 'lite', 'nvidia', 'lite']);
  await button('Continue').click();
  await page.getByText('New photos · portrait').waitFor();

  await page.goto(server.resolvedUrls.local[0]);
  await button('Settings').waitFor();
  await page.keyboard.press('Control+m');
  await page.getByLabel('Model', { exact: true }).selectOption('general');
  const beforeTransfer = await page.evaluate(() => window.storageReads);
  await button('Download').click();
  await page.getByText(/Downloading · 50%/).waitFor();
  const installGpu = button('Install NVIDIA acceleration');
  const offered = [await installGpu.isVisible()];
  await page.getByRole('tab', { name: 'General' }).click();
  offered.push(await installGpu.isVisible());
  assert.deepEqual(offered, [false, false], 'NVIDIA setup must wait on both Settings tabs');
  await page.getByText(/Model download in progress/).waitFor();
  await page.getByRole('tab', { name: 'Models' }).click();
  await page.getByRole('progressbar', { name: 'Model download' }).waitFor();
  assert.ok(await button('Cancel').isEnabled());
  assert.equal(await page.evaluate(() => window.storageReads), beforeTransfer);
  assert.equal(await page.getByText(/Open Models to view progress/).count(), 0);
  assert.deepEqual(await page.evaluate(() => window.transfers), ['general']);
  await page.keyboard.press('Escape');
  await tour.click();
  await button('Next').click();
  await choice('Portrait').check();
  assert.ok(await submit.isDisabled());
  await page.evaluate(() => window.finish());
  await submit.click();
  assert.ok(await choice('General').isDisabled());
  await page.getByText(/Download total.*0 MB/).waitFor();
  assert.deepEqual(await page.evaluate(() => window.transfers), ['general', 'portrait']);

  async function dismissTransfer() {
    await page.goto(server.resolvedUrls.local[0]);
    await tour.click();
    await button('Next').click();
    await choice('General').check();
    await submit.click();
    await page.getByText(/Downloading · 50%/).waitFor();
    await button('Skip tour').click();
    await page.getByRole('dialog').waitFor({ state: 'hidden' });
  }
  const next = page.getByRole('combobox', { name: 'Next model' });
  await setup();
  await page.keyboard.press('Escape');
  await page.getByRole('dialog').waitFor({ state: 'hidden' });
  await page.keyboard.press('Control+m');
  await button('Verify').waitFor();

  await dismissTransfer();
  await page.keyboard.press('Control+m');
  await button('Verify').waitFor();
  assert.ok(await button('Verify').isDisabled());
  assert.ok(await button('Rescan').isDisabled());
  assert.equal(await page.evaluate(() => window.storageReads || 0), 0);
  await page.evaluate(() => window.finish());
  await page.getByText('Installed · 970 MB').waitFor();
  await page.getByLabel('Model', { exact: true }).selectOption('general');
  await button('Remove general').waitFor();

  await dismissTransfer();
  await page.evaluate(() => window.finish());
  await page.waitForFunction(() => localStorage.getItem('processing.model') === 'general');
  assert.equal(await next.inputValue(), 'general');

  await dismissTransfer();
  await panel.getByRole('button', { name: 'Manage models' }).click();
  await page.getByText(/Storage and model status will refresh/).waitFor();
  assert.equal(await button('Download').count(), 0);
  await page.keyboard.press('Escape');
  await page.getByRole('dialog').waitFor({ state: 'hidden' });
  await page.evaluate(() => window.finish());
  await page.waitForFunction(() => localStorage.getItem('processing.model') === 'general');
  assert.equal(await panel.getByText(/Download General/).count(), 0);
  assert.deepEqual(await page.evaluate(() => window.transfers), ['general']);

  await dismissTransfer();
  await next.selectOption('portrait');
  await page.evaluate(() => window.finish());
  await page.getByText(/NVIDIA acceleration needs a download/).waitFor();
  assert.equal(await next.inputValue(), 'portrait');

  await setup();
  await choice('General').check();
  await choice('NVIDIA acceleration').check();
  await accept.click();
  await page.getByText(/Downloading · 50%/).waitFor();
  await page.keyboard.press('Escape');
  await page.getByRole('dialog').waitFor({ state: 'hidden' });
  await button('Settings').click();
  await page.getByText(/Offline setup in progress/).waitFor();
  await page.keyboard.press('Escape');
  await page.getByRole('dialog').waitFor({ state: 'hidden' });
  await page.keyboard.press('Control+m');
  await page.getByText(/Downloading · 50%/).waitFor();
  await page.evaluate(() => window.finish());
  await page.getByText(/Download total.*0 MB/).waitFor();
  assert.equal(await page.evaluate(() => localStorage.getItem('processing.model')), 'general');
  assert.deepEqual(await page.evaluate(() => window.transfers), ['general', 'nvidia']);
  console.log('Batch setup journeys passed');
} finally {
  await browser?.close();
  await server.close();
}
