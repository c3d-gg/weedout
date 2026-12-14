import assert from 'node:assert/strict';
import { spawn, execFileSync } from 'node:child_process';
import { readFile, rename, writeFile, mkdir } from 'node:fs/promises';
import { resolve } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { chromium } from 'playwright-core';

const [, , root, exe] = process.argv;
const library = resolve(root, 'library');
const drive = resolve(root, 'drive');
await mkdir(drive);
const other = resolve(drive, 'other.txt');
await writeFile(other, 'untouched');

async function launch(run, journey) {
  const profile = resolve(root, 'web-' + run);
  const app = spawn(exe, [], { env: {
    ...process.env, WEEDOUT_MODEL_DIR: resolve(root, 'models'), WEEDOUT_LIBRARY_DIR: library,
    WEEDOUT_WINDOW_DIR: resolve(root, 'window'),
    WEEDOUT_CUDA_DIR: resolve(root, 'cuda'), WEEDOUT_WEIGHTS: resolve(root, 'missing.onnx'),
    WEBVIEW2_USER_DATA_FOLDER: profile,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: '--remote-debugging-port=0 --disable-background-networking --host-resolver-rules="MAP * ~NOTFOUND"',
  }});
  let browser;
  try {
    let port;
    for (let i = 0; i < 150 && !port && app.exitCode === null; i++) {
      await delay(100);
      port = (await readFile(resolve(profile, 'EBWebView/DevToolsActivePort'), 'utf8').catch(() => '')).split('\n')[0].trim();
    }
    assert.ok(port);
    browser = await chromium.connectOverCDP('http://127.0.0.1:' + port);
    const context = browser.contexts()[0];
    const page = context.pages()[0] ?? await context.waitForEvent('page');
    page.setDefaultTimeout(6000);
    await page.getByText('Remove a background').waitFor();
    await journey(page, name => page.getByRole('button', { name, exact: true }));
    execFileSync('powershell.exe', ['-NoProfile', '-Command',
      '(Get-Process -Id ' + app.pid + ').CloseMainWindow()'], { windowsHide: true });
    for (let i = 0; i < 50 && app.exitCode === null; i++) await delay(100);
    assert.equal(app.exitCode, 0);
  } finally {
    await browser?.close();
    app.kill();
  }
}

await launch(1, async (page, button) => {
  await page.evaluate(() => {
    localStorage.setItem('processing.model', 'general');
    localStorage.setItem('processing.preload', 'true');
  });
  await page.reload();
  await page.getByText(/Preload failed.*Models/).waitFor();
  await button('moon.png').click();
  const showing = page.getByText('Showing · BiRefNet Portrait · CPU only', { exact: true });
  await showing.waitFor();
  assert.equal(await page.getByLabel('Next model').inputValue(), 'portrait');
  await page.getByText(/Saved cutout · Clean edges/).waitFor();
  await button('Run again').click();
  await page.getByRole('alert').filter({ hasText: /install or repair BiRefNet Portrait/ }).waitFor();
  await showing.waitFor();
  assert.ok(await button('Save PNG').isEnabled());
  assert.equal(await page.evaluate(() => localStorage.getItem('processing.model')), 'general');
  await button('← Home').click();
  await button('sun.png').waitFor();
  await button('Library (2)').click();
  await page.getByLabel('Search filenames').fill('SUN');
  assert.equal(await button('moon.png').count(), 0);
  await button('Favorite sun.png').click();
  await button('Unfavorite sun.png').waitFor();
  await button('Tags for sun.png').click();
  await page.getByLabel('Comma-separated tags').fill('Sky, Coast');
  await button('Save tags').click();
  await button('Coast').waitFor();
});

