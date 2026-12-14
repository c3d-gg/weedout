import assert from 'node:assert/strict';
import { chromium } from 'playwright-core';
import { preview } from 'vite';

const server = await preview({ preview: { host: '127.0.0.1', port: 0 } });
const browser = await chromium.launch({ channel: process.env.UI_BROWSER || 'msedge' });
try {
  const page = await browser.newPage({ viewport: { width: 1024, height: 640 } });
  page.setDefaultTimeout(3000);
  await page.addInitScript(() => {
    window.isTauri = true;
    window.requests = [];
    window.__TAURI_INTERNALS__ = {
      transformCallback: () => 1,
      invoke: async (command, args) => {
        switch (command) {
          case 'plugin:event|listen': return 1;
          case 'library_entries': return [];
          case 'model_catalog': return ['general', 'portrait', 'lite', 'matte'].map(id =>
            ({ id, label: id, refinement: id === 'matte', references: [] }));
          case 'model_status': return ['https://example.invalid', 10, args.model === 'portrait' && !window.downloaded ? 'missing' : 'verified', false, '0'.repeat(64)];
          case 'download_model': window.downloaded = true; return;
          case 'nvidia_status': return ['Unavailable', 0];
          case 'open_photo': return window.png = args;
          case 'process_photo':
            window.requests.push([args.model, args.edge, args.cpu]);
            window.candidate = args;
            return true;
          case 'processing_preview': return window.png;
          case 'accept_processing':
            if (args.commit) window.active = window.candidate;
            return args.commit;
          case 'refine_photo':
            window.requests.push(['cached', args.edge, args.cpu]);
            window.active.edge = args.edge;
            return window.png;
          case 'edit_state': return {
            width: 300, height: 150, segmenter: window.active.model, model: window.active.model,
            edge: window.active.edge, device: 'CPU fallback · CUDA unavailable',
            settings: [0, 0, 0], corrected: false, run: null, undo: false, redo: false, reset: false,
          };
          default: throw Error(command);
        }
      },
    };
  });
  await page.goto(server.resolvedUrls.local[0]);
  const panel = page.getByRole('region', { name: 'Processing' });
  const model = panel.getByRole('combobox', { name: 'Next model' });
  await panel.getByText(/GPU unavailable/).waitFor();
  await panel.getByText(/lower memory/i).waitFor();
  await model.press('p');
  await panel.getByText(/people and hair/i).waitFor();
  await panel.getByText(/Download Portrait/).waitFor();
  await panel.getByRole('button', { name: 'Manage models' }).press('Enter');
  await page.getByRole('tab', { name: 'Models', selected: true }).waitFor();
  await page.getByRole('button', { name: 'Download', exact: true }).press('Enter');
  await page.getByText('Verified · SHA-256').waitFor();
  await page.getByRole('dialog').getByRole('button', { name: 'Close' }).press('Enter');
  await page.getByRole('dialog').waitFor({state:'hidden'});
  assert.ok(await panel.getByRole('button', { name: 'Manage models' }).evaluate(el => el === document.activeElement));
  await panel.getByText(/Download Portrait/).waitFor({ state: 'hidden' });
  const edge = name => panel.getByRole('button', { name, exact: true });
  await edge('Soft edges').press('Enter');
  const png = await page.evaluate(() => document.createElement('canvas').toDataURL().split(',')[1]);
  await page.locator('input[type=file]').setInputFiles({
    name: 'synthetic.png', mimeType: 'image/png', buffer: Buffer.from(png, 'base64'),
  });
  await edge('Remove background').press('Enter');
  const expected = [];
  for (const id of ['portrait', 'general', 'lite']) {
    if (id !== 'portrait') await model.selectOption(id);
    expected.push([id, 'alpha', false]);
    await panel.getByText('Showing · ' + id + ' · CPU fallback · CUDA unavailable').waitFor();
    for (const [name, value] of [['Standard', 'standard'], ['Clean edges', 'clean'], ['Fine detail', 'matte'], ['Soft edges', 'alpha']]) {
      await edge(name).press('Enter');
      await edge(name).and(page.locator('[aria-pressed=true]')).waitFor();
      expected.push(['cached', value, false]);
    }
  }
  assert.deepEqual(await page.evaluate(() => window.requests), expected);
} finally {
  await browser.close();
  server.httpServer.close();
}
