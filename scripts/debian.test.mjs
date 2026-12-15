import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { debian } from './debian.mjs';
import { applicationPayload } from './payload.mjs';

const work = mkdtempSync(join(tmpdir(), 'weedout deb '));
try {
  const stage = join(work, 'common');
  mkdirSync(stage);
  writeFileSync(join(stage, 'weedout'), 'synthetic executable', { mode: 0o755 });
  writeFileSync(join(stage, 'LICENSE'), 'reviewed notice');
  const payload = applicationPayload(stage, 'linux');
  const mask = process.umask(0o077);
  try {
    debian(payload, '2.3.4', work, work);
  } finally {
    process.umask(mask);
  }

  const name = 'Weedout-2.3.4-ubuntu-amd64.deb';
  execFileSync('sha256sum', ['--check', name + '.sha256'], { cwd: work });
  const archive = join(work, name);
  const field = key => execFileSync('dpkg-deb', ['-f', archive, key], { encoding: 'utf8' }).trim();
  assert.equal(field('Package'), 'weedout');
  assert.equal(field('Architecture'), 'amd64');
  assert.equal(field('Version'), '2.3.4');
  const dependencies = field('Depends').split(/,\s*/);
  for (const required of ['zenity', 'ca-certificates', 'libwebkit2gtk-4.1-0', 'libgtk-3-0t64',
    'libssl3t64', 'libdbus-1-3', 'libstdc++6']) {
    assert.ok(dependencies.includes(required), 'Missing dependency: ' + required);
  }
  const root = join(work, 'unpacked');
  execFileSync('dpkg-deb', ['--raw-extract', archive, root]);
  assert.deepEqual(readdirSync(join(root, 'DEBIAN')), ['control']);
  const contents = execFileSync('dpkg-deb', ['-c', archive], { encoding: 'utf8' });
  for (const line of contents.trimEnd().split('\n')) {
    assert.match(line, /^(drwxr-xr-x|-rw-r--r--|-rwxr-xr-x) root\/root\s/);
  }
  payload.verify(join(root, 'usr/lib/weedout'), 'deb');
  const desktop = join(root, 'usr/share/applications/gg.c3d.weedout.desktop');
  execFileSync('desktop-file-validate', [desktop]);
  const entry = readFileSync(desktop, 'utf8');
  assert.match(entry, /^StartupWMClass=Weedout$/m);
  assert.match(entry, /^Name=Weedout$/m);
  assert.match(entry, /^Exec=\/usr\/lib\/weedout\/weedout$/m);
  assert.match(entry, /^Icon=gg\.c3d\.weedout$/m);
  assert.deepEqual(readFileSync(join(root, 'usr/share/icons/hicolor/512x512/apps/gg.c3d.weedout.png')),
    readFileSync('apps/desktop/src-tauri/icons/icon.png'));
  assert.equal(statSync(join(root, 'usr/lib/weedout/weedout')).mode & 0o777, 0o755);
} finally {
  rmSync(work, { recursive: true, force: true });
}
