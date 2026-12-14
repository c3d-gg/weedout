import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { copyFile, mkdtemp, readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { resolve } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { checkEdges } from './fixtures/edges.mjs';
import { chromium } from 'playwright-core';

const online = process.argv.includes('--download');
const general = process.argv.includes('--offline-general');
const portrait = process.argv.includes('--offline-portrait');
const switching = process.argv.includes('--offline-switch');
assert.ok([general, portrait, online, switching].filter(Boolean).length <= 1);
const selected = portrait ? 'portrait' : 'general';
const root = await mkdtemp(resolve(tmpdir(), 'weedout-model-'));
async function launch(offline) {
  const profile = resolve(root, offline ? 'offline' : 'fresh');
  const env = { ...process.env, WEEDOUT_WINDOW_DIR: resolve(root, 'window'), WEEDOUT_LIBRARY_DIR: resolve(root, 'library'), WEEDOUT_MODEL_DIR: root, WEEDOUT_CUDA_DIR: resolve(root, 'cuda'), WEBVIEW2_USER_DATA_FOLDER: profile,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: '--remote-debugging-port=0 --disable-background-networking --host-resolver-rules="MAP * ~NOTFOUND"' };
  delete env.WEEDOUT_WEIGHTS;
  if (offline || !online) {
    env.HTTPS_PROXY = env.https_proxy = 'http://127.0.0.1:1';
    delete env.NO_PROXY;
    delete env.no_proxy;
  }
  const app = spawn(resolve(process.env.CARGO_TARGET_DIR || '../../target', 'debug/weedout.exe'), [], { env });
  let browser;
  try {
    const deadline = Date.now() + 15000;
    let port;
    while (!port && Date.now() < deadline && app.exitCode === null) {
      await delay(100);
      port = (await readFile(resolve(profile, 'EBWebView/DevToolsActivePort'), 'utf8').catch(() => '')).split('\n')[0].trim();
    }
    assert.ok(port);
    browser = await chromium.connectOverCDP('http://127.0.0.1:' + port);
    const [context] = browser.contexts();
    const page = context.pages()[0] ?? await context.waitForEvent('page');
    page.setDefaultTimeout(8000);
    const button = name => page.getByRole('button', { name, exact: true });
    if (!switching) {
      await page.getByRole('banner').getByRole('button', { name: 'Manage models' }).waitFor();
      // Send input only to this launch's WebView, before any mouse interaction.
      // Visibility of a DOM node can precede WebView2's first presented frame.
      await page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
      const focused = await page.evaluate(() => document.hasFocus());
      await page.keyboard.press('Control+m');
      await page.getByRole('tab', { name: 'Models', selected: true }).waitFor().catch(error => {
        console.error('Document focused before Ctrl+M:', focused);
        throw error;
      });
      console.log('Startup Ctrl+M passed', focused);
      await page.getByText(/Recommended · BiRefNet/).waitFor();
      await page.getByText(/github.com\/danielgatis\/rembg/).waitFor();
      await page.getByText(/224,005,088 bytes/).waitFor();
      await page.getByText(/ZhengPeng.*MIT covers the weights/).waitFor();
      await page.getByRole('link', { name: 'MIT for weights' }).waitFor();
      if (offline && (general || portrait)) {
        await page.getByText('Not installed').waitFor();
        await page.getByLabel('Model', { exact: true }).selectOption(selected);
        await button('Use for new photos').click();
      }
      if (!offline) {
        await page.getByText('Not installed').waitFor();
        if (!online) {
          await page.getByLabel('Model', { exact: true }).selectOption(selected);
          await page.getByText(/972,666,916 bytes/).waitFor();
          if (portrait) {
            await page.getByText(/People and headshots/).waitFor();
            await page.getByText(/MIT covers the weights/).waitFor();
            await page.getByRole('link', { name: 'rembg release' }).waitFor();
            assert.equal(await page.getByText(/DIS5K/).count(), 0);
            await page.getByText(/BiRefNet-portrait-epoch_150.onnx/).waitFor();
            await page.getByText(/1ba1c8ff5a7bbfadc8d8d13fb11d7be793f91f23d9d466549e37a854f6668f99/).waitFor();
          } else {
            await page.getByText(/58f621f00f5d756097615970a88a791584600dcf7c45b18a0a6267535a1ebd3c/).waitFor();
          }
          await page.getByText('Not installed').waitFor();
          const damaged = resolve(root, 'birefnet-' + selected + '.onnx');
          await writeFile(damaged, 'bad');
          await button('Rescan').click();
          await page.getByText('Invalid size or SHA-256').waitFor();
          await button('Repair').click();
          await page.getByText('Download interrupted. Check your connection and retry.').waitFor();
          await button('Retry').waitFor();
          assert.equal(await readFile(damaged, 'utf8'), 'bad');
          await button('Remove BiRefNet ' + (portrait ? 'Portrait' : 'General')).click();
          await page.getByText(/Free up to 3 bytes/).waitFor();
          await button('Confirm removal').click();
          await page.getByText('Not installed').waitFor();
          await assert.rejects(readFile(damaged), { code: 'ENOENT' });
          await page.getByLabel('Model', { exact: true }).selectOption('matte');
          await page.getByText(/cannot remove a background/).waitFor();
          await page.getByRole('dialog').getByRole('button', { name: 'Close' }).click();
          await page.getByRole('dialog').waitFor({ state: 'hidden' });
          await page.keyboard.press('Control+m');
          await page.getByText(/cannot remove a background/).waitFor();
          return;
        }
        await button('Download').click();
        await button('Cancel').click();
        await page.getByText('Download cancelled.').waitFor();
        await button('Retry').click();
      }
      await page.getByText('Verified · SHA-256').waitFor({ timeout: 180000 });
      if (!offline) return;
      await page.keyboard.press('Escape');
    }
    const chooser = page.waitForEvent('filechooser');
    await button('Select image').click();
    const bytes = await page.evaluate(async () => {
      const canvas = document.createElement('canvas');
      const ctx = canvas.getContext('2d');
      ctx.fillStyle = 'orange';
      ctx.fillRect(0, 0, 300, 150);
      ctx.fillStyle = 'navy';
      ctx.fillRect(100, 25, 100, 100);
      const blob = await new Promise(done => canvas.toBlob(done));
      return [...new Uint8Array(await blob.arrayBuffer())];
    });
    await (await chooser).setFiles({ name: 'shape.png', mimeType: 'image/png', buffer: Buffer.from(bytes) });
    if (portrait) assert.equal(await page.getByLabel('Next model').locator('option:checked').innerText(), 'Portrait');
    await page.getByLabel('Processing device').selectOption('cpu');
    await button('Remove background').click();
    await page.getByText('Cutout ready').waitFor({ timeout: 180000 });
    if (portrait) {
      await page.getByText('Showing · BiRefNet Portrait · CPU only').waitFor();
      await writeFile(resolve(root, 'birefnet-portrait.onnx'), 'corrupt');
      await button('Run again').click();
      await page.getByRole('alert').filter({ hasText: /install or repair BiRefNet Portrait/ }).waitFor();
      await page.getByRole('banner').getByRole('button', { name: 'Manage models' }).click();
      await page.getByText('Invalid size or SHA-256').waitFor();
      await button('Repair').waitFor();
    }
    if (general) await page.getByText('Showing · BiRefNet General · CPU only').waitFor();
    if (switching) {
      const next = page.getByRole('combobox', { name: 'Next model' });
      const lite = page.getByText('Showing · BiRefNet General Lite · CPU only', { exact: true });
      await lite.waitFor();
      await next.selectOption('portrait');
      await page.getByRole('alert').filter({ hasText: 'install or repair BiRefNet Portrait' }).waitFor();
      await lite.waitFor();
      assert.ok(await button('Save PNG').isEnabled());
      await page.getByRole('banner').getByRole('button', { name: 'Manage models' }).click();
      await page.getByText(/People and headshots/).waitFor();
      assert.equal(await page.getByLabel('Model', { exact: true }).inputValue(), 'portrait');
      await page.keyboard.press('Escape');
      await next.selectOption('general');
      await page.getByRole('alert').filter({ hasText: 'Open Models to install BiRefNet General' }).waitFor();
      await lite.waitFor();
      assert.ok(await button('Save PNG').isEnabled());
      await page.getByText('Adjust mask', { exact: true }).click();
      const feather = page.getByLabel('Feather');
      await feather.press('ArrowRight');
      await button('Undo').click({ trial: true });
      await next.selectOption('lite');
      await button('Cancel').click();
      assert.equal(await next.inputValue(), 'general');
      assert.equal(await feather.inputValue(), '1');
      // Simulate a WebView decode error after Rust has produced the new PNG.
      await page.evaluate(() => {
        const decode = HTMLImageElement.prototype.decode;
        HTMLImageElement.prototype.decode = function () {
          HTMLImageElement.prototype.decode = decode;
          return Promise.reject(new DOMException('Preview rejected', 'EncodingError'));
        };
      });
      await next.selectOption('lite');
      await button('Reprocess').click();
      await button('Retry').waitFor({ timeout: 90000 });
      assert.equal(await feather.inputValue(), '1');
      await button('Save PNG').click({ trial: true });
      await button('Restore').click();
      await button('Restore').and(page.locator('[aria-pressed=true]')).waitFor();
      await button('Retry').click();
      await button('Reprocess').click();
      await page.waitForFunction(() => document.querySelector('[aria-label="Feather"]').value === '0', null, {timeout: 90000});
      await button('Undo').click();
      await page.waitForFunction(() => document.querySelector('[aria-label="Feather"]').value === '1');
      await lite.waitFor();
      await checkEdges(page, root);
    }
  } catch (error) {
    console.error(await browser?.contexts()[0]?.pages()[0]?.locator('body').innerText());
    throw error;
  } finally {
    await browser?.close();
    if (app.exitCode === null && app.kill()) await new Promise(done => app.once('exit', done));
  }
}
try {
  if (switching) {
    await copyFile(process.env.WEEDOUT_WEIGHTS, resolve(root, 'birefnet-general-lite.onnx'));
    await launch(true);
    assert.deepEqual(await readdir(resolve(root, 'library')), [], 'Private switching and refinement wrote to Library');
  } else await launch(false);
  if (general) await copyFile(process.env.WEEDOUT_GENERAL, resolve(root, 'birefnet-general.onnx'));
  if (portrait) await copyFile(process.env.WEEDOUT_PORTRAIT, resolve(root, 'birefnet-portrait.onnx'));
  if (online || general || portrait) await launch(true);
} finally {
  await rm(root, { recursive: true, force: true, maxRetries: 10 });
}
