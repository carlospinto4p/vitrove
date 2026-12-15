import { defineConfig } from 'vite';
import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';

// A fixed dev-server port, off Vite's default 5173, so this app does not
// collide with others. `src-tauri/tauri.conf.json` `build.devUrl` must
// match it.
export default defineConfig({
  plugins: [
    sveltekit({
      preprocess: vitePreprocess(),
      adapter: adapter({ fallback: 'index.html' }),
    }),
  ],
  clearScreen: false,
  server: { port: 5218, strictPort: true },
});
