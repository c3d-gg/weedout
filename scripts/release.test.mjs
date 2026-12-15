import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const version = readFileSync('apps/desktop/src-tauri/Cargo.toml', 'utf8').match(/^version = "(.+)"/m)[1];
assert.equal(readFileSync('Cargo.lock', 'utf8').match(/^name = "weedout"\r?\nversion = "(.+)"/m)?.[1], version);
assert.equal(readFileSync('docs/release/notes.md', 'utf8').split(/\r?\n/, 1)[0], '# Weedout ' + version);
const root = mkdtempSync(join(tmpdir(), 'weedout release '));
const check = (...args) => spawnSync(process.execPath, ['scripts/release.mjs', root, ...args], { encoding: 'utf8' });
try {
  for (const suffix of ['windows-x64.zip', 'windows-x64-setup.exe', 'ubuntu-amd64.tar.gz', 'ubuntu-amd64.deb']) {
    const name = 'Weedout-' + version + '-' + suffix;
    const file = join(root, name);
    writeFileSync(file, 'candidate');
    const digest = createHash('sha256').update('candidate').digest('hex');
    writeFileSync(file + '.sha256', digest + '  ' + name + '\n');
    if (suffix === 'windows-x64-setup.exe') {
      const windows = check('Windows');
      assert.equal(windows.status, 0, windows.stderr);
      assert.equal(windows.stdout.trim().split('\n').length, 4);
    }
  }
  assert.match(check('Windows').stderr, /Unexpected release files/);
  const valid = check();
  assert.equal(valid.status, 0, valid.stderr);
  assert.equal(valid.stdout.trim().split('\n').length, 8);
  writeFileSync(join(root, 'unreviewed'), 'extra');
  assert.match(check().stderr, /Unexpected release files/);
  rmSync(join(root, 'unreviewed'));
  const setup = join(root, 'Weedout-' + version + '-windows-x64-setup.exe');
  writeFileSync(setup, 'tampered');
  assert.match(check().stderr, /Invalid SHA-256/);
  writeFileSync(setup, '');
  assert.match(check().stderr, /Empty package/);
  rmSync(setup + '.sha256');
  assert.match(check().stderr, /Unexpected release files/);
} finally {
  rmSync(root, { recursive: true });
}
