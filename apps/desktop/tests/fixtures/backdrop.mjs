import assert from 'node:assert/strict';

export async function checkBackdrop(page) {
  const group = page.getByRole('group', { name: 'Preview background' });
  const swatch = name => group.getByRole('button', { name });
  // Sample the composited WebView output, including the CSS behind the half-red PNG.
  async function pixels() {
    const png = await page.locator('canvas').screenshot({ animations: 'disabled', scale: 'css' });
    return page.evaluate(async data => {
      const image = new Image();
      image.src = 'data:image/png;base64,' + data;
      await image.decode();
      const ctx = document.createElement('canvas').getContext('2d');
      ctx.drawImage(image, -Math.floor(image.width / 2), -Math.floor(image.height / 2));
      return [0, 12].map(x => [...ctx.getImageData(x, 0, 1, 1).data]);
    }, png.toString('base64'));
  }
  const checker = await pixels();
  // Compositors can round half-channel values in either direction.
  function close(pixel, expected) {
    assert.ok(expected.every((value, i) => Math.abs(pixel[i] - value) <= 1), String(pixel));
  }
  checker.sort();
  close(checker[0], [143, 18, 18, 255]);
  close(checker[1], [156, 33, 32, 255]);
  async function pressed(name) {
    assert.equal(await group.getByRole('button', { pressed: true }).getAttribute('aria-label'), name);
  }
  await pressed('Checkerboard');
  await swatch('Checkerboard').press('Tab');
  for (const name of ['White', 'Black', 'Custom']) {
    assert.ok(await swatch(name).evaluate(el => el.matches(':focus-visible')));
    await page.keyboard.press(name === 'White' ? 'Enter' : 'Space');
    await pressed(name);
    if (name === 'White') close((await pixels())[0], [255, 127, 127, 255]);
    if (name === 'Black') close((await pixels())[0], [128, 0, 0, 255]);
    await page.keyboard.press('Tab');
  }
  const hex = group.getByRole('textbox', { name: 'Preview HEX' });
  assert.ok(await hex.evaluate(el => el.matches(':focus-visible')));
  await swatch('Checkerboard').press('Enter');
  assert.deepEqual((await pixels()).sort(), checker);
  for (const value of ['#ffffff', '#000000', ' #00fF80 ']) {
    await hex.fill(value);
    await pressed('Custom');
    assert.equal(await hex.getAttribute('aria-invalid'), 'false');
  }
  close((await pixels())[0], [128, 127, 64, 255]);
  for (const invalid of ['#fff', '1234567', 'ff00gg', '']) {
    await hex.fill(invalid);
    assert.equal(await hex.getAttribute('aria-invalid'), 'true');
    assert.match(await group.getByRole('alert').innerText(), /#RRGGBB/);
    close((await pixels())[0], [128, 127, 64, 255]);
  }
  await swatch('White').press('Enter');
  assert.equal(await hex.inputValue(), '#00fF80');
  await hex.fill('xyz');
  await pressed('White');
  await hex.press('Escape');
  assert.equal(await hex.inputValue(), '#00fF80');
  await pressed('White');
  assert.ok(await hex.isVisible());
  await swatch('Custom').press('Space');
  assert.equal(await group.getByRole('alert').count(), 0);
  close((await pixels())[0], [128, 127, 64, 255]);
  await hex.fill('0000ff');
  close((await pixels())[0], [128, 0, 127, 255]);
  await hex.press('Control+z');
  await hex.press('Control+y');
  assert.deepEqual(await page.evaluate(() => window.commands), ['open_photo', 'process_photo', 'processing_preview', 'accept_processing', 'edit_state']);
}
