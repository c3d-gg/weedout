import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { applicationPayload } from './payload.mjs';

const cwd = mkdtempSync(join(tmpdir(), 'weedout notes '));
const project = 'https://github.com/c3d-gg/weedout/blob/';
const eigen = 'https://github.com/c3d-gg/weedout/releases/download/v0.1.2/eigen-1d8b82b0740839c0de7f1242a3585e3390ff5f33.zip';
const notes = [
  '# Weedout 2.3.4', '[Eigen](' + eigen + ')',
  '## Installation', '[Install](' + project + 'v2.3.4/docs/installation.md)',
  '## Tested behavior', '## Known limitations', '[Audit](' + project + 'v2.3.4/docs/release/audit.md)',
].join('\n');

function reject(text, reason) {
  writeFileSync(join(cwd, 'docs/release/notes.md'), text);
  const result = spawnSync(process.execPath, [resolve('scripts/package.mjs')], { cwd, encoding: 'utf8' });
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, reason);
}

try {
  for (const file of ['LICENSE', 'THIRD_PARTY.md', 'docs/installation.md', 'packages/ui/LICENSE.shadcn-svelte.md',
    'packages/ui/README.md']) {
    mkdirSync(join(cwd, dirname(file)), { recursive: true });
    copyFileSync(file, join(cwd, file));
  }
  mkdirSync(join(cwd, 'docs/release'), { recursive: true });
  mkdirSync(join(cwd, 'apps/desktop/src-tauri'), { recursive: true });
  writeFileSync(join(cwd, 'apps/desktop/src-tauri/Cargo.toml'), 'version = "2.3.4"\n');
  reject(notes.replace('/download/v0.1.2/', '/download/v2.3.4/'), /Missing preserved Eigen source link/);
  reject(notes.replace('[Install](', '('), /Missing release notes link: docs\/installation\.md/);
  reject(notes.replace('audit.md', 'audit.md.bak'), /Missing release notes link: docs\/release\/audit\.md/);
  reject(notes + '\n[More](' + project + 'v2.3.40/README.md)', /Stale release notes tag/);
  reject(notes + '\n' + project + 'v1.0.0/docs/release/audit.md', /Stale release notes tag/);
  reject(notes + '\n[Old](https://github.com/C3D-GG/Weedout/blob/v2.3.3/README.md)', /Stale release notes tag/);
  reject(notes, /BiRefNet-LICENSE/);
  const unsafe = spawnSync(process.execPath, [resolve('scripts/package.mjs'), '--rehearse-install'], {
    cwd, encoding: 'utf8', env: { ...process.env, RUNNER_ENVIRONMENT: 'self-hosted' },
  });
  assert.equal(unsafe.status, 1);
  assert.match(unsafe.stderr, /Requires a disposable GitHub-hosted runner/);

  // One reviewed build supplies independent copies in either order.
  for (const [platform, exe, formats] of [
    ['win32', 'weedout.exe', ['zip', 'setup']],
    ['linux', 'weedout', ['deb', 'tar.gz']],
  ]) {
    const stage = join(cwd, platform);
    mkdirSync(stage);
    writeFileSync(join(stage, exe), 'reviewed build');
    const payload = applicationPayload(stage, platform);
    for (const format of formats) {
      const copy = join(cwd, format);
      payload.copyTo(copy, format);
      const verify = () => payload.verify(copy, format);
      verify();
      assert.equal(readFileSync(join(copy, exe), 'utf8'), 'reviewed build');
      assert.equal(readFileSync(join(copy, 'PACKAGE_FORMAT'), 'utf8'), format + '\n');

      assert.throws(() => payload.verify(copy, formats.find(other => other !== format)), /PACKAGE_FORMAT/);
      writeFileSync(join(copy, 'lite.onnx'), 'smoke only');
      assert.throws(verify, /Unexpected.*lite.onnx/);
      rmSync(join(copy, 'lite.onnx'));
      writeFileSync(join(copy, exe), 'changed');
      assert.throws(verify, /Changed.*weedout/);
      rmSync(join(copy, exe));
      assert.throws(verify, /Missing.*weedout/);
    }
    assert.deepEqual(readdirSync(stage), [exe]);
  }
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
