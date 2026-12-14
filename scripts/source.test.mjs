import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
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
  const dir = 'corrections/v0.1.0/';
  mkdirSync(join(cwd, dir), { recursive: true });
  const platforms = ['windows.md', 'ubuntu.md'];
  const links = platforms.map(file => '[Guide](' + dir + file + ')').join('\n');
  write('README.md', links);
  for (const file of platforms) write(dir + file, file);
  write(dir + 'SHA256SUMS', platforms.map(file =>
    createHash('sha256').update(file).digest('hex') + '  ' + file).join('\n'));
  write('SOURCE.txt', ['SOURCE.txt', 'docs/setup.md', 'README.md', dir + 'SHA256SUMS',
    ...platforms.map(file => dir + file)].join('\n'));
  check([]); // A source export needs no Git metadata.
  git('init', '--quiet');
  git('add', '-f', 'SOURCE.txt', 'docs/setup.md', 'README.md', dir);
  write(dir + 'scratch', 'untracked');
  check(['--tracked']);
  rmSync(join(cwd, dir, 'scratch'));
  write('README.md', 'No guidance');
  check(['--tracked'], /Missing download guidance/);
  write('README.md', links);
  write(dir + 'windows.md', 'changed');
  check([], /Missing or stale correction checksum/);
  write(dir + 'windows.md', 'windows.md');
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
