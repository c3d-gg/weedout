import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import {
  copyFileSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, join, resolve } from 'node:path';
import { applicationPayload } from './payload.mjs';
import { debian } from './debian.mjs';
import { windowsSetup } from './windows.mjs';

const windows = process.platform === 'win32';
assert.ok((windows || process.platform === 'linux') && process.arch === 'x64');
const exe = windows ? 'weedout.exe' : 'weedout';
const debug = process.argv.includes('--debug');
const build = ['--locked', '-p', 'weedout', '--features', 'custom-protocol'];
if (!debug) build.push('--release');
const run = (command, args, options) => execFileSync(command, args, { stdio: 'inherit', ...options });
const hash = path => createHash('sha256').update(readFileSync(path)).digest('hex');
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
  if (process.platform === 'linux') debian(payload, version, work, out, debug);
  if (windows) windowsSetup(payload, version, work, out, debug);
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
  run(process.execPath, ['scripts/notices.test.mjs', root, '--fixtures']);

  const env = { ...process.env, HOME: work, XDG_DATA_HOME: join(work, 'data'),
    XDG_CONFIG_HOME: join(work, 'config'), XDG_CACHE_HOME: join(work, 'cache') };
  for (const key of Object.keys(env)) {
    if (/^(ORT_|WEEDOUT_|WEBVIEW2_)/i.test(key)) delete env[key];
  }
  if (windows) {
    run('powershell.exe', ['-NoProfile', '-File', 'apps/desktop/tests/startup.ps1',
      '-Executable', join(root, exe), '-ProfileRoot', work], { env });
  } else {
    run('xvfb-run', ['-a', 'dbus-run-session', '--', '/usr/bin/python3', 'scripts/startup.py', join(root, exe)], { env });
  }
  // The test executable uses the same sibling runtime lookup as the app.
  // It is added only to this disposable install, never to the archive.
  const probe = join(root, basename(installed));
  copyFileSync(installed, probe);
  run(probe, ['--ignored', '--nocapture'], {
    cwd: work, env: { ...env, WEEDOUT_SMOKE_MODEL: model },
  });
  rmSync(root, { recursive: true });
  assert.deepEqual(readdirSync(install), ['unrelated.txt']);
  assert.equal(readFileSync(sentinel, 'utf8'), 'keep');
  const result = join(out, basename(archive));
  copyFileSync(archive, result);
  assert.equal(hash(result), digest);
  writeFileSync(result + '.sha256', digest + '  ' + basename(result) + '\n');
  console.log('Installed smoke passed:', result, digest);
}
