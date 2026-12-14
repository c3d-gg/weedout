import { mount } from 'svelte';
import { invoke, isTauri } from '@tauri-apps/api/core';
import type { UpdateService } from './Preferences.svelte';
import App from './App.svelte';
import './style.css';

const updates: UpdateService = {
  async check() {
    try {
      const version = await invoke<string | null>('check_update');
      return version ? { status: 'available', version } : { status: 'current' };
    } catch (error) {
      if (error === 'offline') return { status: 'offline' };
      throw error;
    }
  },
  download: version => invoke<string>('download_update', { version }),
};

mount(App, {
  target: document.getElementById('app')!,
  props: { updates: isTauri() ? updates : undefined },
});
