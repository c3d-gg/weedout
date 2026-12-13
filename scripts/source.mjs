// Run in an empty checkout before installing dependencies. Include hidden files.
import { isUtf8 } from 'node:buffer';
import { createHash } from 'node:crypto';
import { readdirSync, readFileSync } from 'node:fs';

const expected = new Set(readFileSync('SOURCE.txt', 'utf8').trim().split(/\r?\n/));
const icons = new Map([
  ['apps/desktop/src-tauri/icons/icon.ico', '34749a882f17148bee6a44db8ce7426111d55671f71d49f333aeba2c69f601c5'],
  ['apps/desktop/src-tauri/icons/icon.png', '0a9cf5d3c1a397636fe9054e50f388aeb5256bf3c35a03e69eb93bc1fe2f958d'],
]);

function reject(reason, path) {
  console.error(reason, path);
  process.exitCode = 1;
}

function inspect(dir = '') {
  for (const entry of readdirSync(dir || '.', { withFileTypes: true })) {
    const path = dir + entry.name;
    if (path === '.git') continue;
    if (entry.isDirectory()) {
      inspect(path + '/');
    } else if (!entry.isFile() || !expected.delete(path)) {
      reject('Unexpected file or link', path);
    } else {
      const bytes = readFileSync(path);
      if (icons.has(path)) {
        if (createHash('sha256').update(bytes).digest('hex') !== icons.get(path))
          reject('Changed icon', path);
      } else if (!bytes.length || bytes.includes(0) || !isUtf8(bytes)) {
        reject('Expected nonempty UTF-8 source', path);
      }
    }
  }
}

inspect();
for (const path of expected) reject('Missing file', path);
if (!process.exitCode) console.log('Source inventory matches SOURCE.txt');
