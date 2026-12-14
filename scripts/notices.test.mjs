import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

// Inspect an extracted portable distribution, including builds made outside CI.
const thirdParty = readFileSync(join(process.argv[2], 'THIRD_PARTY.md'), 'utf8').replaceAll('\r\n', '\n');
// SHA-256 of danielgatis/rembg LICENSE.txt at 7fb6683169d588f653281d53c3c258838194c950.
const rembg = thirdParty.match(/^MIT License\n\nCopyright \(c\) 2020 Daniel Gatis\n[\s\S]*?^SOFTWARE\.\n/m);
assert.ok(rembg, 'Missing rembg MIT notice');
assert.equal(createHash('sha256').update(rembg[0]).digest('hex'),
  '90a3215072968fd304669c5389f04f1274a587abdd0507d99dead0f5511f8999', 'Changed rembg MIT notice');

const notices = readFileSync(join(process.argv[2], 'DEPENDENCIES.txt'), 'utf8');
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
