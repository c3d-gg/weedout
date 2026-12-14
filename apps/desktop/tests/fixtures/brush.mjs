import assert from 'node:assert/strict';

export async function checkFineBrush(page, canvas, root, scale) {
  await page.goto(root + 'tests/fixtures/viewport.html');
  await page.getByRole('button', { name: 'Erase' }).click();
  await page.addStyleTag({ content: 'canvas { width: 100px !important; height: 100px !important }' });
  await page.waitForFunction(scale => document.querySelector('canvas').width === 100 * scale, scale);
  const diameter = page.getByLabel('Diameter');
  await diameter.press('End');
  assert.equal(await diameter.inputValue(), '500');
  await diameter.press('Home');
  await page.getByLabel('Hardness').press('End');
  const { y: top } = await canvas.boundingBox();
  await page.mouse.move(10, top + 10);
  const ring = await page.getByLabel('Brush footprint').boundingBox();
  assert.ok(Math.abs(ring.width - .1) < .02 && Math.abs(ring.x - 10) < .02);
  await page.mouse.move(0, top + 0);
  await page.mouse.down();
  // Each preview pixel covers 10 × 10 source pixels. Erase only the corner.
  const alpha = await canvas.evaluate(el => el.getContext('2d').getImageData(0, 0, 4, 1).data);
  assert.equal(alpha[3], 252);
  // Sample beyond the interpolated edge on scaled displays.
  assert.equal(alpha[scale === 1 ? 7 : 15], 255);
  await page.mouse.up();
  await page.waitForFunction(() => window.edits.length === 1);
  const [edit] = await page.evaluate(() => window.edits);
  assert.deepEqual(edit.brush, [1, 100]);
  assert.deepEqual(edit.points, [[.5, .5]]);

  if (scale !== 1) return;
  await page.waitForFunction(() => !document.querySelector('button[aria-pressed=true]').disabled);
  await diameter.fill('310');
  await page.mouse.move(40, top + 40);
  await page.mouse.down();
  await page.mouse.move(60, top + 40);
  // The hard edge crosses the middle of the preview row at y = 55.
  const edge = await canvas.evaluate(el => el.getContext('2d').getImageData(55, 55, 1, 1).data[3]);
  assert.equal(edge, 128);
  await page.mouse.up();
}

export async function checkReducedOverlap(page, canvas, root) {
  await page.goto(root + 'tests/fixtures/viewport.html?patch');
  const button = name => page.getByRole('button', { name, exact: true });
  await button('Erase').click();
  await page.addStyleTag({ content: 'canvas { width: 100px !important; height: 100px !important }' });
  await page.waitForFunction(() => document.querySelector('canvas').width === 100);
  await page.getByLabel('Diameter').press('Home');
  await page.getByLabel('Hardness').press('End');
  const { y: top } = await canvas.boundingBox();
  const alpha = x => canvas.evaluate((el,x) => el.getContext('2d').getImageData(x,0,1,1).data[3], x);
  assert.equal(await alpha(0), 191);
  await page.mouse.move(0, top + 0);
  await page.mouse.down();
  assert.equal(await alpha(0), 191);
  await page.mouse.move(.5, top + 0);
  assert.equal(await alpha(0), 128);
  await page.mouse.move(0, top + 0);
  assert.equal(await alpha(0), 128);
  await page.evaluate(() => window.dispatchEvent(new Event('blur')));
  await page.mouse.up();
  await button('Restore').click();
  await page.mouse.move(1, top + 0);
  await page.mouse.down();
  assert.equal(await alpha(1), 0);
  await page.mouse.move(1.5, top + 0);
  assert.equal(await alpha(1), 32);
  await page.mouse.move(1, top + 0);
  assert.equal(await alpha(1), 32);
  assert.equal(await page.evaluate(() => window.patches), 2);
  await page.mouse.up();
}
