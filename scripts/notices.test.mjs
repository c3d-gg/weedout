import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { cpSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

// Inspect an extracted application payload, including builds made outside CI.
const read = path => readFileSync(path, 'utf8').replaceAll('\r\n', '\n');
const inputsOnly = process.argv[2] === '--inputs';
const root = inputsOnly ? '.' : process.argv[2];
const thirdParty = read(join(root, 'THIRD_PARTY.md'));
// SHA-256 of danielgatis/rembg LICENSE.txt at 7fb6683169d588f653281d53c3c258838194c950.
const rembg = thirdParty.match(/^MIT License\n\nCopyright \(c\) 2020 Daniel Gatis\n[\s\S]*?^SOFTWARE\.\n/m);
assert.ok(rembg, 'Missing rembg MIT notice');
assert.equal(createHash('sha256').update(rembg[0]).digest('hex'),
  '90a3215072968fd304669c5389f04f1274a587abdd0507d99dead0f5511f8999', 'Changed rembg MIT notice');

// Both packages include the same SDK blocks. Compare to the reviewed NuGet texts.
for (const name of ['LICENSE', 'NOTICE']) {
  const sdk = 'Microsoft.Web.WebView2 1.0.3800.47 ' + name + '.txt';
  const original = read('corrections/v0.1.0/webview2-' + name.toLowerCase() + '.txt');
  assert.ok(thirdParty.includes('#### ' + sdk + '\n\n```text\n' + original.trimEnd() + '\n```'),
    'Restore complete ' + sdk + ' in THIRD_PARTY.md');
}

function reviewed(label, text, digest) {
  assert.equal(createHash('sha256').update(text).digest('hex'), digest,
    'Review ' + label + ' against docs/release/audit.md before updating SHA-256');
}

// Include supplemental credits, versioned source links, checksums and patch directions.
const chapters = thirdParty.split(/(?=^## )/m);
for (const [heading, digest] of [
  ['rembg', '23f11c9b2654bf82dd9ab6cba6b2454714e7241ba5312e66e7fe2332be5cfc8b'],
  ['Dependency review', 'c0008fad73d1dc37fda36ca75218c8d6925f499be466499bd91ea1b2bf3e90c9'],
  ['Model downloads', 'dd72f2c2f840e6f48f28dcb6309aeea654b6d1d4585c4994a3ff282895bde629'],
  ['CPU runtime', '6836da867fd6a235a16aca822db61cdc873338ec4b922c8b6aefd6b89811965e'],
  ['Eigen source for ONNX Runtime 1.26.0', '702179b45f2fcee268a6229bfcaf0c3a5a4f04cb28cb0ba9403af8aaafbbf723'],
  ['Optional Windows x64 acceleration', '76d8f62a121ebe55e90bbb058ac487d7e092ad9d4ae8003fa5b23c6d2e046ee5'],
]) {
  reviewed(heading + ' in THIRD_PARTY.md',
    chapters.filter(text => text.startsWith('## ' + heading + '\n')).join(''), digest);
}

// Include checksums and build dependencies. A desktop version bump alone is harmless.
reviewed('Cargo.lock', read('Cargo.lock').replace(/^name = "weedout"\nversion = ".*"$/m, 'name = "weedout"'),
  '2b5106eb926a97756806a20b64eccfd8fa0a0907d277d481bd29319089e337fc');
reviewed('pnpm-lock.yaml', read('pnpm-lock.yaml'),
  '76508aaff970ad991e5dae4f9b6e6b9411c4d399d72450850f7b2fbb34f2d1ec');

const manifest = 'crates/acceleration/src/cuda.json';
reviewed(manifest, read(manifest),
  'd963922e7f7e8dd0d080e442e736c62ea248c381f977d5e3f1d9f5b356e594e0');

if (inputsOnly) process.exit(0);

reviewed('PyMatting-LICENSE', read(join(root, 'PyMatting-LICENSE')),
  'acca3b10e49ac3c54d1ca801d15aa6912040d77097b0b8bafb89d4edb9bf9a87');
reviewed('LICENSE.shadcn-svelte.md', read(join(root, 'LICENSE.shadcn-svelte.md')),
  '230594c9dedb06fb0759381a520b449c1b47b0f63b95fc88ef9d7e851e2540a9');
reviewed('UI-README.md', read(join(root, 'UI-README.md')),
  'a37486884762caa6d7333403b5db67c1b5088ab424f827b86068bad69e7ff0be');

// Complete v1.26.0 CPU archive notices, normalized to LF on both targets.
reviewed('ORT-LICENSE', read(join(root, 'ORT-LICENSE')),
  '2f07c72751aed99790b8a4869cf2311df85a860b22ded05fa22803587a48922c');
reviewed('ORT-ThirdPartyNotices.txt', read(join(root, 'ORT-ThirdPartyNotices.txt')),
  '0e07b95f3a8d6230037707c5c4a2b554d12c4cb67369669ac255635528ffcee2');

const notices = read(join(root, 'DEPENDENCIES.txt'));
// Keep version examples independent of the lockfile so upgrades prompt review
// of the packaged credits and corresponding source links.
for (const credit of ['Svelte Contributors', 'Hunter Johnston', 'Tailwind Labs, Inc.',
  'Mozilla Public License Version 2.0', 'https://crates.io/api/v1/crates/selectors/0.41.0/download',
  'Mathijs van de Nes', 'UNICODE, INC. LICENSE AGREEMENT - DATA FILES AND SOFTWARE',
  'UNICODE LICENSE', 'brotli 9.1.5']) {
  assert.ok(notices.includes(credit), 'Missing dependency credit or source: ' + credit);
}
assert.doesNotMatch(notices, /[A-Z]:[\\/]Users[\\/]|\/home\/[^/]+\/\.cargo/i);

const sections = notices.split('\n\n----\n\n');
function checkHeader(crate, version, path, credits) {
  const matches = sections.filter(text => text.startsWith(crate + ' '));
  assert.equal(matches.length, 1, 'Expected one version of ' + crate);
  const section = matches[0];
  assert.ok(section.startsWith(crate + ' ' + version + ' ('), 'Review version of ' + crate);
  for (const credit of [path, ...credits]) {
    assert.ok((section + '\n').includes(credit), 'Missing ' + crate + ' notice text: ' + credit);
  }
}

checkHeader('futures-channel', '0.3.34', 'src/mpsc/queue.rs', [
  '2010-2011 Dmitry Vyukov', 'Redistributions in binary form',
  'THIS SOFTWARE IS PROVIDED BY DMITRY VYUKOV', 'policies, either expressed or implied, of Dmitry Vyukov.',
]);

checkHeader('image', '0.25.10', 'src/codecs/jpeg/transform.rs', [
  'Rust translation of jfdctint.c', '1991-2014, Thomas G. Lane, Guido Vollbeding.',
  'assumed by the product vendor.',
  '\nthis software is based in part on the work of the Independent JPEG Group.\n',
]);

checkHeader('tao', '0.38.0', 'src/keyboard.rs', [
  'variant names within `Key` and `KeyCode` and their documentation are modified',
  'UI Events KeyboardEvent key Values', 'https://www.w3.org/TR/2017/CR-uievents-key-20170601/',
  'UI Events KeyboardEvent code Values', 'https://www.w3.org/TR/2017/CR-uievents-code-20170601/',
  'Copyright © 2017 W3C®', 'Permission to copy, modify, and distribute this work',
  'Copyright © 2021 World Wide Web Consortium', 'END OF W3C SHORT NOTICE',
]);

const target = notices.match(/^Rust dependencies \((.+)\)$/m)?.[1];
if (target === 'x86_64-unknown-linux-gnu') {
  checkHeader('memoffset', '0.9.1', 'src/raw_field.rs', [
    'Copyright (c) 2020 Gilad Naaman, Ralf Jung', '// Permission is hereby granted, free of charge',
    '// THE SOFTWARE IS PROVIDED "AS IS"', '// SOFTWARE.',
  ]);
} else {
  assert.equal(target, 'x86_64-pc-windows-msvc');
  assert.ok(!sections.some(text => text.startsWith('memoffset ')), 'Review Windows memoffset notice');
}

// Compared to the v0.1.1 audit, both reports drop zip and zlib-rs after #61.
for (const section of sections.slice(3)) {
  const [heading, url] = section.split('\n', 2);
  const [name, version] = heading.split(' ');
  assert.equal(url, 'https://crates.io/api/v1/crates/' + name + '/' + version + '/download',
    'Review DEPENDENCIES.txt source for ' + heading);
}
reviewed('DEPENDENCIES.txt credits and versions for ' + target, notices, target === 'x86_64-pc-windows-msvc'
  ? '4fed37bd2d17781973340bac3c4742dfa1fdf7376584fddf4a93340d12ec7965'
  : '64dac60a6fed91a482acdcf91b09e5804174b6bc7ea292cc1fa5fdf0e014be98');

const windows = target === 'x86_64-pc-windows-msvc';
const expected = new Set([windows ? 'weedout.exe' : 'weedout', 'DEPENDENCIES.txt', 'LICENSE', 'THIRD_PARTY.md', 'PACKAGING.md',
  'LICENSE.shadcn-svelte.md', 'UI-README.md', 'PyMatting-LICENSE', 'ORT-LICENSE', 'ORT-ThirdPartyNotices.txt',
  ...(windows ? ['onnxruntime.dll', 'onnxruntime_providers_shared.dll']
    : ['libonnxruntime.so', 'libonnxruntime_providers_shared.so'])]);
const options = process.argv.slice(3).filter(arg => arg !== '--fixtures');
const common = options[0] === '--common';
const format = options.length ? options[1] : windows ? 'zip' : 'tar.gz';
if (common) {
  assert.deepEqual(options, ['--common']);
} else {
  if (options.length) assert.deepEqual(options, ['--format', format]);
  assert.ok((windows ? ['zip', 'setup'] : ['tar.gz', 'deb']).includes(format), 'Invalid package format');
  expected.add('PACKAGE_FORMAT');
  assert.equal(readFileSync(join(root, 'PACKAGE_FORMAT'), 'utf8'), format + '\n', 'Incorrect package marker');
}
for (const entry of readdirSync(root, { withFileTypes: true })) {
  assert.ok(entry.isFile() && expected.delete(entry.name),
    'Unexpected portable file or directory. Remove ' + entry.name);
}
assert.equal(expected.size, 0, 'Missing portable files: ' + [...expected].join(', '));

if (process.argv.includes('--fixtures')) {
  const dir = mkdtempSync(join(tmpdir(), 'weedout notices '));
  function reject(file, change, reason) {
    const path = join(dir, file);
    const original = change && readFileSync(path, 'utf8');
    const changed = change ? change(original) : 'unexpected payload';
    assert.notEqual(changed, original, 'Update fixture for ' + file);
    writeFileSync(path, changed);
    const result = spawnSync(process.execPath, [process.argv[1], dir, ...options], { encoding: 'utf8' });
    assert.equal(result.status, 1, 'Expected rejection of changed ' + file + ' ' + reason);
    assert.match(result.stderr, reason);
    if (change) writeFileSync(path, original);
    else rmSync(path);
  }

  try {
    cpSync(root, dir, { recursive: true });
    if (!common) reject('PACKAGE_FORMAT', () => 'unknown\n', /Incorrect package marker/);
    reject('THIRD_PARTY.md', text => text.replace('ZhengPeng published', ''), /Review Model downloads/);
    reject('THIRD_PARTY.md', text => text.replace('ad6f5853fba0ca0d', 'ad6f5853fba0ca0e'),
      /Review Optional Windows x64 acceleration/);
    reject('THIRD_PARTY.md', text => text.replace('Do Not Translate or Localize', ''), /WebView2.*NOTICE/);
    reject('ORT-ThirdPartyNotices.txt', text => text.slice(0, -50), /Review ORT-ThirdPartyNotices/);
    reject('DEPENDENCIES.txt', text => text.replace('/option-ext/0.2.0/download', '/option-ext/0.1.0/download'),
      /Review DEPENDENCIES.txt/);
    reject('THIRD_PARTY.md', text => text.replace('/v1.26.0/cmake/patches/', '/main/cmake/patches/'),
      /Review Eigen source/);
    reject('THIRD_PARTY.md', text => text.replace('/download/v0.1.2/eigen-', '/download/v0.1.3/eigen-'),
      /Review Eigen source/);
    reject('THIRD_PARTY.md', text => text.replace('2020 Daniel Gatis', ''), /Missing rembg MIT/);
    reject('THIRD_PARTY.md', text => text.replace('Copyright (C) Microsoft Corporation.', ''), /WebView2.*LICENSE/);
    reject('ORT-LICENSE', text => text.slice(0, -50), /Review ORT-LICENSE/);
    reject('DEPENDENCIES.txt', text => text.replace('Svelte Contributors', ''), /Missing dependency credit/);
    reject('DEPENDENCIES.txt', text => text.replace('option-ext 0.2.0', 'option-ext 0.2.1')
      .replace('/option-ext/0.2.0/', '/option-ext/0.2.1/'), /Review DEPENDENCIES.txt credits and versions/);
    reject(windows ? 'cudnn64_9.dll' : 'libcudnn.so.9', null, /Unexpected portable file.*cudnn/);
    reject('lite.onnx', null, /Unexpected portable file.*lite.onnx/);
    reject('PyMatting-LICENSE', text => text.slice(0, -50), /Review PyMatting-LICENSE/);
    reject('THIRD_PARTY.md', text => text.replace('/7fb6683169d588f653281d53c3c258838194c950/', '/main/'),
      /Review rembg/);

    // Run the source check in isolation so no checkout files are mutated.
    for (const file of ['Cargo.lock', 'pnpm-lock.yaml', manifest,
      'corrections/v0.1.0/webview2-license.txt', 'corrections/v0.1.0/webview2-notice.txt']) {
      cpSync(file, join(dir, file));
    }
    writeFileSync(join(dir, manifest), read(manifest).replace('72972ebdcf504d69', '72972ebdcf504d68'));
    const result = spawnSync(process.execPath, [process.argv[1], '--inputs'], { cwd: dir, encoding: 'utf8' });
    assert.equal(result.status, 1, 'Expected rejection of changed NVIDIA wheel digest');
    assert.match(result.stderr, /Review crates\/acceleration\/src\/cuda.json/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
