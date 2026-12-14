import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

// Inspect an extracted portable distribution, including builds made outside CI.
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
