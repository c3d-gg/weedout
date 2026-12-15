import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const root = process.argv[2];
const version = readFileSync('apps/desktop/src-tauri/Cargo.toml', 'utf8').match(/^version = "(.+)"/m)[1];
assert.match(version, /^\d+\.\d+\.\d+$/);
const platform = process.argv[3];
assert.ok([undefined, 'Windows', 'Linux'].includes(platform));
const names = ['windows-x64.zip', 'windows-x64-setup.exe', 'ubuntu-amd64.tar.gz', 'ubuntu-amd64.deb']
  .filter(suffix => !platform || suffix.startsWith(platform === 'Windows' ? 'windows-' : 'ubuntu-'))
  .map(suffix => 'Weedout-' + version + '-' + suffix);
const expected = names.flatMap(name => [name, name + '.sha256']).sort();
const files = readdirSync(root, { withFileTypes: true });
assert.deepEqual(files.map(file => file.name).sort(), expected, 'Unexpected release files');
assert.ok(files.every(file => file.isFile()), 'Only regular files may ship');

for (const name of expected) {
  const bytes = readFileSync(join(root, name));
  assert.ok(bytes.length, 'Empty package: ' + name);
  const line = createHash('sha256').update(bytes).digest('hex') + '  ' + name;
  if (names.includes(name)) {
    assert.equal(readFileSync(join(root, name + '.sha256'), 'utf8'), line + '\n', 'Invalid SHA-256 for ' + name);
  }
  console.log(line);
}
