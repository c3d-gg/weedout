import { checkFineBrush, checkReducedOverlap } from './fixtures/brush.mjs';
import { inspectMask } from './fixtures/mask.mjs';
import assert from 'node:assert/strict';
import { chromium } from 'playwright-core';
import { createServer } from 'vite';

const server = await createServer({ server: { port: 0, strictPort: false } });
await server.listen();
let browser;
try {
  browser = await chromium.launch({ channel: process.env.UI_BROWSER || 'msedge' });
  for (const scale of [1, 1.25, 1.5, 2]) {
    const page = await browser.newPage({ viewport: { width: 320, height: 240 }, deviceScaleFactor: scale });
    page.setDefaultTimeout(4000);
    page.on('pageerror', console.error);
    await page.goto(server.resolvedUrls.local[0] + 'tests/fixtures/viewport.html');
    const canvas = page.locator('canvas');
    await canvas.waitFor();
    const sample = (x, y = .5) => canvas.evaluate((el, [x,y]) =>
      Array.from(el.getContext('2d').getImageData(el.width * x, el.height * y, 1, 1).data), [x,y]);
    const red = [255, 0, 0, 255];
    const blue = [0, 0, 255, 255];
    const views = page.getByRole('group', { name: 'View', exact: true });
    await views.getByRole('button', { name: 'Cutout', pressed: true }).waitFor();
    const compare = views.getByRole('button', { name: 'Compare' });
    assert.ok((await compare.boundingBox()).y < (await canvas.boundingBox()).y);
    assert.deepEqual(await sample(.4), blue);
    await compare.press('Enter');
    await page.getByRole('slider').waitFor();
    assert.deepEqual(await sample(.4), red);
    assert.deepEqual(await sample(.6), blue);
    const slider = page.getByRole('slider');
    const hex = page.getByLabel('Preview HEX');
    await slider.press('Home');
    assert.deepEqual(await sample(.4), blue);
    if (scale === 1) {
      // Place the divider in the empty margin, over a backdrop matching the focus accent.
      await hex.fill('#d5fb82');
      await slider.press('PageUp');
      await slider.press('Shift+Tab');
      assert.ok(await canvas.evaluate(el => el.matches(':focus-visible')));
      const png = await page.getByRole('group', { name: 'Inspect photo' }).screenshot();
      const markers = await page.evaluate(async data => {
        const image = new Image();
        image.src = 'data:image/png;base64,' + data;
        await image.decode();
        const ctx = document.createElement('canvas').getContext('2d');
        ctx.drawImage(image, 0, 0);
        const hasDarkEdge = (x, y, width) => {
          const pixels = ctx.getImageData(x, y, width, 1).data;
          return pixels.some((channel, i) => i % 4 === 1 && channel < 80);
        };
        return {
          focus: hasDarkEdge(0, 40, 6),
          divider: hasDarkEdge(29, 40, 7),
          handle: hasDarkEdge(45, image.height / 2, 7),
        };
      }, png.toString('base64'));
      assert.deepEqual(markers, { focus: true, divider: true, handle: true });
    }
    await slider.press('End');
    assert.deepEqual(await sample(.6), red);
    const green = [0, 255, 0, 255];
    for (const [width, height] of [[320,240], [420,300]]) {
      await page.setViewportSize({ width, height });
      await page.waitForFunction(() => {
        const el = document.querySelector('canvas');
        return el.width === Math.round(el.clientWidth * devicePixelRatio) && el.clientWidth === innerWidth;
      });
      const box = await canvas.boundingBox();
      const x = box.width / 2 - box.height / 4;
      const y = box.height / 4;
      const marker = () => sample(x / box.width, .25);
      assert.deepEqual(await marker(), green);
      await page.mouse.move(box.x + x, box.y + y);
      await page.mouse.wheel(0, -400);
      await page.getByRole('group', { name: 'Canvas controls' }).getByText(/^(?!100%)\d+%$/).waitFor();
      assert.deepEqual(await marker(), green);
      await canvas.press('ArrowRight');
      assert.deepEqual(await marker(), red);
      await page.getByRole('button', { name: 'Black', exact: true }).press('Enter');
      await hex.fill('ab12ef');
      await hex.fill('bad');
      assert.equal((await canvas.boundingBox()).height, box.height);
      assert.equal(await slider.inputValue(), '1');
      assert.deepEqual(await marker(), red);
      await page.getByRole('button', { name: 'Checkerboard' }).press('Space');
      await canvas.press('0');
      assert.deepEqual(await marker(), green);
      await canvas.press('=');
      await page.getByText('125%').waitFor();
      await canvas.press('-');
      await page.getByText('100%').waitFor();
    }
    const box = await canvas.boundingBox();
    const y = box.y + box.height / 2;
    await page.mouse.move(box.width - 5, y);
    await page.mouse.down();
    await page.mouse.move(-20, y);
    assert.deepEqual(await sample(.4), blue);
    await page.mouse.move(box.width + 10, y);
    assert.deepEqual(await sample(.6), red);
    await page.mouse.move(box.width / 2, y);
    await page.mouse.up();
    assert.deepEqual(await sample(.6), blue);
    await page.mouse.move(100, y);
    await page.mouse.down();
    await page.mouse.move(160, y);
    assert.deepEqual(await sample(.25), [0,0,0,0]);
    await canvas.evaluate(el => el.releasePointerCapture(1));
    await page.mouse.move(40, y);
    await page.mouse.up();
    assert.deepEqual(await sample(.25), [0,0,0,0]);
    if (scale === 1) {
      const cdp = await page.context().newCDPSession(page);
      await cdp.send('Emulation.setDeviceMetricsOverride', {
        width: 420, height: 300, deviceScaleFactor: 2, mobile: false,
      });
      // CDP changes the ratio without dispatching a window resize on Edge.
      await page.evaluate(() => window.dispatchEvent(new Event('resize')));
      await page.waitForFunction(() => document.querySelector('canvas').width === 840);
      assert.deepEqual(await sample(.25), [0,0,0,0]);
      assert.deepEqual(await sample(.6), blue);
      await cdp.send('Emulation.clearDeviceMetricsOverride');
    }
    await page.setViewportSize({ width: 840, height: 600 });
    await page.getByRole('button', { name: 'Erase' }).click();
    await canvas.press('0');
    assert.equal(await page.getByLabel('Diameter').inputValue(), '64');
    assert.equal(await page.getByLabel('Hardness').inputValue(), '80');
    const boxBefore = await canvas.boundingBox();
    await canvas.press('=');
    await page.getByText('125%').waitFor();
    await canvas.press('ArrowRight');
    await page.setViewportSize({ width: 900, height: 640 });
    await page.waitForFunction(() => document.querySelector('canvas').clientWidth === 900);
    const bounds = await canvas.boundingBox();
    const radius = bounds.height * 1.25 * .032;
    const cx = 450 + 32 * bounds.height / (boxBefore.height);
    const cy = bounds.y + bounds.height / 2;
    await page.mouse.move(cx, cy);
    const ring = await page.getByLabel('Brush footprint').boundingBox();
    await page.getByRole('button', { name: 'White', exact: true }).press('Enter');
    await hex.fill('#ffffff');
    await hex.fill('#ff');
    assert.deepEqual(await page.getByLabel('Brush footprint').boundingBox(), ring);
    assert.ok(Math.abs(ring.width - radius * 2) < .1 && Math.abs(ring.x + radius - cx) < 1);
    await page.mouse.down();
    assert.equal((await sample(cx / 900))[3], 0);
    await page.mouse.move(cx + 60, cy, { steps: 5 });
    assert.equal((await sample(cx / 900))[3], 0);
    assert.equal((await sample(cx / 900, .56))[3], 255);
    assert.deepEqual(await page.evaluate(() => window.edits), []);
    await page.mouse.up();
    await page.waitForFunction(() => !document.querySelector('button[aria-pressed="true"]').disabled);
    const [edit] = await page.evaluate(() => window.edits);
    assert.deepEqual(edit.brush, [64, 80]);
    assert.equal(edit.action, 'erase');
    assert.ok(edit.points.length >= 6);
    assert.ok(edit.points[0].every(n => Math.abs(n - 500) < 1));
    assert.deepEqual(await sample(cx / 900), blue);
    await page.getByRole('button', { name: 'Restore' }).click();
    for (const interrupt of ['lost', 'blur', 'cancel', 'missed']) {
      await page.mouse.move(cx, cy);
      await page.mouse.down();
      await page.mouse.move(cx + 10, cy);
      assert.deepEqual(await sample(cx / 900), red);
      await canvas.evaluate((el, interrupt) => {
        if (interrupt === 'lost') el.releasePointerCapture(1);
        else if (interrupt === 'blur') window.dispatchEvent(new Event('blur'));
        else el.dispatchEvent(new PointerEvent(interrupt === 'cancel' ? 'pointercancel' : 'pointermove',
          { bubbles: true, pointerId: 1, buttons: 0 }));
      }, interrupt);
      await page.mouse.move(cx + 20, cy);
      await page.mouse.up();
      assert.deepEqual(await sample(cx / 900), blue);
      assert.equal(await page.evaluate(() => window.edits.length), 1);
    }
    await checkFineBrush(page, canvas, server.resolvedUrls.local[0], scale);
    if (scale === 1) {
      await checkReducedOverlap(page, canvas, server.resolvedUrls.local[0]);
      await page.goto(server.resolvedUrls.local[0] + 'tests/fixtures/viewport.html?fringe');
      await page.getByRole('button', { name: 'Restore' }).click();
      await page.getByLabel('Diameter').fill('300');
      await page.getByLabel('Hardness').press('End');
      const fringe = await canvas.boundingBox();
      await page.mouse.move(fringe.width / 2, fringe.y + fringe.height / 2);
      await page.mouse.down();
      // Both the translucent fringe and erased region restore cleaned blue, capped by source alpha.
      for (const x of [.48, .52]) assert.deepEqual(await sample(x), [0, 0, 255, 128]);
      await page.mouse.up();
      await page.goto(server.resolvedUrls.local[0] + 'tests/fixtures/viewport.html?alpha');
      await page.getByRole('button', { name: 'Restore' }).click();
      const bounds = await canvas.boundingBox();
      await page.mouse.move(bounds.width / 2, bounds.y + bounds.height / 2);
      await page.mouse.down();
      assert.equal((await sample(.5))[3], 128);
      await page.mouse.up();

      await page.goto(server.resolvedUrls.local[0] + 'tests/fixtures/viewport.html?overlap');
      await page.getByRole('button', { name: 'Restore' }).click();
      await page.getByLabel('Diameter').fill('80');
      await page.getByLabel('Hardness').press('Home');
      // One canvas pixel per preview pixel. Left half already matches the source.
      await page.addStyleTag({ content: 'canvas { width: 100px !important; height: 100px !important }' });
      await page.waitForFunction(() => document.querySelector('canvas').width === 100);
      const row = () => canvas.evaluate(el =>
        Array.from(el.getContext('2d').getImageData(35, 52, 30, 1).data).filter((_, i) => i % 4 === 3));
      const midline = (await canvas.boundingBox()).y + 50.5;
      await page.mouse.move(40, midline);
      await page.mouse.down();
      await page.mouse.move(60, midline);
      const edge = await row();
      assert.deepEqual(edge.slice(0, 15), Array(15).fill(128));
      assert.ok(Math.abs(edge[20] - 64) <= 1, 'half coverage restores half the source alpha');
      await page.mouse.move(40, midline);
      await page.mouse.move(60, midline);
      assert.deepEqual(await row(), edge);
      await page.mouse.up();
    }
    await inspectMask(page, server.resolvedUrls.local[0] + 'tests/fixtures/viewport.html');
    await page.close();
  }
  {
    const page = await browser.newPage();
    page.setDefaultTimeout(5000);
    await page.goto(server.resolvedUrls.local[0] + 'tests/fixtures/viewport.html');
    const erase = page.getByRole('button', { name: 'Erase' });
    await erase.click();
    await page.evaluate(async () => {
      const png = await (await fetch(document.images[1].src)).arrayBuffer();
      const invoke = window.__TAURI_INTERNALS__.invoke;
      window.__TAURI_INTERNALS__.invoke = (command, args) => {
        if (command === 'edit_photo') return new ArrayBuffer(3);
        if (command === 'result_preview') return png;
        return invoke(command, args);
      };
    });
    await page.locator('canvas').click();
    await page.getByRole('alert').waitFor();
    assert.ok(await erase.isDisabled());
    await page.getByRole('button', { name: 'Retry preview' }).click();
    await erase.click({ trial: true });
    assert.equal(await page.getByRole('alert').count(), 0);
    await page.close();
  }
  for (const failure of ['commit', 'cancel', 'preview']) {
    const page = await browser.newPage();
    page.setDefaultTimeout(5000);
    await page.goto(server.resolvedUrls.local[0] + 'tests/fixtures/viewport.html');
    await page.getByText('Adjust mask', { exact: true }).click();
    const feather = page.getByLabel('Feather');
    const waitForColor = channel => page.waitForFunction(channel => {
      const canvas = document.querySelector('canvas');
      return canvas.getContext('2d').getImageData(canvas.width / 2, canvas.height / 2, 1, 1).data[channel] === 255;
    }, channel);
    await feather.evaluate(async (el, failure) => {
      const [draft, committed] = await Promise.all(Array.from(document.images, async img =>
        (await fetch(img.src)).arrayBuffer()));
      const original = window.__TAURI_INTERNALS__.invoke;
      window.__TAURI_INTERNALS__.invoke = async (command, args) => {
        if (command === 'adjust_photo') {
          const phase = args.commit ? 'commit' : args.cancel ? 'cancel' : 'preview';
          if (phase === failure) throw 'Adjustment rejected';
          return draft;
        }
        if (command === 'result_preview') return committed;
        if (command === 'edit_state')
          return { ...await original(command, args), undo: true, reset: true, settings: [0, 0, 3] };
        return original(command, args);
      };
      el.value = '9';
      el.dispatchEvent(new Event('input', { bubbles: true }));
    }, failure);
    if (failure !== 'preview') {
      await waitForColor(0);
      await feather.dispatchEvent(failure === 'commit' ? 'change' : 'pointercancel');
    }
    await page.getByText('Adjustment rejected').waitFor();
    await waitForColor(2);
    await page.waitForFunction(() => !document.querySelector('[aria-keyshortcuts="Control+Z"]').disabled);
    assert.equal(await feather.inputValue(), '3');
    await page.getByRole('button', { name: 'Undo' }).click();
    assert.equal(await page.evaluate(() => window.edits.at(-1).action), 'undo');
    await page.close();
  }
} finally {
  await browser?.close();
  await server.close();
}
