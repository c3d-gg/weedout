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
    let maximized = false;
    window.__TAURI_INTERNALS__ = {
      metadata: { currentWindow: { label: 'main' } },
      transformCallback: () => 1,
      invoke: async command => {
        switch (command) {
          case 'plugin:event|listen': return 1;
          case 'library_entries': return [];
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
  for (const width of [960, 760, 480, 320]) {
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
  await page.goto(server.resolvedUrls.local[0] + '?native');
  await button('Models').waitFor();
  assert.equal(await button('Close').count(), 0);
} finally {
  await browser.close();
  await server.httpServer.close();
}
