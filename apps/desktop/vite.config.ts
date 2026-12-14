import { readFileSync } from 'node:fs';
import tailwindcss from '@tailwindcss/vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

const manifest = readFileSync(new URL('./src-tauri/Cargo.toml', import.meta.url), 'utf8');
const version = manifest.match(/^version\s*=\s*"([^"]+)"/m)?.[1];
if (!version) throw new Error('Missing desktop package version');

export default defineConfig({
  define: { __VERSION__: JSON.stringify(version) },
  build: { license: true },
  plugins: [svelte(), tailwindcss()],
  server: { host: '127.0.0.1', port: 1420, strictPort: true },
});
