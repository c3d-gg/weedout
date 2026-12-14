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
    window.isTauri = true;
    window.requests = [];
    window.__TAURI_INTERNALS__ = {
      transformCallback: () => 1,
      async invoke(command, args) {
        if (command === 'check_update') {
          window.requests.push('check');
          return '2.0.0';
        }
        if (command === 'download_update') {
          window.requests.push('download ' + args.version);
          if (sessionStorage.invalid) throw 'verification';
          return 'Weedout-2.0.0-windows-x64.zip';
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
  await page.evaluate(() => sessionStorage.invalid = 'yes');
  await button('Download Weedout 2.0.0').click();
  await page.getByText(/Download discarded/).waitFor();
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
} finally {
  await browser?.close();
  await server.close();
}
