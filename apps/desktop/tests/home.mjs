import assert from 'node:assert/strict';
import { spawn, execFileSync } from 'node:child_process';
import { once } from 'node:events';
import { copyFile, readFile, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { temporaryProfile } from './fixtures/profile.mjs';
import { chromium } from 'playwright-core';

const target = resolve(process.env.CARGO_TARGET_DIR || '../../target');
await using scratch = await temporaryProfile('home');
const profile = scratch.path;
const weights = resolve(profile, 'missing.onnx');
const app = spawn(resolve(target, 'debug/weedout.exe'), [], {
  env: {
    ...process.env, WEEDOUT_WINDOW_DIR: resolve(profile, 'settings'), WEEDOUT_MODEL_DIR: profile, WEEDOUT_LIBRARY_DIR: resolve(profile, 'library'), WEEDOUT_CUDA_DIR: resolve(profile, 'cuda'), WEEDOUT_WEIGHTS: weights, WEBVIEW2_USER_DATA_FOLDER: profile,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: '--remote-debugging-port=0 --disable-background-networking --host-resolver-rules="MAP * ~NOTFOUND"',
  },
});
let browser;
try {
  await once(app, 'spawn');
  const deadline = Date.now() + 15000;
  let port;
  while (!port && Date.now() < deadline && app.exitCode === null) {
    await delay(100);
    port = (await readFile(resolve(profile, 'EBWebView/DevToolsActivePort'), 'utf8').catch(() => '')).split('\n')[0].trim();
  }
  assert.ok(port, 'WebView2 did not start');
  browser = await chromium.connectOverCDP('http://127.0.0.1:' + port);
  const [context] = browser.contexts();
  const page = context.pages()[0] ?? await context.waitForEvent('page');
  page.setDefaultTimeout(5000);
  await page.getByText('Remove a background').waitFor();
  await page.getByText(/only in memory/i).waitFor();

  await page.getByRole('button', { name: 'Settings' }).click();
  await page.getByText(/Optional NVIDIA and ONNX|Optional CUDA setup requires/).waitFor();
  await page.keyboard.press('Escape');
  await page.getByRole('dialog').waitFor({ state: 'hidden' });
  const open = page.getByRole('button', { name: 'Select image' });

  const choose = async () => {
    const dialog = page.waitForEvent('filechooser');
    await open.press('Enter');
    return dialog;
  };
  const fixture = await page.evaluate(async () => {
    const canvas = document.createElement('canvas');
    canvas.width = 32;
    canvas.height = 16;
    const ctx = canvas.getContext('2d');
    ctx.fillStyle = 'orange';
    ctx.fillRect(0, 0, 32, 16);
    ctx.fillStyle = 'navy';
    ctx.beginPath();
    ctx.arc(16, 8, 6, 0, 2 * Math.PI);
    ctx.fill();
    const blob = await new Promise(done => canvas.toBlob(done));
    return Array.from(new Uint8Array(await blob.arrayBuffer()));
  });
  await (await choose()).setFiles({ name: 'sun.png', mimeType: 'image/png', buffer: Buffer.from(fixture) });
  const photo = page.getByRole('img', { name: 'sun.png', exact: true });
  await photo.waitFor();
  await page.getByRole('banner').getByRole('button', { name: 'Close', exact: true }).press('Enter');
  await page.getByRole('button', { name: 'Keep editing' }).click();
  await page.getByRole('button', { name: /Home/ }).focus();
  const source = await photo.evaluate(async el => { await el.decode(); return el.src; });
  assert.match(source, /^blob:/);
  await page.keyboard.press('Enter');
  const resume = page.getByRole('button', { name: /Resume/ });
  await resume.waitFor();
  await (await choose()).setFiles([]);
  await resume.press('Enter');
  assert.equal(await photo.getAttribute('src'), source);
  await page.keyboard.press('Enter');
  await resume.waitFor();
  const cdp = await context.newCDPSession(page);
  async function drop(name, bytes) {
    const file = resolve(profile, name);
    await writeFile(file, bytes);
    for (const type of ['dragEnter', 'dragOver', 'drop']) {
      await cdp.send('Input.dispatchDragEvent', {
        type, x: 180, y: 310, data: { items: [], files: [file], dragOperationsMask: 1 },
      });
    }
  }
  const discard = page.getByRole('button', { name: 'Discard', exact: true });
  function requestClose() {
    execFileSync('powershell.exe', ['-NoProfile', '-Command',
      '(Get-Process -Id ' + app.pid + ').CloseMainWindow()'], { windowsHide: true });
  }
  requestClose();
  await page.getByRole('button', {name: 'Keep editing'}).click();
  await resume.click({trial:true});
  await drop('cancel.png', Buffer.from(fixture));
  await page.getByRole('button', { name: 'Keep editing' }).click();
  await resume.click();
  assert.equal(await photo.getAttribute('src'), source);
  await page.keyboard.press('Enter');
  await drop('broken.png', Buffer.from('invalid'));
  await discard.click();
  await page.getByRole('alert').waitFor();
  await resume.press('Enter');
  assert.equal(await photo.getAttribute('src'), source);
  await page.keyboard.press('Enter');
  for (const type of ['image/jpeg', 'image/png', 'image/webp']) {
    const bytes = await page.evaluate(async type => {
      const canvas = document.createElement('canvas');
      canvas.width = 2048;
      canvas.height = 512;
      const blob = await new Promise(done => canvas.toBlob(done, type));
      if (blob.type !== type) throw new Error('Unsupported encoder: ' + type);
      return Array.from(new Uint8Array(await blob.arrayBuffer()));
    }, type);
    for (const route of ['select', 'drop', 'paste']) {
      await resume.waitFor();
      assert.ok(await resume.evaluate(el => el === document.activeElement));
      const name = route + '.' + type.slice(6);
      if (route === 'select') {
        const chooser = page.waitForEvent('filechooser');
        await page.keyboard.press('Control+o');
        await (await chooser).setFiles({ name, mimeType: type, buffer: Buffer.from(bytes) });
      } else if (route === 'drop') {
        await drop(name, Buffer.from(bytes));
      } else {
        await open.focus();
        await open.evaluate((target, { bytes, name, type }) => {
          const clipboardData = new DataTransfer();
          clipboardData.items.add(new File([new Uint8Array(bytes)], name, { type }));
          target.dispatchEvent(new ClipboardEvent('paste', { clipboardData, bubbles: true }));
        }, { bytes, name, type });
      }
      await discard.press('Enter');
      const preview = page.getByRole('img', { name, exact: true });
      const dimensions = await preview.evaluate(async el => {
        await el.decode();
        return [el.naturalWidth, el.naturalHeight];
      });
      assert.deepEqual(dimensions, [1536, 384], name);
      assert.ok(await page.getByRole('button', { name: /Home/ }).evaluate(el => el === document.activeElement));
      await page.keyboard.press('Escape');
    }
  }
  await resume.press('Enter');
  const remove = page.getByRole('button', { name: 'Remove background' });
  await remove.click();
  await page.getByText(/Preparing model.*CPU fallback.*NVIDIA acceleration is not installed/).waitFor();
  await page.getByRole('alert').filter({hasText: /BiRefNet General Lite.*WEEDOUT_WEIGHTS.*ORT_DYLIB_PATH/}).waitFor();
  await page.getByLabel('Processing device').selectOption('cpu');
  await page.getByRole('button', {name: 'Retry'}).click();
  await page.getByText(/Preparing model.*CPU only/).waitFor();
  await page.getByRole('alert').waitFor();
  if (process.argv.includes('--inference')) {
    assert.ok(process.env.WEEDOUT_WEIGHTS && process.env.ORT_DYLIB_PATH);
    await copyFile(process.env.WEEDOUT_WEIGHTS, weights);
    await page.getByRole('button', {name: 'Retry'}).click();
    await page.getByText(/Removing background.*CPU only/).waitFor({timeout: 60000});
    await page.getByRole('button', {name: /Home/}).click();
    await drop('next.png', Buffer.from(fixture));
    await discard.click();
    await remove.waitFor();
    const next = page.getByRole('img', { name: 'next.png' });
    const original = await next.getAttribute('src');
    assert.equal(await page.getByLabel('Processing device').inputValue(), 'cpu');
    await page.getByLabel('Processing device').selectOption('auto');
    await remove.click();
    await page.getByText(/Removing background.*CPU fallback.*NVIDIA acceleration is not installed/).waitFor({timeout: 120000});
    assert.equal(await next.getAttribute('src'), original);
    await page.getByText('Cutout ready').waitFor({timeout: 120000});
    const result = await next.evaluate(async el => {
      await el.decode();
      const canvas = document.createElement('canvas');
      const ctx = canvas.getContext('2d');
      ctx.drawImage(el, 0, 0);
      const rgba = ctx.getImageData(0, 0, 32, 16).data;
      return { url: el.src, width: el.naturalWidth, height: el.naturalHeight,
        transparent: rgba.some((v, i) => i % 4 === 3 && v < 64),
        opaque: rgba.some((v, i) => i % 4 === 3 && v > 192) };
    });
    assert.match(result.url, /^blob:/);
    assert.notEqual(result.url, original);
    assert.deepEqual([result.width, result.height, result.transparent, result.opaque], [32, 16, true, true]);
    const button = name => page.getByRole('button', { name, exact: true });
    await button('Erase').click();
    const canvas = page.locator('canvas');
    const center = el => el.getContext('2d').getImageData(el.width/2, el.height/2, 1, 1).data[3];
    const before = await canvas.evaluate(center);
    const expectAlpha = value => page.waitForFunction(value => {
      const el = document.querySelector('canvas');
      return el.getContext('2d').getImageData(el.width/2, el.height/2, 1, 1).data[3] === value;
    }, value);
    assert.ok(before > 192);
    await canvas.hover();
    await page.mouse.down();
    await expectAlpha(0);
    await page.mouse.up();
    await button('Undo').click();
    await expectAlpha(before);
    const edited = await next.getAttribute('src');
    await button('← Home').press('Enter');
    await resume.press('Enter');
    assert.equal(await next.getAttribute('src'), edited);
    await expectAlpha(before);
    await button('Redo').click();
    await expectAlpha(0);
    await button('Restore').click();
    await canvas.click();
    await button('Undo').click({ trial: true });
    await expectAlpha(255);
    await page.getByText('Adjust mask', { exact: true }).click();
    const feather = page.getByRole('slider', {name:'Feather'});
    await feather.press('ArrowRight');
    await button('Undo').click();
    await page.waitForFunction(() => document.querySelector('[aria-label="Feather"]').value === '0');
    await button('Redo').click();
    await page.waitForFunction(() => document.querySelector('[aria-label="Feather"]').value === '1');
    await button('Clean edges').click();
    await page.getByText('Cleanup · CPU').waitFor();
    const matte = button('Fine detail');
    for (let i=0; i<2; i++) {
      await matte.click();
      await page.getByText(/Check ViTMatte in Models/).waitFor();
      // Recovery can show the error before the restored preview finishes decoding.
      await button('Save PNG').click({ trial: true });
      assert.equal(await button('Clean edges').getAttribute('aria-pressed'), 'true');
    }
    if (process.env.WEEDOUT_MATTE) {
      await copyFile(process.env.WEEDOUT_MATTE, resolve(profile, 'vitmatte.onnx'));
      await page.getByRole('banner').getByRole('button', { name: 'Manage models' }).click();
      await page.getByRole('combobox', {name:'Model',exact:true}).selectOption('matte');
      await page.getByText(/114,423,212 bytes/).waitFor();
      await page.getByText('Verified · SHA-256').waitFor({timeout:30000});
      await page.keyboard.press('Escape');
      await matte.click();
      await page.getByText(/ViTMatte · CPU fallback.*NVIDIA acceleration is not installed.*Cleanup · CPU/).waitFor({timeout:120000});
      await button('Undo').click();
      await button('Redo').click();
      await page.locator('button[aria-pressed=true]').filter({hasText:'Fine detail'}).waitFor();
    }
  }
  await page.getByRole('button', {name: /Home/}).click();
  await page.getByRole('button', { name: 'Library', exact: true }).click();
  await page.getByText('No saved photos yet.').waitFor();
  await page.getByRole('button', { name: 'Back to Home' }).click();
  await page.getByRole('checkbox', {name:/Save new photos/}).check();
  await drop('café.png', Buffer.from(fixture));
  await discard.click();
  await page.getByText('Saved to Library', {exact:true}).waitFor();
  if (process.argv.includes('--inference')) {
    await remove.click();
    await page.getByText('Cutout ready').waitFor({timeout:120000});
    await page.getByText('Adjust mask', {exact:true}).click();
    await page.getByRole('button', {name:'Clean edges',exact:true}).click();
    await page.getByText('Cleanup · CPU', {exact:true}).waitFor();
    await page.locator('button[aria-pressed=true]').filter({hasText:'Clean edges'}).waitFor();
    const feather = page.getByRole('slider', {name:'Feather'});
    await feather.press('ArrowRight');
    assert.equal(await feather.inputValue(), '1');
    await page.getByRole('button', {name:'Save PNG'}).click({trial:true});
    await page.getByText('Saved to Library', {exact:true}).waitFor();
  }
  await page.getByRole('button', {name:/Home/}).click();
  await page.getByText('Library (1)').click();
  await page.getByRole('button', {name:'café.png',exact:true}).click();
  await page.getByRole('img', {name:'café.png'}).waitFor();
  if (process.argv.includes('--inference')) {
    await page.getByText('Adjust mask', {exact:true}).click();
    await page.locator('button[aria-pressed=true]').filter({hasText:'Clean edges'}).waitFor();
    assert.equal(await page.getByRole('slider', {name:'Feather'}).inputValue(), '1');
  }
  for (const [label, name] of [['Search filenames', 'search.png'], ['Comma-separated tags', 'tags.png']]) {
    await page.getByRole('button', {name:/Home/}).click();
    if (name === 'search.png') await page.getByText('Library (1)').click();
    else {
      await page.getByRole('button', {name:'View library'}).click();
      await page.getByRole('button', {name:'Tags for search.png'}).click();
    }
    const field = page.getByLabel(label);
    await field.focus();
    const accepted = await field.evaluate(el => {
      const clipboardData = new DataTransfer();
      clipboardData.setData('text/plain', 'synthetic');
      return el.dispatchEvent(new ClipboardEvent('paste', { clipboardData, bubbles: true, cancelable: true }));
    });
    assert.ok(accepted, 'Text paste should keep its default action');
    await page.keyboard.insertText('synthetic');
    assert.equal(await field.inputValue(), 'synthetic');
    await drop(name, Buffer.from(fixture));
    await page.getByRole('img', {name, exact:true}).waitFor();
    await page.getByText('Saved to Library', {exact:true}).waitFor();
  }
  requestClose();
  for (let i=0; i<50 && app.exitCode===null; i++) await delay(100);
  assert.equal(app.exitCode,0);
} finally {
  try { await browser?.close(); } finally { app.kill(); }
}
