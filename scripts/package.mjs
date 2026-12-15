import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import {
  copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, join, resolve } from 'node:path';
import { applicationPayload, hash, verifiedPackage } from './payload.mjs';
import { debian } from './debian.mjs';
import { windowsSetup } from './windows.mjs';

const windows = process.platform === 'win32';
assert.ok((windows || process.platform === 'linux') && process.arch === 'x64');
const exe = windows ? 'weedout.exe' : 'weedout';
const debug = process.argv.includes('--debug');
const rehearse = process.argv.includes('--rehearse-install');
if (rehearse) {
  assert.ok(!debug && process.env.GITHUB_ACTIONS === 'true' && process.env.RUNNER_ENVIRONMENT === 'github-hosted',
    'Requires a disposable GitHub-hosted runner');
}
const build = ['--locked', '-p', 'weedout', '--features', 'custom-protocol'];
if (!debug) build.push('--release');
const run = (command, args, options) => execFileSync(command, args, { stdio: 'inherit', ...options });
const docs = {
  LICENSE: 'LICENSE',
  'THIRD_PARTY.md': 'THIRD_PARTY.md',
  'PACKAGING.md': 'docs/installation.md',
  'LICENSE.shadcn-svelte.md': 'packages/ui/LICENSE.shadcn-svelte.md',
  'UI-README.md': 'packages/ui/README.md',
};
for (const file of Object.values(docs)) assert.ok(readFileSync(file).length, file);
const version = readFileSync('apps/desktop/src-tauri/Cargo.toml', 'utf8').match(/^version = "(.+)"/m)[1];
const markdown = readFileSync('docs/release/notes.md', 'utf8');
const notes = markdown.split(/\r?\n/);
assert.equal(notes[0], '# Weedout ' + version, 'Review release notes for ' + version);
for (const heading of ['Installation', 'Tested behavior', 'Known limitations']) {
  assert.ok(notes.includes('## ' + heading), 'Missing release notes section: ' + heading);
}
const project = 'https://github.com/c3d-gg/weedout/blob/v';
const links = Array.from(markdown.matchAll(/(?<!!)\[[^\]\r\n]+\]\(([^)\s]+)\)/g), match => match[1]);
// The preserved source belongs to the runtime, independently of the desktop tag.
const eigen = readFileSync('THIRD_PARTY.md', 'utf8').match(/\[preserved source ZIP\]\(([^)\s]+)\)/)?.[1];
assert.ok(eigen && links.includes(eigen), 'Missing preserved Eigen source link');
for (const file of ['docs/installation.md', 'docs/release/audit.md']) {
  assert.ok(links.includes(project + version + '/' + file), 'Missing release notes link: ' + file);
}
for (const [, tag] of markdown.matchAll(/github\.com\/c3d-gg\/weedout\/blob\/(v[^/\s)]+)/gi)) {
  assert.equal(tag, 'v' + version, 'Stale release notes tag. Expected v' + version);
}
const name = 'Weedout-' + version + (windows ? '-windows-x64' : '-ubuntu-amd64') + (debug ? '-debug' : '');
const out = resolve('target/package');
mkdirSync(out, { recursive: true });
const model = join(out, 'lite.onnx');
const packages = rehearse ? join(out, 'candidate') : out;
if (rehearse) mkdirSync(packages);
copyFileSync('crates/setup/BiRefNet-LICENSE.txt', model + '.LICENSE.txt');
if (process.argv.includes('--fetch-model')) {
  console.log('BiRefNet Lite · ZhengPeng v1 · MIT weights · rembg on GitHub. Review training data separately. See THIRD_PARTY.md#model-downloads.');
  run('curl', ['-q', '-fsSL', '--proto', '=https', '-o', model,
    'https://github.com/danielgatis/rembg/releases/download/v0.0.0/BiRefNet-general-bb_swin_v1_tiny-epoch_232.onnx']);
}
assert.equal(hash(model), '5600024376f572a557870a5eb0afb1e5961636bef4e1e22132025467d0f03333',
  'Invalid smoke model. Retry with --fetch-model.');
const work = mkdtempSync(join(tmpdir(), 'weedout package '));
const stage = join(work, 'common');

