import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';

const cwd = mkdtempSync(join(tmpdir(), 'weedout notes '));
const project = 'https://github.com/c3d-gg/weedout/blob/';
const notes = [
  '# Weedout 2.3.4', '## Installation', '[Install](' + project + 'v2.3.4/docs/installation.md)',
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
  reject(notes.replace('[Install](', '('), /Missing release notes link: docs\/installation\.md/);
  reject(notes.replace('audit.md', 'audit.md.bak'), /Missing release notes link: docs\/release\/audit\.md/);
  reject(notes + '\n[More](' + project + 'v2.3.40/README.md)', /Stale release notes tag/);
  reject(notes + '\n' + project + 'v1.0.0/docs/release/audit.md', /Stale release notes tag/);
  reject(notes + '\n[Old](https://github.com/C3D-GG/Weedout/blob/v2.3.3/README.md)', /Stale release notes tag/);
  reject(notes, /BiRefNet-LICENSE/);
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
