import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { hash, verifiedPackage } from './payload.mjs';

// Read MajorLinkerVersion and MinorLinkerVersion from each PE32+ optional header.
function runtimeMinor(path) {
  const bytes = readFileSync(path);
  const pe = bytes.readUInt32LE(60);
  assert.equal(bytes.readUInt32LE(pe), 0x4550, 'Expected PE signature');
  assert.equal(bytes.readUInt16LE(pe + 24), 0x20b, 'Expected PE32+');
  assert.equal(bytes[pe + 26], 14, 'Review MSVC runtime requirements for this linker');
  return bytes[pe + 27];
}

export function windowsSetup(payload, version, work, out, debug = false) {
  assert.match(version, /^\d+\.\d+\.\d+$/);
  assert.equal(execFileSync('makensis', ['/VERSION'], { encoding: 'utf8' }).trim(), 'v3.13');
  const name = 'Weedout-' + version + '-windows-x64' + (debug ? '-debug' : '') + '-setup.exe';
  const app = join(work, 'app');
  payload.copyTo(app, 'setup');
  const minor = Math.max(44, ...readdirSync(app).filter(file => /\.(exe|dll)$/i.test(file))
    .map(file => runtimeMinor(join(app, file))));
  assert.ok(minor <= 52, 'Update the pinned x64 redistributable in vcredist.ps1 for this linker');
  copyFileSync('scripts/vcredist.ps1', join(work, 'vcredist.ps1'));
  const paths = readdirSync(app).map(file => {
    assert.match(file, /^[\w. -]+$/);
    return '"$INSTDIR\\app\\' + file + '"';
  });
  const names = readdirSync(app).map(file => "'app\\" + file + "'");
  const guard = readFileSync('scripts/ownership.ps1', 'utf8').replace("'PAYLOAD_PLACEHOLDER'", names.join(', '));
  writeFileSync(join(work, 'ownership.ps1'), guard);
  writeFileSync(join(work, 'remove.nsh'), paths.map(path => 'Delete ' + path).join('\n') + '\n');
  copyFileSync('scripts/windows.nsi', join(work, 'windows.nsi'));
  execFileSync('makensis', ['/V2', '/WX', '/NOCONFIG', '/DVC_MINOR=' + minor, '/DVERSION=' + version, 'windows.nsi'],
    { cwd: work, stdio: 'inherit' });
  const setup = join(work, 'candidate.exe');
  const digest = hash(setup);
  const extracted = join(work, 'extracted');
  execFileSync('7z', ['x', setup, '-o' + extracted]);
  assert.deepEqual(readdirSync(extracted).sort(), ['$PLUGINSDIR']);
  assert.deepEqual(readdirSync(join(extracted, '$PLUGINSDIR')).sort(), ['System.dll', 'ownership.ps1', 'stage', 'vcredist.ps1']);
  assert.deepEqual(readFileSync(join(extracted, '$PLUGINSDIR/vcredist.ps1')), readFileSync('scripts/vcredist.ps1'));
  assert.equal(readFileSync(join(extracted, '$PLUGINSDIR/ownership.ps1'), 'utf8'), guard);
  const stage = join(extracted, '$PLUGINSDIR/stage');
  assert.deepEqual(readdirSync(stage).sort(), ['Uninstall.exe', 'app']);
  payload.verify(join(stage, 'app'), 'setup');
  verifiedPackage(setup, out, digest, name);
}