await launch(2, async (page, button) => {
  await button('Library (2)').click();
  await page.getByLabel('Favorites only').check();
  await button('sun.png').waitFor();
  assert.equal(await button('moon.png').count(), 0);
  await page.getByLabel('Favorites only').uncheck();
  await page.getByLabel('Filter by tag').selectOption({ label: 'Sky' });
  assert.equal(await button('moon.png').count(), 0);
  await button('sun.png').click();
  await button('Mask').click();
  await button('Erase').click();
  await rename(library, resolve(root, 'offline'));
  await page.locator('canvas').click();
  await button('Retry save').waitFor();
  await button('← Home').click();
  await button('View library').click();
  await button('moon.png').click();
  await button('Keep editing').click();
  await button('Back to Home').click();
  await page.getByRole('button', {name: /Resume edit/}).click();
  await button('Undo').click({trial: true});
  await rename(resolve(root, 'offline'), library);
  await button('Retry save').click();
  await page.getByText('Saved to Library', {exact:true}).waitFor();
  await maskCenter(page, 0);
  await button('Undo').click();
  await maskCenter(page, 255);
  await button('Cutout').click();
  await button('Mask').click();
  await button('Redo').click();
  await maskCenter(page, 0);
  await waitForSave(page);
});

async function waitForSave(page) {
  // The label may still describe the previous revision until save-changed arrives.
  await page.waitForFunction(async () => {
    const [state, message] = await window.__TAURI_INTERNALS__.invoke('save_status');
    if (state === 'failed') throw new Error(message);
    return state === 'safe';
  });
}

async function maskCenter(page, value) {
  await page.waitForFunction(value => {
    const el = document.querySelector('canvas');
    const [r, g, b, a] = el.getContext('2d').getImageData(el.width / 2, el.height / 2, 1, 1).data;
    return r === value && g === value && b === value && a === 255;
  }, value);
}

function centerAlpha(page, alpha) {
  return page.waitForFunction(expected => {
    const el = document.querySelector('canvas');
    return el.getContext('2d').getImageData(el.width/2, el.height/2, 1, 1).data[3] === expected;
  }, alpha);
}

await launch(3, async (page, button) => {
  await button('sun.png').click();
  await page.getByText('Showing · Model unknown', { exact: true }).waitFor();
  await button('Mask').click();
  await maskCenter(page, 0);
  await button('Cutout').click();
  await button('Erase').click();
  await centerAlpha(page, 0);
  await page.getByLabel('Export background').selectOption('solid');
  await page.locator('canvas').press('=');
  await button('Reset Mask').press('Enter');
  await centerAlpha(page, 255);
  await page.getByText('125%', { exact: true }).waitFor();
  assert.equal(await page.getByLabel('Export background').inputValue(), 'solid');
  await button('Undo').click();
  await centerAlpha(page, 0);
  await button('Redo').click();
  await centerAlpha(page, 255);
  await waitForSave(page);
  await page.getByText('Saved to Library', { exact: true }).waitFor();
});

await launch('reset', async (page, button) => {
  await button('sun.png').click();
  await button('Erase').click();
  assert.ok(await button('Reset Mask').isDisabled());
  assert.ok(await button('Undo').isDisabled());
  await centerAlpha(page, 255);
  await button('Mask').click();
  await page.locator('canvas').click();
  await maskCenter(page, 0);
  await waitForSave(page);
});

await launch('restore', async (page, button) => {
  await button('sun.png').click();
  await button('Erase').click();
  await centerAlpha(page, 0);
  await button('Mask').click();
  await button('Restore').click();
  await page.locator('canvas').click();
  await button('Undo').click({ trial: true });
  await maskCenter(page, 255);
  await button('Undo').click();
  await maskCenter(page, 0);
  await button('Redo').click();
  await maskCenter(page, 255);
  await waitForSave(page);
  await button('← Home').click();
  await button('Library storage').click();
  await page.getByText(library, { exact: true }).waitFor();
  await page.getByLabel('Parent folder').fill(drive);
  await button('Use folder').click();
  await page.getByText('Library changed.', { exact: true }).waitFor();
});

