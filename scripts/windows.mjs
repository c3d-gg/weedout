import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFileSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const hash = path => createHash('sha256').update(readFileSync(path)).digest('hex');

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
  writeFileSync(join(work, 'conflicts.nsh'), paths.map(path => 'IfFileExists ' + path + ' conflict').join('\n') + '\n');
  writeFileSync(join(work, 'remove.nsh'), paths.map(path => 'Delete ' + path).join('\n') + '\n');
  copyFileSync('scripts/windows.nsi', join(work, 'windows.nsi'));
  execFileSync('makensis', ['/V2', '/WX', '/NOCONFIG', '/DVERSION=' + version, 'windows.nsi'],
    { cwd: work, stdio: 'inherit' });
  const setup = join(work, 'candidate.exe');
  const digest = hash(setup);
  const extracted = join(work, 'extracted');
  execFileSync('7z', ['x', setup, '-o' + extracted]);
  assert.deepEqual(readdirSync(extracted).sort(), ['$PLUGINSDIR', 'Uninstall.exe', 'app']);
  assert.deepEqual(readdirSync(join(extracted, '$PLUGINSDIR')), ['System.dll']);
  payload.verify(join(extracted, 'app'), 'setup');
  const result = join(out, name);
  copyFileSync(setup, result);
  assert.equal(hash(result), digest);
  writeFileSync(result + '.sha256', digest + '  ' + name + '\n');
  console.log('Setup extraction passed:', result, digest);
}
