import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

const [platform, destination] = process.argv.slice(2);
assert.ok(['win32', 'linux'].includes(platform));
const target = platform === 'win32' ? 'x86_64-pc-windows-msvc' : 'x86_64-unknown-linux-gnu';
const read = path => readFileSync(path, 'utf8').trim();
const cargo = args => execFileSync('cargo', [...args, '--locked', '--features', 'custom-protocol'],
  { encoding: 'utf8', maxBuffer: 64 << 20 });
// Proc macros can bring in host-only dependencies during a cross-target audit.
const host = execFileSync('rustc', ['-vV'], { encoding: 'utf8' }).match(/^host: (\S+)/m)[1];
const { packages } = JSON.parse(cargo(['metadata', '--format-version', '1',
  '--filter-platform', target, '--filter-platform', host]));
const tree = cargo(['tree', '-p', 'weedout', '--target', target, '--edges', 'normal', '--prefix', 'none']);
const crates = new Map(packages.map(p => [p.name + ' v' + p.version, p]));
const selected = new Set(tree.trim().split(/\r?\n/).map(line => line.split(' ').slice(0, 2).join(' ')));

// These published crates omit the root license. See THIRD_PARTY.md for revisions.
// Pin supplements and license donors to reviewed versions. Recheck the published
// files and license terms before updating either side of a match.
const supplements = new Map([
  ['alloc-stdlib v0.3.0', 'rust-alloc-no-stdlib'],
  ['dlopen2 v0.8.2', 'dlopen2'],
  ['dlopen2_derive v0.4.3', 'dlopen2'],
  ['webview2-com v0.39.1', 'webview2-rs'],
  ['webview2-com-sys v0.39.1', 'webview2-rs'],
  ['webview2-com-macros v0.8.1', 'webview2-rs'],
]);
// Reviewed opening comments. Pin the entire source file before taking a line range.
const reviewedHeaders = {
  'tao': {
    version: '0.38.0', path: 'src/keyboard.rs', lines: 74,
    digest: '15d617134e6bf5baf499c7e68bb29d5c268649ade44976bc3a22cb50580fc584',
  },
  'image': {
    version: '0.25.10', path: 'src/codecs/jpeg/transform.rs', lines: 52,
    digest: '65490ae7ce990dda33044b4c52afc1bdcfa836b474a1b6a06c611af6e53a70db',
    acknowledgement: 'this software is based in part on the work of the Independent JPEG Group.',
  },
  'futures-channel': {
    version: '0.3.34', path: 'src/mpsc/queue.rs', lines: 26,
    digest: '22034085dc22050b708a37854e215fc7cbb16d65edc60370cb5d8f4b7faca18e',
  },
  'memoffset': {
    version: '0.9.1', path: 'src/raw_field.rs', lines: 19, platform: 'linux',
    digest: '95a17510c77b11ecb68b170f724ca1c71517ff1476024bcba48c70ca712c21cc',
  },
};
const headers = new Map();
for (const [name, header] of Object.entries(reviewedHeaders)) {
  const key = name + ' v' + header.version;
  const required = !header.platform || header.platform === platform;
  const versions = [...selected].filter(entry => entry.startsWith(name + ' v'));
  assert.deepEqual(versions, required ? [key] : [],
    'Review inline notices after dependency change: ' + name);
  if (required) headers.set(key, header);
}
const sections = [
  read('apps/desktop/dist/.vite/license.md'),
  'Tailwind CSS\n' + read('apps/desktop/node_modules/tailwindcss/LICENSE'),
  'Rust dependencies (' + target + ')\n' +
  'Available source for each unmodified crate, including MPL-2.0 covered files, is linked below.\n' +
  'The normal dependency graph can include components optimized out of the executable.',
];
for (const key of [...selected].sort()) {
  const p = crates.get(key);
  assert.ok(p, 'Unknown Cargo package ' + key);
  if (headers.has(key)) assert.equal(p.source, 'registry+https://github.com/rust-lang/crates.io-index');
  if (!p.source) continue;
  const dir = dirname(p.manifest_path);
  const files = readdirSync(dir, { recursive: true, withFileTypes: true })
    .filter(entry => entry.isFile() && /^(licen[cs]e|copying|notice|copyright|unlicense)/i.test(entry.name))
    .map(entry => join(entry.parentPath, entry.name));
  const texts = files.sort().map(read);
  if (headers.has(key)) {
    const { path, lines, digest, acknowledgement } = headers.get(key);
    const source = readFileSync(join(dir, path));
    assert.equal(createHash('sha256').update(source).digest('hex'), digest,
      'Review changed notice source: ' + key + ' ' + path);
    texts.push(path + '\n' + source.toString('utf8').split(/\r?\n/, lines).join('\n'));
    if (acknowledgement) texts.push(acknowledgement);
  }
  if (supplements.has(key)) texts.push(read('scripts/licenses/' + supplements.get(key) + '.txt'));
  // Reuse the complete standard license text shipped by another locked crate.
  if (key === 'selectors v0.41.0' || key === 'clipboard-win v5.5.0') {
    const donor = crates.get(key.startsWith('selectors ') ? 'cssparser v0.38.0' : 'error-code v3.4.0');
    assert.equal(donor.license, p.license);
    texts.push(read(join(dirname(donor.manifest_path), 'LICENSE')));
  }
  assert.ok(texts.some(text => text.length > 300), 'Review missing license for ' + key);
  sections.push(p.name + ' ' + p.version + ' (' + p.license + ')\n' +
    'https://crates.io/api/v1/crates/' + p.name + '/' + p.version + '/download\n\n' + texts.join('\n\n'));
}
writeFileSync(join(destination, 'DEPENDENCIES.txt'), sections.join('\n\n----\n\n') + '\n', { flag: 'wx' });
