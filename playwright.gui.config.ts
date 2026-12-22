import { defineConfig } from '@playwright/test';

// Real-app e2e: `pnpm tauri dev` starts vite itself via beforeDevCommand, so no
// webServer here (strictPort 1420 would collide). The plugin's socket bridges
// the test to the app's webview; native screenshot is attached on failure.
export default defineConfig({
  testDir: './e2e',
  testMatch: 'gui.spec.ts',
  // First run compiles the app with --features e2e-testing and boots a real
  // webview; 30s (Playwright default) is not enough.
  timeout: 300_000,
  projects: [{ name: 'gui', use: { mode: 'tauri' } }],
});