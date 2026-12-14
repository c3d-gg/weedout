import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { chmodSync, copyFileSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

export function debian(payload, version, work, out, debug = false) {
  const name = 'Weedout-' + version + '-ubuntu-amd64' + (debug ? '-debug' : '') + '.deb';
  const archive = join(out, name);
  const root = join(work, 'debian');
  mkdirSync(join(root, 'usr/lib'), { recursive: true });
  payload.copyTo(join(root, 'usr/lib/weedout'), 'deb');
  const icon = 'usr/share/icons/hicolor/512x512/apps/gg.c3d.weedout.png';
  const desktop = 'usr/share/applications/gg.c3d.weedout.desktop';
  mkdirSync(join(root, dirname(icon)), { recursive: true });
  copyFileSync('apps/desktop/src-tauri/icons/icon.png', join(root, icon));
  mkdirSync(join(root, dirname(desktop)), { recursive: true });
  writeFileSync(join(root, desktop), `[Desktop Entry]
Type=Application
Name=Weedout
Comment=Remove photo backgrounds locally
Exec=/usr/lib/weedout/weedout
Icon=gg.c3d.weedout
Terminal=false
Categories=Graphics;Photography;
`);
  mkdirSync(join(root, 'DEBIAN'));
  writeFileSync(join(root, 'DEBIAN/control'), `Package: weedout
Version: ${version}
Architecture: amd64
Section: graphics
Priority: optional
Maintainer: Weedout <mathewcst@users.noreply.github.com>
Homepage: https://github.com/c3d-gg/weedout
Depends: ca-certificates, zenity, libc6, libgcc-s1, libstdc++6, libssl3t64, libdbus-1-3,
 libgtk-3-0t64, libwebkit2gtk-4.1-0, libjavascriptcoregtk-4.1-0, libsoup-3.0-0,
 libglib2.0-0t64, libgdk-pixbuf-2.0-0, libcairo2, libpango-1.0-0, libxdo3
Description: Remove photo backgrounds locally
`);

  // dpkg preserves modes, including a builder's private umask.
  chmodSync(root, 0o755);
  for (const entry of readdirSync(root, { recursive: true, withFileTypes: true })) {
    chmodSync(join(entry.parentPath, entry.name), entry.isDirectory() ? 0o755 : 0o644);
  }
  chmodSync(join(root, 'usr/lib/weedout/weedout'), 0o755);
  execFileSync('dpkg-deb', ['--root-owner-group', '--build', root, archive]);
  const extracted = join(work, 'deb-extracted');
  execFileSync('dpkg-deb', ['--raw-extract', archive, extracted]);
  payload.verify(join(extracted, 'usr/lib/weedout'), 'deb');
  const extras = readdirSync(extracted, { recursive: true, withFileTypes: true })
    .filter(entry => !entry.isDirectory() && entry.parentPath !== join(extracted, 'usr/lib/weedout'))
    .map(entry => join(entry.parentPath, entry.name));
  const metadata = ['DEBIAN/control', desktop, icon];
  assert.deepEqual(extras.sort(), metadata.map(file => join(extracted, file)).sort());
  for (const file of metadata) {
    assert.deepEqual(readFileSync(join(extracted, file)), readFileSync(join(root, file)), file);
  }
  execFileSync('desktop-file-validate', [join(extracted, desktop)]);
  const digest = createHash('sha256').update(readFileSync(archive)).digest('hex');
  writeFileSync(archive + '.sha256', digest + '  ' + name + '\n');
  console.log('Verified Debian package:', archive, digest);
}
