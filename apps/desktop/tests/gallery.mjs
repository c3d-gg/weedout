import assert from 'node:assert/strict';
import { chromium } from 'playwright-core';
import { preview } from 'vite';

const server = await preview({ preview: { host: '127.0.0.1', port: 0 } });
const browser = await chromium.launch({ channel: process.env.UI_BROWSER || 'msedge' });
try {
  const page = await browser.newPage({ viewport: { width: 960, height: 640 } });
  page.setDefaultTimeout(3000);
  await page.addInitScript(() => {
    window.isTauri = true;
    const entries = [
      ['sun.png', true, 'Sky'], ['sunset.jpg', false, 'Sky'],
      ['sunrise.png', true, 'Coast'], ['moon.png', true, 'Sky'],
    ].map(([name, favorite, tag], i) => ({ id: String(i), name, favorite, tags: [tag], imported_us: 0 }));
    window.__TAURI_INTERNALS__ = {
      transformCallback: () => 1,
      invoke: async (command, args) => {
        switch (command) {
          case 'plugin:event|listen': return 1;
          case 'library_entries': return structuredClone(entries);
          case 'remove_project': {
            if (!window.allowRemoval) throw 'Storage unavailable.';
            const index = entries.findIndex(entry => entry.id === args.id);
            if (index < 0) throw Error('Unknown project');
            entries.splice(index, 1);
            return false;
          }
          case 'library_thumbnail': {
            const canvas = document.createElement('canvas');
            const blob = await new Promise(resolve => canvas.toBlob(resolve));
            return blob.arrayBuffer();
          }
          default: throw Error(command);
        }
      },
    };
  });
  await page.goto(server.resolvedUrls.local[0]);
  const button = name => page.getByRole('button', { name, exact: true });
  const press = name => button(name).press('Enter');
  const focused = async locator => assert.ok(await locator.evaluate(el => el.matches(':focus-visible')));
  await press('View library →');
  const search = page.getByLabel('Search filenames');
  await focused(search);
  await search.fill(' SuN ');
  await page.getByLabel('Favorites only').check();
  await page.getByLabel('Filter by tag').selectOption({ label: 'Sky' });
  await button('sun.png').waitFor();
  for (const name of ['sunset.jpg', 'moon.png', 'sunrise.png']) assert.equal(await button(name).count(), 0);
  await button('sun.png').locator('img').evaluate(img => img.decode());
  await press('Clear filters');
  await focused(search);
  await button('moon.png').waitFor();
  await search.fill('missing');
  await page.getByText('No matching photos.').waitFor();
  await press('Clear filters');
  await press('Remove sun.png');
  const dialog = page.getByRole('dialog', { name: 'Remove from Library?' });
  await dialog.getByText(/original file/).waitFor();
  await focused(button('Cancel'));
  await page.keyboard.press('Escape');
  await focused(button('Remove sun.png'));
  await press('Remove sun.png');
  await press('Remove');
  await dialog.getByRole('alert').waitFor();
  await press('Cancel');
  await button('sun.png').waitFor();
  await press('Remove sun.png');
  await press('Remove');
  await dialog.getByRole('alert').waitFor();
  await page.evaluate(() => window.allowRemoval = true);
  await press('Retry');
  await button('sun.png').waitFor({ state: 'hidden' });
  await focused(search);
  await press('Back to Home');
  await focused(button('View library →'));
  assert.equal(await button('sun.png').count(), 0);
  await press('View library →');
  for (const name of ['sunset.jpg', 'sunrise.png', 'moon.png']) {
    await press('Remove ' + name);
    await press('Remove');
    await dialog.waitFor({ state: 'hidden' });
  }
  await page.getByText('No saved photos yet.').waitFor();
  await press('Back to Home');
  await focused(button('Library'));
} finally {
  await browser.close();
  server.httpServer.close();
}
