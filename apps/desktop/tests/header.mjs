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
            return args.handler;
          case 'library_entries': return [];
          case 'open_photo': return args;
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
  async function checkLayout(width) {
    await page.setViewportSize({ width, height: 360 });
    const bounds = await button('Close').boundingBox();
    assert.equal(bounds.width, width > 760 ? 46 : 36);
    assert.equal(bounds.x + bounds.width, width);
    assert.equal((await header.boundingBox()).height, 40);
    assert.ok(await header.evaluate(el => {
      let run = 0;
      for (let x = 0; x < innerWidth; x++) {
        run = document.elementFromPoint(x, 20)?.hasAttribute('data-tauri-drag-region') ? run + 1 : 0;
        if (run >= 48) return true;
      }
      return false;
    }));
  }
  for (const width of [960, 760, 480, 320]) await checkLayout(width);
  for (const name of ['Minimize', 'Maximize', 'Close'])
    assert.equal(await button(name).evaluate(el => el.type), 'button');
  await button('Maximize').hover();
  assert.equal(await button('Maximize').evaluate(el => getComputedStyle(el).backgroundColor), 'rgb(56, 67, 65)');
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
  await page.getByText('Local background removal').waitFor();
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
