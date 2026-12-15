// Vitest reads this file instead of vite.config.js. The tests are plain
// TypeScript, so they run without the SvelteKit plugin, which syncs the
// whole app before every run.
import { defineConfig } from 'vitest/config';

export default defineConfig({
  test: { include: ['src/**/*.test.ts'] },
});
