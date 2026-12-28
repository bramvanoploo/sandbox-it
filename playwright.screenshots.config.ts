import { defineConfig } from '@playwright/test';

// Captures reproducible Dark & Light screenshots of the real Sandbox-It UI
// into website/public/screenshots/{dark,light}/ for the promotional website.
export default defineConfig({
  testDir: './e2e',
  testMatch: ['capture-screenshots.spec.ts'],
  timeout: 60000,
  projects: [
    {
      name: 'screenshots',
      use: {
        mode: 'browser',
        viewport: { width: 1280, height: 800 },
        deviceScaleFactor: 2,
        reducedMotion: 'reduce',
      },
    },
  ],
  webServer: {
    command: 'pnpm dev',
    url: 'http://localhost:1420',
    reuseExistingServer: true,
  },
});
