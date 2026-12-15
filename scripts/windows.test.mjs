import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, realpathSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { applicationPayload } from './payload.mjs';
import { windowsSetup } from './windows.mjs';

const work = mkdtempSync(join(realpathSync.native(tmpdir()), 'weedout setup '));
try {
  // Only run this inert copy of the NSIS dialogs. Never launch the candidate.
  writeFileSync(join(work, 'dialog.nsi'), `Unicode true
RequestExecutionLevel user
Name "Weedout"
OutFile "dialog.exe"
Page instfiles
Function .onInit
  MessageBox MB_OKCANCEL "Save your work and close Weedout. Install or replace Weedout for your account?" IDOK webview
  Abort
webview:
  IfFileExists "$EXEDIR\\missing" 0 ready
  MessageBox MB_RETRYCANCEL "Install Microsoft WebView2 Evergreen Runtime from developer.microsoft.com/microsoft-edge/webview2/ and retry." IDRETRY webview
  Abort
ready:
FunctionEnd
Section
  WriteUninstaller "$EXEDIR\\Uninstall.exe"
  IfFileExists "$EXEDIR\\conflict" 0 done
  MessageBox MB_ICONSTOP "Cannot confirm ownership. Check Installed apps, the Weedout folder, Start shortcut and Windows PowerShell policy." /SD IDOK
  SetErrorLevel 2
  Quit
done:
SectionEnd
Section "Uninstall"
  IfFileExists "$INSTDIR\\conflict" 0 removed
  SetErrorLevel 2
  Quit
removed:
  Sleep 300
  FileOpen $0 "$INSTDIR\\removed" w
  FileClose $0
SectionEnd
`);
  execFileSync('makensis', ['/V2', '/WX', '/NOCONFIG', 'dialog.nsi'], { cwd: work });
  const dialog = (action, file = 'dialog.exe', stdio = 'inherit') => execFileSync('powershell.exe', ['-NoProfile', '-NonInteractive',
    '-File', 'scripts/setup-process.ps1', action, join(work, file)], { stdio, timeout: 75000 });
  dialog('Cancel');
  writeFileSync(join(work, 'missing'), 'fixture');
  assert.throws(() => dialog('Install', 'dialog.exe', 'pipe'), error =>
    error.status === 1 && /WebView2/.test(error.stderr) && /Unexpected\s+Setup\s+prompt/.test(error.stderr));
  rmSync(join(work, 'missing'));
  assert.ok(!existsSync(join(work, 'Uninstall.exe')));
  dialog('Install');
  dialog('Repair');
  writeFileSync(join(work, 'conflict'), 'fixture');
  dialog('RejectRemoval', 'Uninstall.exe');
  assert.ok(!existsSync(join(work, 'removed')));
  dialog('Conflict');
  rmSync(join(work, 'conflict'));
  dialog('Remove', 'Uninstall.exe');
  assert.ok(existsSync(join(work, 'removed')));

  const stage = join(work, 'common');
  mkdirSync(stage);
  for (const file of ['LICENSE', 'DEPENDENCIES.txt']) {
    writeFileSync(join(stage, file), 'fixture ' + file);
  }
  // Synthetic PE32+ headers carry the linker version used for the VC runtime floor.
  const pe = Buffer.alloc(128);
  pe.write('MZ');
  pe.writeUInt32LE(64, 60);
  pe.write('PE', 64);
  pe.writeUInt16LE(0x20b, 88);
  pe[90] = 15;
  writeFileSync(join(stage, 'weedout.exe'), pe);
  const unsupported = join(work, 'unsupported');
  mkdirSync(unsupported);
  assert.throws(() => windowsSetup(applicationPayload(stage, 'win32'), '2.3.4', unsupported, work),
    /MSVC/);
  pe[90] = 14;
  pe[91] = 53;
  writeFileSync(join(stage, 'weedout.exe'), pe);
  const newer = join(work, 'newer');
  mkdirSync(newer);
  assert.throws(() => windowsSetup(applicationPayload(stage, 'win32'), '2.3.4', newer, work),
    /pinned x64 redistributable/);
  pe[91] = 52;
  writeFileSync(join(stage, 'weedout.exe'), pe);
  pe[91] = 40;
  writeFileSync(join(stage, 'onnxruntime.dll'), pe);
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
  const inspection = join(work, 'inspection');
  execFileSync('7z', ['x', setup, '-o' + inspection]);
  const extracted = join(inspection, '$PLUGINSDIR/stage');
  assert.deepEqual(readdirSync(extracted).sort(), ['Uninstall.exe', 'app']);
  payload.verify(join(extracted, 'app'), 'setup');

  // Exercise the archived helper without downloading or running an installer.
  const plugins = join(inspection, '$PLUGINSDIR');
  const runtime = mode => execFileSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', `
    function Invoke-WebRequest($Uri, $OutFile, $TimeoutSec, [switch]$UseBasicParsing) {
      if ($Uri -notlike 'https://download.visualstudio.microsoft.com/*/VC_redist.x64.exe') { throw 'Unexpected URL' }
      Set-Content -LiteralPath $OutFile -Value 'fixture'
    }
    function Start-Process($FilePath, $ArgumentList, [switch]$Wait, [switch]$PassThru) {
      if (!$Wait -or !$PassThru -or $ArgumentList -ne '/install /passive /norestart') { throw 'Unexpected arguments' }
      Set-Content -LiteralPath 'launched' -Value $FilePath
      @{ ExitCode = 3010 }
    }
    function Get-FileHash {
      if ($env:MODE -eq 'verified') {
        return @{ Hash = '7ACA0477C32519E54D888102ECF02495C8C05F83D61858A73BF75958DDC29835' }
      }
      return @{ Hash = 'invalid' }
    }
    & './vcredist.ps1'
    exit $LASTEXITCODE
  `], { cwd: plugins, env: { ...process.env, MODE: mode }, stdio: 'pipe' });
  assert.throws(() => runtime('corrupt'), error => /Unexpected Visual C\+\+ installer checksum/.test(error.stderr));
  assert.ok(!existsSync(join(plugins, 'launched')));
  assert.ok(!existsSync(join(plugins, 'VC_redist.x64.exe')));
  assert.throws(() => runtime('verified'), error => error.status === 3010);
  assert.ok(existsSync(join(plugins, 'launched')));
  assert.ok(!existsSync(join(plugins, 'VC_redist.x64.exe')));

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
  const install = (mode, source = extracted) => execFileSync('powershell.exe', ['-NoProfile', '-NonInteractive',
    '-File', join(work, 'ownership.ps1'), mode, empty, link, source], { stdio: 'pipe' });
  const installed = join(empty, 'app/weedout.exe');
  // WScript rejects incomplete MZ images. Use inert text for shortcut targets.
  const previous = Buffer.from('old release');
  writeFileSync(join(stage, 'weedout.exe'), previous);
  rmSync(app);
  assert.throws(() => install('Install'), { status: 3 });
  assert.ok(!existsSync(join(empty, 'Uninstall.exe')));
  writeFileSync(app, previous);
  const redirected = join(work, 'redirected');
  symlinkSync(extracted, redirected, 'junction');
  assert.throws(() => install('Install', redirected), { status: 3 });
  assert.ok(!existsSync(installed) && !existsSync(link));
  writeFileSync(installed, previous);
  assert.throws(() => install('Install'), { status: 1 }, 'Identical unowned file must block Setup');
  rmSync(installed);
  install('Install');
  for (const file of readdirSync(join(extracted, 'app'))) {
    assert.deepEqual(readFileSync(join(empty, 'app', file)), readFileSync(join(extracted, 'app', file)));
  }
  // Old Setup shipped two more notices. A forged record must not authorize other paths.
  const manifest = join(empty, 'ownership.json');
  const record = JSON.parse(readFileSync(manifest));
  for (const file of ['app\\ORT-LICENSE', 'app\\UI-README.md', 'app\\private.txt', 'app\\..\\outside.txt']) {
    writeFileSync(join(empty, file), previous);
    record[file] = record['app\\weedout.exe'];
  }
  writeFileSync(manifest, JSON.stringify(record));
  writeFileSync(join(empty, 'app/UI-README.md'), 'edited');
  writeFileSync(app, 'new release');
  // Lock the Start shortcut against replacement late in the update.
  execFileSync('powershell.exe', ['-NoProfile', '-Command',
    '$lock=[IO.File]::OpenRead($env:LINK_FILE); try {',
    '& powershell.exe -NoProfile -File $env:GUARD Update $env:ROOT $env:LINK_FILE $env:STAGE;',
    'if ($LASTEXITCODE -ne 3) { exit 1 } } finally { $lock.Dispose() }; exit 0'],
    { stdio: 'pipe', env: { ...process.env, LINK_FILE: link, GUARD: join(work, 'ownership.ps1'),
      ROOT: empty, STAGE: extracted } });
  assert.deepEqual(readFileSync(installed), previous);
  assert.deepEqual(readFileSync(join(empty, 'app/ORT-LICENSE')), previous);
  install('Check');
  install('Update');
  assert.ok(!existsSync(join(empty, 'app/ORT-LICENSE')));
  assert.equal(readFileSync(join(empty, 'app/UI-README.md'), 'utf8'), 'edited');
  assert.deepEqual(readFileSync(join(empty, 'app/private.txt')), previous);
  assert.deepEqual(readFileSync(join(empty, 'outside.txt')), previous);
  assert.equal(readFileSync(installed, 'utf8'), 'new release');
  install('Check');
  shortcut(join(stage, 'weedout.exe'));
  assert.throws(() => install('Update'));
  assert.throws(() => install('Check'));
  assert.ok(readFileSync(link).length);
  rmSync(link);
  rmSync(installed);
  install('Check');
  writeFileSync(installed, 'unrelated');
  assert.throws(() => install('Check'));
  assert.equal(readFileSync(installed, 'utf8'), 'unrelated');
  rmSync(installed);
  writeFileSync(join(empty, 'Uninstall.exe'), 'unrelated');
  assert.throws(() => install('Check'));
} finally {
  rmSync(work, { recursive: true, force: true });
}