try {
  // Read the actual paths from Cargo, including when CARGO_TARGET_DIR is set.
  const output = execFileSync('cargo', ['build', ...build, '--bin', 'weedout',
    '--test', 'installed', '--message-format=json-render-diagnostics'], {
    encoding: 'utf8', maxBuffer: 32 << 20, stdio: ['ignore', 'pipe', 'inherit'],
  });
  const artifacts = output.trim().split('\n').map(line => JSON.parse(line)).filter(a => a.executable);
  const binary = target => artifacts.find(a => a.target.name === target).executable;
  mkdirSync(stage, { recursive: true });
  for (const [file, source] of Object.entries(docs)) copyFileSync(source, join(stage, file));
  const notice = readFileSync('crates/editing/src/edges.rs', 'utf8')
    .split(/\r?\n\r?\n/)[0].replace(/^\/\/! ?/gm, '');
  assert.match(notice, /Copyright .*PyMatting[\s\S]+SOFTWARE\.$/);
  writeFileSync(join(stage, 'PyMatting-LICENSE'), notice + '\n');
  copyFileSync(binary('weedout'), join(stage, exe));
  run(process.execPath, ['scripts/notices.mjs', process.platform, stage]);
  run(process.execPath, ['scripts/runtime.mjs', process.platform, stage]);
  run(process.execPath, ['scripts/notices.test.mjs', stage, '--common']);
  const payload = applicationPayload(stage, process.platform);
  portable(payload, binary('installed'));
  if (process.platform === 'linux') debian(payload, version, work, packages, debug);
  if (windows) windowsSetup(payload, version, work, packages, debug);
  const extracted = windows ? join(work, 'extracted/$PLUGINSDIR/stage/app') : join(work, 'deb-extracted/usr/lib/weedout');
  run(process.execPath, ['scripts/notices.test.mjs', extracted, '--format', windows ? 'setup' : 'deb', '--fixtures']);
  if (rehearse) lifecycle(payload, binary('installed'));
} finally {
  rmSync(work, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 });
}

function portable(payload, installed) {
  const format = windows ? 'zip' : 'tar.gz';
  const archive = join(work, name + '.' + format);
  const source = join(work, 'portable');
  const install = join(work, 'install');
  const root = join(install, name);
  const sentinel = join(install, 'unrelated.txt');
  mkdirSync(source);
  payload.copyTo(join(source, name), format);
  run('tar', [windows ? '-acf' : '-czf', archive, '-C', source, name]);
  const digest = hash(archive);

  mkdirSync(install);
  writeFileSync(sentinel, 'keep');
  run('tar', ['-xf', archive, '-C', install]);
  assert.deepEqual(readdirSync(install).sort(), [name, 'unrelated.txt'].sort());
  payload.verify(root, format);
  run(process.execPath, ['scripts/notices.test.mjs', root, '--format', format, '--fixtures']);

  const profile = smoke(root, format, installed);
  smoke(root, format, installed, profile);
  rmSync(root, { recursive: true });
  assert.deepEqual(readdirSync(install), ['unrelated.txt']);
  assert.equal(readFileSync(sentinel, 'utf8'), 'keep');
  verifiedPackage(archive, packages, digest);
}

function smoke(root, format, installed, previous) {
  const reopen = !!previous;
  const profile = previous ?? mkdtempSync(join(work, 'profile-'));
  const env = { ...process.env, HOME: profile, XDG_DATA_HOME: join(profile, 'data'),
    XDG_CONFIG_HOME: join(profile, 'config'), XDG_CACHE_HOME: join(profile, 'cache') };
  for (const key of Object.keys(env)) {
    if (/^(ORT_|WEEDOUT_|WEBVIEW2_)/i.test(key)) delete env[key];
  }
  Object.assign(env, {
    WEEDOUT_LIBRARY_DIR: join(profile, 'library'), WEEDOUT_MODEL_DIR: join(profile, 'models'),
    WEEDOUT_CUDA_DIR: join(profile, 'cuda'), WEEDOUT_WINDOW_DIR: join(profile, 'settings'),
    WEBVIEW2_USER_DATA_FOLDER: join(profile, 'webview'),
  });
  if (reopen) env.WEEDOUT_SMOKE_REOPEN = '1';
  else {
    mkdirSync(env.WEEDOUT_LIBRARY_DIR);
    mkdirSync(env.WEEDOUT_MODEL_DIR);
    const lite = join(env.WEEDOUT_MODEL_DIR, 'birefnet-general-lite.onnx');
    copyFileSync(model, lite);
    copyFileSync(model + '.LICENSE.txt', lite + '.LICENSE.txt');
  }
  // Keep the OS-owned directory read-only. Probe a copy of the verified installed files.
  const copy = mkdtempSync(join(work, 'probe-'));
  for (const file of readdirSync(root)) copyFileSync(join(root, file), join(copy, file));
  const probe = join(copy, basename(installed));
  copyFileSync(installed, probe);
  run(probe, ['--ignored', '--nocapture'], {
    cwd: work, env: { ...env, WEEDOUT_SMOKE_FORMAT: format, WEEDOUT_SMOKE_PROFILE: profile },
  });
  if (windows) {
    run('powershell.exe', ['-NoProfile', '-File', 'apps/desktop/tests/startup.ps1',
      '-Executable', format === 'setup' ? join(process.env.APPDATA, 'Microsoft/Windows/Start Menu/Programs/Weedout.lnk') : join(root, exe),
      '-ProfileRoot', profile, '-ReuseProfile'], { env });
    if (rehearse && !reopen) {
      run(process.execPath, ['tests/window.mjs', join(root, exe)], { cwd: 'apps/desktop', env });
    }
  } else {
    run('xvfb-run', ['-a', 'dbus-run-session', '--', '/usr/bin/python3', 'scripts/startup.py',
      format === 'deb' ? '/usr/share/applications/gg.c3d.weedout.desktop' : join(root, exe)], { env, timeout: 90000 });
  }
  return profile;
}