await launch(4, async (page, button) => {
  await button('Library storage').click();
  await page.getByText(resolve(drive, 'Weedout Library'), {exact: true}).waitFor();
  await page.getByLabel('Parent folder').fill(resolve(root, 'missing'));
  await button('Use folder').click();
  await page.getByText(/Library unchanged/).waitFor();
  await page.keyboard.press('Escape');
  await page.getByRole('checkbox', {name: /Save new photos/}).check();
  const buffer = await page.evaluate(async () => {
    const blob = await new Promise(done => document.createElement('canvas').toBlob(done));
    return [...new Uint8Array(await blob.arrayBuffer())];
  });
  await page.locator('input[type=file]').setInputFiles({name: 'wave.png', mimeType: 'image/png', buffer: Buffer.from(buffer)});
  await page.getByText('Saved to Library', { exact: true }).waitFor();
});

await launch(5, async (page, button) => {
  await button('wave.png').waitFor();
  assert.equal(await button('sun.png').count(), 0);
  await button('Library storage').click();
  await button('Use default').click();
  await page.getByText('Library changed.', {exact: true}).waitFor();
  await page.keyboard.press('Escape');
  await button('sun.png').waitFor();
  await button('moon.png').click();
  await button('Mask').click();
  // Source alpha 64 caps the mask's 128.
  await maskCenter(page, 64);
  const aspect = await page.locator('canvas').evaluate(el => {
    const ctx = el.getContext('2d');
    const span = data => data.filter((v, i) => i % 4 === 3 && v >= 128).length;
    const width = span(ctx.getImageData(0, el.height / 2, el.width, 1).data);
    const height = span(ctx.getImageData(el.width / 2, 0, 1, el.height).data);
    return width / height;
  });
  assert.ok(Math.abs(aspect - 2) < .02, 'Mask preserves the 192×96 photo bounds');
  await button('Cutout').click();
  assert.ok(await button('Undo').isDisabled());
});
await launch('remove', async (page, button) => {
  await button('View library').click();
  await button('sun.png').locator('img[src]').evaluate(img => img.decode());
  await button('sun.png').click();
  await button('← Home').click();
  await button('Library (2)').click();
  await button('Remove sun.png').click();
  await button('Cancel').click();
  await button('Remove sun.png').click();
  await button('Remove').click();
  await button('sun.png').waitFor({ state: 'hidden' });
  await button('Back to Home').click();
  await button('Resume edit Private photo').click();
  await button('Save PNG').click({ trial: true });
  await button('Compare').press('Enter');
  await page.getByLabel('Original background').press('End');
  await button('Mask').press('Enter');
  await button('Erase').press('Enter');
  await page.locator('canvas').click();
  await maskCenter(page, 0);
  await button('Undo').and(page.locator(':enabled')).press('Enter');
  await maskCenter(page, 255);
  await button('Redo').and(page.locator(':enabled')).press('Enter');
  await maskCenter(page, 0);
  await button('← Home').click();
  await button('Library (1)').waitFor();
  assert.equal(await button('sun.png').count(), 0);
  await button('Resume edit Private photo').press('Enter');
  await button('Save to Library').press('Enter');
  const confirmation = page.getByText('Saved to Library', { exact: true });
  await confirmation.waitFor();
  assert.ok(await confirmation.evaluate(el => el.matches(':focus-visible')));
  await page.keyboard.press('Escape');
  await button('Library (2)').waitFor();
  await button('sun.png').waitFor();
});

await launch('resaved', async (page, button) => {
  await button('sun.png').press('Enter');
  await button('Mask').press('Enter');
  await maskCenter(page, 0);
  await button('Save PNG').click({ trial: true });
  await button('← Home').click();
  await button('View library').click();
  await button('Remove sun.png').click();
  await button('Remove').click();
  await button('sun.png').waitFor({ state: 'hidden' });
  await button('Back to Home').click();
  await button('moon.png').click();
  await button('Discard').click();
  await button('← Home').waitFor();
});

await launch('removed', async (page, button) => {
  await button('Library (1)').click();
  await button('moon.png').waitFor();
  assert.equal(await button('sun.png').count(), 0);
});
assert.equal(await readFile(other, 'utf8'), 'untouched');
