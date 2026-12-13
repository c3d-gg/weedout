import assert from 'node:assert/strict';

export async function checkBackdrop(page) {
  const group = page.getByRole('group', { name: 'Preview background' });
  const swatch = name => group.getByRole('button', { name });
  // Sample the composited WebView output, including the CSS behind the half-red PNG.
  async function pixels() {
    const png = await page.locator('canvas').screenshot({ animations: 'disabled' });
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
  await swatch('White').press('Enter');
  close((await pixels())[0], [255, 127, 127, 255]);
  await swatch('Black').press('Space');
  close((await pixels())[0], [128, 0, 0, 255]);
  await swatch('Checkerboard').press('Enter');
  assert.deepEqual((await pixels()).sort(), checker);
  const hex = group.getByRole('textbox', { name: 'Preview HEX' });
  await hex.fill('#00fF80');
  close((await pixels())[0], [128, 127, 64, 255]);
  for (const invalid of ['#fff', '1234567', 'ff00gg', '']) {
    await hex.fill(invalid);
    assert.equal(await hex.getAttribute('aria-invalid'), 'true');
    assert.match(await group.getByRole('alert').innerText(), /6.*hex/i);
    close((await pixels())[0], [128, 127, 64, 255]);
  }
  await swatch('White').press('Enter');
  await swatch('Custom').press('Space');
  assert.equal(await group.getByRole('alert').count(), 0);
  close((await pixels())[0], [128, 127, 64, 255]);
  await hex.fill('0000ff');
  close((await pixels())[0], [128, 0, 127, 255]);
  await hex.press('Control+z');
  assert.deepEqual(await page.evaluate(() => window.commands), ['open_photo', 'process_photo', 'edit_state']);
}
