// CI checks the entire checkout. --tracked checks working copies of indexed files.
import { isUtf8 } from 'node:buffer';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readdirSync, readFileSync } from 'node:fs';

const expected = new Set(readFileSync('SOURCE.txt', 'utf8').trim().split(/\r?\n/));
const assets = new Map([
  ['site/share.jpg', 'fec49011dac96e4699fcb5d87e0c13c1bacf9de2a46595ee7f12eae1e35c1c1a'],
  ['site/panda.webp', 'e7f6f1842431031f310253619ee94815dcdd5920453c70419d4da18024d52e25'],
  ['site/cutout.webp', '4eef497406a589dce02c955cee27c0342669be872357c7b0e81be11f63c6ab93'],
  ['.github/readme/editor.webp', '683e11a8e9ce01fde35f1c4ddef154d1ac71f1dd30b57d13211500d0187959bc'],
  ['apps/desktop/src-tauri/icons/icon.ico', '34749a882f17148bee6a44db8ce7426111d55671f71d49f333aeba2c69f601c5'],
  ['apps/desktop/src-tauri/icons/icon.png', '0a9cf5d3c1a397636fe9054e50f388aeb5256bf3c35a03e69eb93bc1fe2f958d'],
]);

const tracked = process.argv[2] === '--tracked';
if (process.argv.length !== (tracked ? 3 : 2)) throw new Error('Usage: node scripts/source.mjs [--tracked]');
const included = new Set();
if (tracked) {
  const files = execFileSync('git', ['ls-files', '-z'], { encoding: 'utf8' });
  for (const file of files.split('\0').filter(Boolean)) {
    if (!expected.has(file)) reject('Unexpected tracked file', file);
    included.add(file);
    for (let i = file.indexOf('/'); i !== -1; i = file.indexOf('/', i + 1))
      included.add(file.slice(0, i));
  }
}

function reject(reason, path) {
  console.error(reason, path);
  process.exitCode = 1;
}

function inspect(dir = '') {
  for (const entry of readdirSync(dir || '.', { withFileTypes: true })) {
    const path = dir + entry.name;
    if (path === '.git' || (tracked && !included.has(path))) continue;
    if (entry.isDirectory()) {
      inspect(path + '/');
    } else if (!entry.isFile() || !expected.delete(path)) {
      reject('Unexpected file or link', path);
    } else {
      const bytes = readFileSync(path);
      if (assets.has(path)) {
        if (createHash('sha256').update(bytes).digest('hex') !== assets.get(path))
          reject('Changed asset', path);
      } else if (!bytes.length || bytes.includes(0) || !isUtf8(bytes)) {
        reject('Expected nonempty UTF-8 source', path);
      }
    }
  }
}

inspect();
for (const path of expected) reject('Missing file', path);

// Earlier recipients must be able to reach and verify the historical notices
// from a source checkout, even after the original downloads are retired.
const corrections = 'corrections/v0.1.0/';
const readme = readFileSync('README.md', 'utf8');
for (const platform of ['windows', 'ubuntu']) {
  const path = corrections + platform + '.md';
  if (!readme.includes('](' + path + ')')) reject('Missing download guidance', path);
}
const files = readdirSync(corrections).filter(name =>
  name !== 'SHA256SUMS' && (!tracked || included.has(corrections + name)));
const manifest = readFileSync(corrections + 'SHA256SUMS', 'utf8').trim().split('\n');
for (const name of files) {
  const digest = createHash('sha256').update(readFileSync(corrections + name)).digest('hex');
  if (!manifest.includes(digest + '  ' + name)) reject('Missing or stale correction checksum', name);
}
if (manifest.length !== files.length) reject('Unexpected checksum count', corrections);
if (!process.exitCode) console.log(tracked ? 'Tracked files match SOURCE.txt' : 'Source inventory matches SOURCE.txt');
