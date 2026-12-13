import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';

mkdirSync('target', { recursive: true });
const cwd = mkdtempSync('target/boundaries-');
function put(file, code) {
  mkdirSync(join(cwd, dirname(file)), { recursive: true });
  writeFileSync(join(cwd, file), code);
}
function check(expected) {
  const result = spawnSync(process.execPath, [resolve('scripts/boundaries.mjs')], { cwd, encoding: 'utf8' });
  const log = result.stdout + result.stderr;
  assert.equal(result.status, expected ? 1 : 0, log);
  for (const pattern of expected ?? []) assert.match(log, pattern);
  if (!expected) console.log(log.trim());
}

try {
  put('packages/photo/index.ts', "export { size } from './src/size.ts';");
  put('packages/photo/src/size.ts', 'export const size = 10;');
  put('packages/photo/tests/fixtures/photo.ts', 'export const photo = 1;');
  put('packages/photo/tests/photo.test.ts', "import '../index.ts'; import './fixtures/photo.ts';");
  put('apps/editor/App.svelte', "<script lang='ts'>import { size } from '../../packages/photo/index.ts';</script>{size}");
  put('apps/editor/main.ts', "import './App.svelte';");
  check();

  const invalid = {
    'apps/editor/bad.ts': "import '../../packages/photo/src/size.ts';",
    'packages/other/bad.ts': "import '../photo/src/size.ts';",
    'apps/editor/Bad.svelte': "<script lang='ts'>import { size } from '../../packages/photo/src/size.ts';</script>{size}",
    'apps/editor/Types.svelte': "<script lang='ts'>import type { size } from '../../packages/photo/src/size.ts';</script>",
    'packages/photo/tests/bad.ts': "import '../src/size.ts';",
    'apps/editor/tests/foreign.ts': "import '../../../packages/photo/tests/fixtures/photo.ts';",
    'packages/photo/src/a.ts': "import './b.ts';",
    'packages/photo/src/b.ts': "import './a.ts';",
  };
  for (const [file, code] of Object.entries(invalid)) put(file, code);
  check([
    /private.*editor\/bad\.ts/, /private.*other\/bad\.ts/, /private.*Bad\.svelte/,
    /private.*Types\.svelte/, /test-public-api.*tests\/bad\.ts/,
    /test-public-api.*foreign\.ts/, /cycle.*src\/a\.ts/,
  ]);
  for (const file of Object.keys(invalid)) rmSync(join(cwd, file));
  check();

  rmSync(join(cwd, 'apps/editor/App.svelte'));
  check([/No Svelte modules scanned/]);
} finally {
  rmSync(cwd, { recursive: true });
}
