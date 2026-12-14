import { invoke } from '@tauri-apps/api/core';
import type references from './references.json';

export type Entry = {
  id: string; label: string; purpose: string; refinement: boolean;
  info?: Info; checkFailed?: boolean; notice: string; references: (keyof typeof references)[];
};

export type Info = [source: string, bytes: number, status: 'missing' | 'invalid' | 'verified' | 'unreadable', external: boolean, digest: string];
// A rescan creates fresh catalog entries. Share each expensive hash check with the panel.
const checks = new WeakMap<Entry, Promise<Info | undefined>>();
export function checkModel(entry: Entry) {
  let check = checks.get(entry);
  if (!check) {
    check = invoke<Info>('model_status', { model: entry.id })
      .then(info => { entry.info = info; return entry.info; })
      .catch(() => { entry.checkFailed = true; return undefined; });
    checks.set(entry, check);
  }
  return check;
}
