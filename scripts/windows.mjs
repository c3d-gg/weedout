import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { hash, verifiedPackage } from './payload.mjs';

export function windowsSetup(payload, version, work, out, debug = false) {
  assert.match(version, /^\d+\.\d+\.\d+$/);
  assert.equal(execFileSync('makensis', ['/VERSION'], { encoding: 'utf8' }).trim(), 'v3.13');
  const name = 'Weedout-' + version + '-windows-x64' + (debug ? '-debug' : '') + '-setup.exe';
  const app = join(work, 'app');
  payload.copyTo(app, 'setup');
  const paths = readdirSync(app).map(file => {
    assert.match(file, /^[\w. -]+$/);
    return '"$INSTDIR\\app\\' + file + '"';
  });
  const names = readdirSync(app).map(file => "'app\\" + file + "'");
  const guard = readFileSync('scripts/ownership.ps1', 'utf8').replace("'PAYLOAD_PLACEHOLDER'", names.join(', '));
  writeFileSync(join(work, 'ownership.ps1'), guard);
  writeFileSync(join(work, 'remove.nsh'), paths.map(path => 'Delete ' + path).join('\n') + '\n');
  copyFileSync('scripts/windows.nsi', join(work, 'windows.nsi'));
  execFileSync('makensis', ['/V2', '/WX', '/NOCONFIG', '/DVERSION=' + version, 'windows.nsi'],
    { cwd: work, stdio: 'inherit' });
  const setup = join(work, 'candidate.exe');
  const digest = hash(setup);
  const extracted = join(work, 'extracted');
  execFileSync('7z', ['x', setup, '-o' + extracted]);
  assert.deepEqual(readdirSync(extracted).sort(), ['$PLUGINSDIR', 'Uninstall.exe', 'app']);
  assert.deepEqual(readdirSync(join(extracted, '$PLUGINSDIR')).sort(), ['System.dll', 'ownership.ps1']);
  assert.equal(readFileSync(join(extracted, '$PLUGINSDIR/ownership.ps1'), 'utf8'), guard);
  payload.verify(join(extracted, 'app'), 'setup');
  verifiedPackage(setup, out, digest, name);
}
