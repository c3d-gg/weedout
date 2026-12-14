import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const cwd = mkdtempSync(join(tmpdir(), 'weedout source '));
const git = (...args) => execFileSync('git', args, { cwd });
const write = (file, data) => writeFileSync(join(cwd, file), data);

function check(args, error) {
  const result = spawnSync(process.execPath, [resolve('scripts/source.mjs'), ...args], { cwd, encoding: 'utf8' });
  assert.equal(result.status, error ? 1 : 0, result.stderr);
  if (error) assert.match(result.stderr, error);
}

try {
  mkdirSync(join(cwd, 'docs'));
  write('docs/setup.md', 'Setup\n');
  write('SOURCE.txt', 'SOURCE.txt\ndocs/setup.md\n');
  check([]); // A source export needs no Git metadata.
  git('init', '--quiet');
  git('add', '-f', 'SOURCE.txt', 'docs/setup.md');
  write('docs/.local', 'scratch');
  check([], /Unexpected file or link docs\/.local/);
  check(['--tracked']);
  git('add', '-f', 'docs/.local');
  check(['--tracked'], /Unexpected tracked file docs\/.local/);
  git('rm', '--cached', '-q', 'docs/.local');
  write('docs/setup.md', Buffer.from([0]));
  check(['--tracked'], /Expected nonempty UTF-8 source docs\/setup.md/);
  rmSync(join(cwd, 'docs/setup.md'));
  check(['--tracked'], /Missing file docs\/setup.md/);
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
