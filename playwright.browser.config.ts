import { defineConfig } from '@playwright/test';

// Browser-only e2e: vite serves the UI, IPC is mocked — no native app, CI-fast.
// Separate from playwright.gui.config.ts because vite's strictPort 1420 means
// `tauri dev` (which starts vite itself) cannot coexist with a webServer.
export default defineConfig({
  testDir: './e2e',
  testMatch: ['ui.spec.ts', 'updates.spec.ts'],
  projects: [{ name: 'browser', use: { mode: 'browser' } }],
  webServer: {
    command: 'pnpm dev',
    url: 'http://localhost:1420',
    reuseExistingServer: true,
  },
});