import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { copyFileSync, lstatSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { basename, join } from 'node:path';

export const hash = path => createHash('sha256').update(readFileSync(path)).digest('hex');

export function verifiedPackage(archive, out, digest, name = basename(archive)) {
  const result = join(out, name);
  if (archive !== result) copyFileSync(archive, result);
  assert.equal(hash(result), digest);
  writeFileSync(result + '.sha256', digest + '  ' + name + '\n');
  console.log('Verified package:', result, digest);
}

export function applicationPayload(stage, platform) {
  const formats = { win32: ['setup', 'zip'], linux: ['deb', 'tar.gz'] }[platform];
  const files = new Map(readdirSync(stage).map(file => [file, hash(join(stage, file))]));

  function verify(directory, format) {
    assert.ok(formats.includes(format), 'Unsupported package format');
    assert.ok(lstatSync(directory).isDirectory(), 'Expected application directory');
    const expected = new Set([...files.keys(), 'PACKAGE_FORMAT']);
    for (const entry of readdirSync(directory, { withFileTypes: true })) {
      const file = entry.name;
      assert.ok(entry.isFile() && expected.delete(file), 'Unexpected file or directory: ' + file);
      const path = join(directory, file);
      if (file === 'PACKAGE_FORMAT') {
        assert.equal(readFileSync(path, 'utf8'), format + '\n', 'Expected PACKAGE_FORMAT for ' + format);
      } else {
        assert.equal(hash(path), files.get(file), 'Changed file: ' + file);
      }
    }
    assert.equal(expected.size, 0, 'Missing files: ' + [...expected].join(', '));
  }

  return {
    verify,
    copyTo(destination, format) {
      assert.ok(formats.includes(format), 'Unsupported package format');
      mkdirSync(destination);
      for (const file of files.keys()) copyFileSync(join(stage, file), join(destination, file));
      writeFileSync(join(destination, 'PACKAGE_FORMAT'), format + '\n', { flag: 'wx' });
      verify(destination, format);
    },
  };
}
