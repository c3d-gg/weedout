import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

for (const [platform, library, hash] of [
  ['win32', 'onnxruntime.dll', 'b2ba7ca16e0e4fe71ad5148744ab885a2f5809e52a0c3de4d9ba3853a03977f9'],
  ['linux', 'libonnxruntime.so', '5bd5bedf736fc501692435d0ec4f6e8b2bdf48cd30af8e6d00d61b3ddc9a7ab8'],
]) {
  const dir = mkdtempSync(join(tmpdir(), 'weedout runtime '));
  try {
    execFileSync(process.execPath, ['scripts/runtime.mjs', platform, dir]);
    const files = readdirSync(dir);
    assert.equal(files.length, 4);
    assert.equal(createHash('sha256').update(readFileSync(join(dir, library))).digest('hex'), hash);
    assert.match(readFileSync(join(dir, 'ORT-LICENSE'), 'utf8'), /Copyright .*Microsoft Corporation/);
    assert.ok(readFileSync(join(dir, 'ORT-ThirdPartyNotices.txt')).length > 1000);
  } finally {
    rmSync(dir, { recursive: true });
  }
}
