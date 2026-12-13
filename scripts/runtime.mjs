import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

const [platform, destination] = process.argv.slice(2);
assert.ok(['win32', 'linux'].includes(platform));
const windows = platform === 'win32';
const root = 'onnxruntime-' + (windows ? 'win' : 'linux') + '-x64-1.26.0';
const name = root + (windows ? '.zip' : '.tgz');
const digest = windows
  ? '6ebe99b5564bf4d029b6e93eac9ff423682b6212eade769e9ca3f685eaf500b4'
  : '1254da24fb389cf39dc0ff3451ab48301740ffbfcbaf646849df92f80ee92c57';
const archive = resolve('target/package', name);
mkdirSync('target/package', { recursive: true });
if (!existsSync(archive)) {
  execFileSync('curl', ['-q', '-fsSL', '--proto', '=https', '-o', archive,
    'https://github.com/microsoft/onnxruntime/releases/download/v1.26.0/' + name]);
}
assert.equal(createHash('sha256').update(readFileSync(archive)).digest('hex'), digest,
  'Invalid runtime archive. Remove ' + archive + ' and retry.');

const files = windows ? {
  'lib/onnxruntime.dll': 'onnxruntime.dll',
  'lib/onnxruntime_providers_shared.dll': 'onnxruntime_providers_shared.dll',
} : {
  'lib/libonnxruntime.so.1.26.0': 'libonnxruntime.so',
  'lib/libonnxruntime_providers_shared.so': 'libonnxruntime_providers_shared.so',
};
files.LICENSE = 'ORT-LICENSE';
files['ThirdPartyNotices.txt'] = 'ORT-ThirdPartyNotices.txt';
for (const [entry, output] of Object.entries(files)) {
  const member = root + '/' + entry;
  const bytes = windows && process.platform !== 'win32'
    ? execFileSync('unzip', ['-p', archive, member], { maxBuffer: 64 << 20 })
    : execFileSync('tar', ['-xOf', archive, member], { maxBuffer: 64 << 20 });
  writeFileSync(join(destination, output), bytes, { flag: 'wx' });
}
