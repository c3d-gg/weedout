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
  await split.press('End');
  await canvas.press('=');
  await canvas.press('ArrowRight');
  const { height } = await canvas.boundingBox();
  const offset = 32 / height;
  const marker = () => pixel(.1875 + offset, .1875);
  assert.deepEqual(await marker(), [0, 255, 0, 255]);
  await button('Mask').click();
  await page.getByText('125%').waitFor();
  assert.deepEqual(await marker(), [255, 255, 255, 255]);
  assert.deepEqual(await pixel(.4, .5), [128, 128, 128, 255]);
  assert.deepEqual(await pixel(.7, .5), [0, 0, 0, 255]);
  await button('Photo').click();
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
    assert.ok(await button('Photo').isDisabled());
    assert.deepEqual(await pixel(x, .5), [live, live, live, 255]);
    await page.evaluate(() => window.dispatchEvent(new Event('blur')));
    await page.mouse.up();
    assert.deepEqual(await pixel(x, .5), [original, original, original, 255]);
    assert.deepEqual(await page.evaluate(() => window.edits), []);
  }
}