function lifecycle(payload, installed) {
  const format = windows ? 'setup' : 'deb';
  const installer = join(packages, name + (windows ? '-setup.exe' : '.deb'));
  const root = windows ? join(process.env.LOCALAPPDATA, 'Programs/Weedout/app') : '/usr/lib/weedout';
  const digest = hash(installer);
  const setup = action => run('powershell.exe', ['-NoProfile', '-File', 'scripts/setup.ps1',
    action, installer, version], { timeout: 120000 });
  const desktop = '/usr/share/applications/gg.c3d.weedout.desktop';
  const icon = '/usr/share/icons/hicolor/512x512/apps/gg.c3d.weedout.png';
  function install(action = 'Install') {
    assert.equal(hash(installer), digest);
    assert.equal(readFileSync(installer + '.sha256', 'utf8'), digest + '  ' + basename(installer) + '\n');
    if (windows) setup(action);
    else {
      run('sudo', ['apt-get', 'install', '-y', installer]);
      assert.equal(execFileSync('dpkg-query', ['-W', '-f=${Status} ${Version} ${Architecture}', 'weedout'],
        { encoding: 'utf8' }), 'install ok installed ' + version + ' amd64');
      for (const file of [desktop, icon]) assert.equal(hash(file), hash(join(work, 'deb-extracted', file)));
      run('desktop-file-validate', [desktop]);
    }
    payload.verify(root, format);
  }
  function remove() {
    if (windows) setup('Remove');
    else {
      run('sudo', ['apt-get', 'remove', '-y', 'weedout']);
      for (const file of [desktop, icon]) assert.ok(!existsSync(file), file);
    }
    assert.ok(!existsSync(root), root);
  }
  assert.ok(!existsSync(root));
  if (windows) setup('Cancel');
  else {
    assert.ok(!existsSync(desktop) && !existsSync(icon));
    assert.notEqual(spawnSync('dpkg-query', ['-W', 'weedout']).status, 0);
  }
  install();
  const profile = smoke(root, format, installed);
  writeFileSync(join(profile, 'unrelated.txt'), 'keep');
  // WebView caches can change after exit. Check the preference through the live UI.
  const snapshot = () => ['result.png', 'unrelated.txt', ...['models', 'library'].flatMap(dir =>
    readdirSync(join(profile, dir), { recursive: true, withFileTypes: true })
      .filter(entry => entry.isFile()).map(entry => join(entry.parentPath, entry.name)))]
    .sort().map(file => [file, hash(resolve(profile, file))]);
  const saved = snapshot();
  if (windows) {
    install('Repair');
    assert.deepEqual(snapshot(), saved);
    smoke(root, format, installed, profile);
    setup('Conflict');
    payload.verify(root, format);
    assert.deepEqual(snapshot(), saved);
  }
  remove();
  assert.deepEqual(snapshot(), saved);
  install();
  assert.deepEqual(snapshot(), saved);
  smoke(root, format, installed, profile);
  remove();
  console.log('Installation, removal and same-build reinstall passed:', installer, digest);
}
