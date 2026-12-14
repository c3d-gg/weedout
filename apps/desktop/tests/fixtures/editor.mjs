import assert from 'node:assert/strict';

export async function checkEditor(page, png) {
  const button = name => page.getByRole('button', { name, exact: true });
  const replace = button('Replace');
  const slider = page.getByLabel('Original background');
  await slider.press('PageUp');
  const split = await slider.inputValue();
  await page.keyboard.press('Escape');
  await page.getByRole('button', { name: /Resume edit/ }).press('Enter');
  assert.equal(await slider.inputValue(), split);
  await page.emulateMedia({ reducedMotion: 'reduce' });
  for (const [width, height] of [[1280, 800], [960, 640], [512, 384], [320, 240]]) {
    await page.setViewportSize({ width, height });
    await page.evaluate(() => scrollTo(0, 0));
    const canvas = page.locator('canvas');
    const bounds = await canvas.boundingBox();
    const panel = await page.getByRole('complementary', { name: 'Processing' }).boundingBox();
    const save = button('Save PNG');
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth && !document.getAnimations().length));
    if (width >= 960) {
      assert.ok(bounds.height >= height / 2 && bounds.x + bounds.width < panel.x);
      assert.ok((await save.boundingBox()).y < height);
    } else {
      assert.ok(bounds.height >= 128 && panel.y >= bounds.y + bounds.height);
      assert.ok((await save.boundingBox()).y < panel.y);
      assert.ok(Math.abs(panel.x + panel.width / 2 - (bounds.x + bounds.width / 2)) <= 1,
        'Compact Processing panel stays centered under the canvas');
    }
    for (const control of [replace, button('Fit'), button('Undo'), save, button('Run again')])
      await control.click({ trial: true });
  }
  await page.setViewportSize({ width: 960, height: 720 });
  const file = { name: 'new.png', mimeType: 'image/png', buffer: Buffer.from(png) };
  const choose = async action => {
    const pending = page.waitForEvent('filechooser');
    await action();
    await (await pending).setFiles(file);
    await page.getByRole('dialog', { name: 'Before leaving' }).waitFor();
  };
  await choose(() => replace.click());
  await button('Keep editing').click();
  await page.waitForFunction(() => document.activeElement?.textContent.trim() === 'Replace');
  assert.equal(await slider.inputValue(), split);
  assert.equal(await page.evaluate(() => window.commands.filter(c => c === 'open_photo').length), 1);
  await choose(() => page.keyboard.press('Control+o'));
  await button('Discard').click();
  await page.getByText('new.png', { exact: true }).waitFor();
  assert.ok(await slider.isHidden());
  assert.equal(await page.evaluate(() => window.discard), 'yes');
}
