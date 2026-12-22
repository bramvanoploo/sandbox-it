import { test, expect } from '@playwright/test';
import { TauriProcessManager, PluginClient } from '@srsholmes/tauri-playwright';

// The library's tauri-mode fixture navigates the webview as soon as the plugin
// banner appears, while the app's first page load is still in flight; the
// navigation commit destroys the context the follow-up eval runs in, so the
// eval's result is lost (30s timeout). Set up directly instead: `tauri dev`
// loads devUrl natively, so no navigation is needed — just poll for readiness.
const SOCKET = '/tmp/tauri-playwright.sock';

// The real webview needs a display server (macOS always has one; Linux needs
// X11/Wayland — WSLg counts as one). Skip loudly elsewhere instead of failing.
const hasDisplay = process.platform !== 'linux' || Boolean(process.env.DISPLAY || process.env.WAYLAND_DISPLAY);

let pm: TauriProcessManager;
let client: PluginClient;

test.describe('gui e2e (real webview)', () => {
  test.skip(!hasDisplay, 'no display server available for the real webview');

  test.beforeAll(async () => {
    test.setTimeout(150_000);
    pm = new TauriProcessManager({
      command: 'pnpm',
      args: ['tauri', 'dev'],
      features: ['e2e-testing'],
      socketPath: SOCKET,
      startTimeout: 300,
    });
    await pm.start();
    client = new PluginClient(SOCKET);
    await client.connect();
    const ping = await client.send({ type: 'ping' });
    expect(ping.ok).toBe(true);

    for (let i = 0; i < 90; i++) {
      const r = await client.send({
        type: 'wait_for_function',
        expression: 'document.readyState === "complete" && !!window.__PW_ACTIVE__',
        timeout_ms: 1000,
      });
      if (r.ok) return;
    }
    throw new Error('app page never became ready');
  });

  test.afterAll(async () => {
    client?.disconnect();
    pm?.stop();
  });

  // Spec Goal 3: native screenshot attached on failure (webview-level capture,
  // not the page screenshot — this is the real window).
  test.afterEach(async ({}, testInfo) => {
    if (testInfo.status === testInfo.expectedStatus || !client) return;
    const path = testInfo.outputPath('failure.png');
    const r = await client.send({ type: 'native_screenshot', path }).catch(() => null);
    if (r?.ok) {
      await testInfo.attach('native screenshot', { path, contentType: 'image/png' });
    }
  });

  test('real app boots and renders the shell', async () => {
    const r = await client.send({ type: 'eval', script: 'document.body.innerText' });
    expect(r.ok).toBe(true);
    expect(r.data).toContain('Sandbox-It');
  });
});