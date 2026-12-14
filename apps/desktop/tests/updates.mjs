import assert from 'node:assert/strict';
import { chromium } from 'playwright-core';
import { createServer } from 'vite';

const server = await createServer({ server: { port: 0, strictPort: false } });
await server.listen();
let browser;
try {
  browser = await chromium.launch({ channel: process.env.UI_BROWSER || 'msedge' });
  const page = await browser.newPage({ viewport: { width: 480, height: 320 }, deviceScaleFactor: 2 });
  page.setDefaultTimeout(3000);
  const button = name => page.getByRole('button', { name, exact: true });
  const openUpdates = async () => {
    await button('Settings').click();
    await page.getByRole('tab', { name: 'Updates' }).click();
  };
  const requests = () => page.evaluate(() => window.requests);
  // Each navigation starts with one undoable correction.
  await page.addInitScript(() => {
    let edited = true;
    window.editHistory = {
      apply(action) {
        edited = action === 'redo';
      },
      state() {
        return { model: 'Light', device: 'CPU', corrected: edited, width: 300, height: 150,
          undo: edited, redo: !edited, reset: edited, settings: [0, 0, 0], edge: 'standard' };
      },
    };
  });
  await page.goto(server.resolvedUrls.local[0] + 'tests/fixtures/updates.html');
  await openUpdates();
  assert.deepEqual(await requests(), []);
  await button('Check now').click();
  await page.getByText(/Weedout is up to date/).waitFor();
  await page.reload();
  await openUpdates();
  await page.getByText(/Weedout is up to date/).waitFor();
  assert.deepEqual(await requests(), []);
  const startup = page.getByLabel('Check for updates at startup');
  await startup.check();
  await page.evaluate(() => sessionStorage.outcome = 'offline');
  await page.reload();
  await button('Select image').waitFor();
  await openUpdates();
  assert.ok(await startup.isChecked());
  await page.getByText(/offline/i).waitFor();
  assert.deepEqual(await requests(), ['check']);
  await startup.uncheck();
  await page.evaluate(() => sessionStorage.outcome = 'available');
  await page.reload();
  await openUpdates();
  assert.deepEqual(await requests(), []);
  await button('Check now').click();
  await page.getByText(/Weedout 2.0.0 is available/).waitFor();
  assert.deepEqual(await requests(), ['check']);
  const automatic = page.getByLabel('Install updates automatically');
  assert.ok(await automatic.isDisabled());
  await page.evaluate(() => {
    sessionStorage.supportsAuto = 'yes';
    sessionStorage.preparation = 'verificationFailed';
  });
  await page.reload();
  await openUpdates();
  assert.equal(await automatic.isChecked(), false);
  await automatic.check();
  await page.reload();
  await openUpdates();
  assert.ok(await automatic.isChecked());
  assert.equal(await startup.isChecked(), false);
  assert.deepEqual(await requests(), []);
  await button('Check now').click();
  await page.getByText(/Verification failed/).waitFor();
  assert.deepEqual(await requests(), ['check', 'prepare 2.0.0']);
  await page.evaluate(() => sessionStorage.preparation = 'deferred');
  await button('Check now').click();
  await page.getByText(/Verified.*next launch/).waitFor();
  await startup.check();
  await page.evaluate(() => sessionStorage.delay = 'yes');
  await page.reload();
  await button('test.png').click();
  await button('Undo').click();
  await page.evaluate(() => window.finishCheck());
  await page.waitForFunction(() => window.requests.length === 2);
  await button('Redo').click();
  await button('Undo').and(page.locator(':enabled')).waitFor();
  assert.deepEqual(await requests(), ['check', 'prepare 2.0.0']);
  // Exercise the production adapter using a synthetic Tauri bridge.
  await page.addInitScript(() => {
    let photo;
    window.isTauri = true;
    window.requests = [];
    window.__TAURI_INTERNALS__ = {
      transformCallback: () => 1,
      async invoke(command, args, options) {
        if (command === 'open_photo') {
          if (options.headers['x-library-name']) window.requests.push('retain');
          return photo = args;
        }
        if (command === 'save_to_library' || command === 'close_document') window.requests.push(command);
        if (command === 'save_status') return ['empty', ''];
        if (command === 'process_photo' || command === 'accept_processing') return true;
        if (command === 'processing_preview') return photo;
        if (command === 'edit_photo') {
          window.editHistory.apply(args.action);
          return photo;
        }
        if (command === 'edit_state') return window.editHistory.state();
        if (command === 'check_update') {
          window.requests.push('check');
          if (sessionStorage.checkError) throw sessionStorage.checkError;
          return '2.0.0';
        }
        if (command === 'download_update') {
          window.requests.push('download ' + args.version);
          if (sessionStorage.holdDownload) await new Promise(done => window.finishDownload = done);
          if (sessionStorage.invalid) throw sessionStorage.invalid;
          return 'Weedout-2.0.0-' + (sessionStorage.asset || 'windows-x64.zip');
        }
        if (command === 'library_entries' || command === 'model_catalog') return [];
        return null;
      },
    };
  });
  await page.evaluate(() => localStorage.clear());
  await page.goto(server.resolvedUrls.local[0]);
  await openUpdates();
  assert.deepEqual(await requests(), []);
  await button('Check now').click();
  for (const [error, recovery] of [
    ['verification', /Download discarded.*retry/i],
    ['exists', /different file.*move.*retry/i],
    ['read', /interrupted.*retry/i],
  ]) {
    await page.evaluate(code => sessionStorage.invalid = code, error);
    await button('Download Weedout 2.0.0').click();
    await page.getByText(recovery).waitFor();
    assert.equal(await page.getByText(/Verified Weedout/).count(), 0);
  }
  await page.evaluate(() => delete sessionStorage.invalid);
  await button('Download Weedout 2.0.0').click();
  await page.getByText(/Verified Weedout.*in Downloads/).waitFor();
  await page.getByLabel('Download updates automatically').check();
  await page.reload();
  await openUpdates();
  assert.deepEqual(await requests(), []);
  await startup.check();
  await page.reload();
  await openUpdates();
  await page.getByText(/Verified Weedout.*in Downloads/).waitFor();
  assert.deepEqual(await requests(), ['check', 'download 2.0.0']);
  // Switch copies without clearing the shared profile or either opt-in.
  for (const [asset, instructions] of [
    ['windows-x64-setup.exe', /run .*Setup/i],
    ['windows-x64.zip', /extract .*ZIP .*fresh folder/i],
    ['ubuntu-amd64.deb', /sudo apt install \.\/Weedout-2\.0\.0-ubuntu-amd64\.deb/],
    ['ubuntu-amd64.tar.gz', /extract .*tar\.gz .*fresh folder/i],
  ]) {
    await page.evaluate(name => sessionStorage.asset = name, asset);
    await page.reload();
    await openUpdates();
    const status = page.getByRole('status').filter({ hasText: 'Verified Weedout-2.0.0-' + asset });
    await status.waitFor();
    assert.match(await status.innerText(), /save your work and close Weedout/i);
    assert.match(await status.innerText(), instructions);
    assert.deepEqual(await requests(), ['check', 'download 2.0.0']);
  }
  for (const [error, recovery] of [
    ['missing', /no matching package.*check again/i],
    ['verification', /cannot verify.*check again/i],
    ['unsupported', /package format.*reinstall/i],
  ]) {
    await page.evaluate(code => sessionStorage.checkError = code, error);
    await page.reload();
    await openUpdates();
    await page.getByText(recovery).waitFor();
    assert.deepEqual(await requests(), ['check']);
    assert.equal(await button('Download Weedout 2.0.0').count(), 0);
  }
  await page.evaluate(() => delete sessionStorage.checkError);
  for (const invalid of [false, true]) {
    await page.evaluate(fail => {
      sessionStorage.holdDownload = 'yes';
      if (fail) sessionStorage.invalid = 'verification';
      else delete sessionStorage.invalid;
    }, invalid);
    await page.reload();
    await page.waitForFunction(() => !!window.finishDownload);
    const png = await page.evaluate(async () => {
      const blob = await new Promise(done => document.createElement('canvas').toBlob(done));
      return Array.from(new Uint8Array(await blob.arrayBuffer()));
    });
    await page.locator('input[type=file]').first().setInputFiles({
      name: 'private.png', mimeType: 'image/png', buffer: Buffer.from(png),
    });
    await button('Remove background').click();
    await button('Undo').click();
    await button('Redo').and(page.locator(':enabled')).waitFor();
    await page.evaluate(() => window.finishDownload());
    await openUpdates();
    await page.getByText(invalid ? /Download discarded/ : /Verified Weedout.*in Downloads/).waitFor();
    await page.keyboard.press('Escape');
    await button('Redo').click();
    await button('Undo').and(page.locator(':enabled')).waitFor();
    await button('Save to Library').waitFor();
    assert.deepEqual(await requests(), ['check', 'download 2.0.0']);
  }
} finally {
  await browser?.close();
  await server.close();
}
