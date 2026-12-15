import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { realpathSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { applicationPayload } from './payload.mjs';
import { windowsSetup } from './windows.mjs';

const work = mkdtempSync(join(realpathSync.native(tmpdir()), 'weedout setup '));
try {
  const stage = join(work, 'common');
  mkdirSync(stage);
  for (const file of ['weedout.exe', 'onnxruntime.dll', 'LICENSE', 'DEPENDENCIES.txt']) {
    writeFileSync(join(stage, file), 'fixture ' + file);
  }
  writeFileSync(join(work, 'lite.onnx'), 'private smoke input');
  const payload = applicationPayload(stage, 'win32');
  windowsSetup(payload, '2.3.4', work, work);
  const name = 'Weedout-2.3.4-windows-x64-setup.exe';
  const setup = join(work, name);
  const metadata = execFileSync('powershell.exe', ['-NoProfile', '-Command',
    '(Get-Item -LiteralPath $env:SETUP_FILE).VersionInfo | Select-Object FileDescription, ProductVersion | ConvertTo-Json'],
    { env: { ...process.env, SETUP_FILE: setup } });
  assert.deepEqual(JSON.parse(metadata), { FileDescription: 'Weedout Setup', ProductVersion: '2.3.4' });
  const digest = createHash('sha256').update(readFileSync(setup)).digest('hex');
  assert.equal(readFileSync(setup + '.sha256', 'utf8'), digest + '  ' + name + '\n');
  const extracted = join(work, 'inspection');
  execFileSync('7z', ['x', setup, '-o' + extracted]);
  assert.deepEqual(readdirSync(extracted).sort(), ['$PLUGINSDIR', 'Uninstall.exe', 'app']);
  payload.verify(join(extracted, 'app'), 'setup');

  // Exercise the same preflight as Setup with a private shortcut and no registration.
  const link = join(work, 'Weedout.lnk');
  const guard = mode => execFileSync('powershell.exe', ['-NoProfile', '-NonInteractive',
    '-File', join(work, 'ownership.ps1'), mode, extracted, link], { stdio: 'pipe' });
  const shortcut = target => execFileSync('powershell.exe', ['-NoProfile', '-Command',
    '$s=(New-Object -ComObject WScript.Shell).CreateShortcut($env:LINK_FILE); $s.TargetPath=$env:TARGET_FILE; $s.Save()'],
    { env: { ...process.env, LINK_FILE: link, TARGET_FILE: target } });
  const app = join(extracted, 'app/weedout.exe');
  const empty = join(work, 'empty');
  execFileSync('powershell.exe', ['-NoProfile', '-NonInteractive',
    '-File', join(work, 'ownership.ps1'), 'Fresh', empty, link]);
  assert.throws(() => guard('Fresh'));
  assert.throws(() => guard('Check'));
  shortcut(app);
  guard('Record');
  guard('Check');
  shortcut(join(stage, 'weedout.exe'));
  assert.throws(() => guard('Record'));
  assert.throws(() => guard('Check'));
  assert.ok(readFileSync(link).length);
  shortcut(app);
  guard('Record');
  const previous = readFileSync(app);
  rmSync(app);
  guard('Check');
  writeFileSync(app, 'unrelated');
  assert.throws(() => guard('Check'));
  assert.equal(readFileSync(app, 'utf8'), 'unrelated');
  writeFileSync(app, previous);
  writeFileSync(join(extracted, 'Uninstall.exe'), 'unrelated');
  assert.throws(() => guard('Check'));
} finally {
  rmSync(work, { recursive: true, force: true });
}
