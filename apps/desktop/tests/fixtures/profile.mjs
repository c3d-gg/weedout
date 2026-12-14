import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

// Own only this launch group. WebView2 can keep cache files open briefly after exit.
export async function temporaryProfile(name) {
  const path = await mkdtemp(join(tmpdir(), 'weedout-' + name + '-'));
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
    },
  };
}
