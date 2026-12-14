import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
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
  if (!p.source) continue;
  const dir = dirname(p.manifest_path);
  const files = readdirSync(dir, { recursive: true, withFileTypes: true })
    .filter(entry => entry.isFile() && /^(licen[cs]e|copying|notice|copyright|unlicense)/i.test(entry.name))
    .map(entry => join(entry.parentPath, entry.name));
  const texts = files.sort().map(read);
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
