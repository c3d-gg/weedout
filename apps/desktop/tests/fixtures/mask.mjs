import assert from 'node:assert/strict';

export async function inspectMask(page, url) {
  await page.goto(url + '?overlap');
  const button = name => page.getByRole('button', { name, exact: true });
  const canvas = page.locator('canvas');
  const pixel = (x, y) => canvas.evaluate((el, [x, y]) => {
    const px = el.width / 2 + (x - .5) * el.height;
    return [...el.getContext('2d').getImageData(px, y * el.height, 1, 1).data];
  }, [x, y]);
  const split = page.getByLabel('Original background');
  await button('Erase').waitFor();
  await button('Compare').click();
  await split.press('End');
  await canvas.press('=');
  await canvas.press('ArrowRight');
  const { height } = await canvas.boundingBox();
  const offset = 32 / height;
  const marker = () => pixel(.1875 + offset, .1875);
  assert.deepEqual(await marker(), [0, 255, 0, 255]);
  await button('Mask').click();
  await page.getByText('125%').waitFor();
  await page.getByLabel('Preview HEX').fill('#00ffff');
  assert.ok(await split.isHidden());
  assert.deepEqual(await marker(), [255, 255, 255, 255]);
  assert.deepEqual(await pixel(.4, .5), [128, 128, 128, 255]);
  assert.deepEqual(await pixel(.7, .5), [0, 0, 0, 255]);
  await button('Compare').click();
  assert.equal(await page.getByLabel('Preview HEX').inputValue(), '#00ffff');
  assert.equal(await split.inputValue(), '1');
  assert.deepEqual(await marker(), [0, 255, 0, 255]);
  assert.ok(await button('Undo').isDisabled());
  assert.deepEqual(await page.evaluate(() => window.edits), []);

  await button('Mask').click();
  await page.getByLabel(/^Mask viewport/).waitFor();
  for (const [tool, x, live, original] of [['Erase', .4, 0, 128], ['Restore', .7, 128, 0]]) {
    await button(tool).click();
    const box = await canvas.boundingBox();
    const cx = box.x + box.width / 2 + (x - .5) * box.height;
    const cy = box.y + box.height / 2;
    await page.mouse.move(cx, cy);
    await page.mouse.down();
    await page.mouse.move(cx + 20, cy, { steps: 4 });
    assert.ok(await button('Cutout').isDisabled());
    assert.deepEqual(await page.evaluate(() => window.edits), []);
    assert.deepEqual(await pixel(x, .5), [live, live, live, 255]);
    await page.evaluate(() => window.dispatchEvent(new Event('blur')));
    await page.mouse.up();
    assert.deepEqual(await pixel(x, .5), [original, original, original, 255]);
    assert.deepEqual(await page.evaluate(() => window.edits), []);
  }

  // Wrapped brush controls resize the canvas, scaling the original 32px pan with it.
  const box = await canvas.boundingBox();
  for (const [action, x, live] of [['Erase', 375, 0], ['Restore', 625, 128]]) {
    await button(action).click();
    const dx = ((x - 500) * 1.25 / 1000 + offset) * box.height;
    const cx = box.x + box.width / 2 + dx;
    const cy = box.y + box.height * .65625;
    await page.mouse.move(cx, cy);
    const ring = await page.getByLabel('Brush footprint').boundingBox();
    assert.ok(Math.abs(ring.x + ring.width / 2 - cx) < 1);
    assert.ok(Math.abs(ring.y + ring.height / 2 - cy) < 1);
    await page.mouse.down();
    await page.mouse.move(cx + box.height * .0625, cy, { steps: 4 });
    assert.deepEqual(await pixel(.5 + dx / box.height, .65625), [live, live, live, 255]);
    await page.mouse.up();
    await button('Cutout').click({ trial: true });
    const edit = await page.evaluate(() => window.edits.at(-1));
    assert.equal(edit.action, action.toLowerCase());
    assert.deepEqual(edit.brush, [64, 80]);
    const [sx, sy] = edit.points[0];
    assert.ok(Math.abs(sx - x) < 2 && Math.abs(sy - 625) < 2);
    const [ex, ey] = edit.points.at(-1);
    assert.ok(Math.abs(ex - (x + 50)) < 2 && Math.abs(ey - 625) < 2);
  }
  assert.equal(await page.evaluate(() => window.edits.length), 2);
}
