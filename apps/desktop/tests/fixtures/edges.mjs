import assert from 'node:assert/strict';
import { copyFile, unlink } from 'node:fs/promises';
import { resolve } from 'node:path';

// Only called with the isolated --offline-switch model directory.
export async function checkEdges(page, root) {
  const button = name => page.getByRole('button', { name, exact: true });
  const selected = name => button(name).and(page.locator('[aria-pressed="true"]'));
  await selected('Clean edges').waitFor();
  await page.getByText(/300 × 150 px · .*ms total · Segmentation · CPU only · .*ms · Cleanup · CPU/).waitFor();
  await unlink(resolve(root, 'birefnet-general-lite.onnx'));
  await button('Standard').click();
  await selected('Standard').waitFor();
  await page.getByText(/Segmentation · CPU only · cached$/).waitFor();
  await button('Fine detail').click();
  await button('View ViTMatte status').waitFor();
  await page.keyboard.press('Control+m');
  await page.getByText('Not installed', { exact: true }).waitFor();
  assert.equal(await page.getByLabel('Model', { exact: true }).inputValue(), 'matte');
  await page.keyboard.press('Escape');
  await button('View ViTMatte status').click();
  await page.getByText('Not installed', { exact: true }).waitFor();
  assert.equal(await page.getByLabel('Model', { exact: true }).inputValue(), 'matte');
  await page.keyboard.press('Escape');
  await selected('Standard').waitFor();
  assert.ok(await button('Save PNG').isEnabled());
  await button('Soft edges').click();
  await selected('Soft edges').waitFor({ timeout: 90000 });
  await page.getByText(/cached · Alpha Matting · CPU · .*ms · Cleanup · CPU/).waitFor();
  if (process.env.WEEDOUT_MATTE) {
    await copyFile(process.env.WEEDOUT_MATTE, resolve(root, 'vitmatte.onnx'));
    await page.getByLabel('Processing device').selectOption('auto');
    await button('Fine detail').click();
    await selected('Fine detail').waitFor({ timeout: 90000 });
    await page.getByText(/cached · ViTMatte · CPU fallback · .+ · .*ms · Cleanup · CPU/).waitFor();
  }
  await button('Clean edges').click();
  await page.getByText(/cached · Cleanup · CPU · cached/).waitFor();
  assert.equal(await page.getByLabel('Feather').inputValue(), '1');
}
