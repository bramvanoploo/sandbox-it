import { test, expect } from '@playwright/test';
import { TauriProcessManager, PluginClient } from '@srsholmes/tauri-playwright';

// The library's tauri-mode fixture navigates the webview as soon as the plugin
// banner appears, while the app's first page load is still in flight; the
// navigation commit destroys the context the follow-up eval runs in, so the
// eval's result is lost (30s timeout). Set up directly instead: `tauri dev`
// loads devUrl natively, so no navigation is needed — just poll for readiness.
const SOCKET = '/tmp/tauri-playwright.sock';

let pm: TauriProcessManager;
let client: PluginClient;

test.beforeAll(async () => {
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
}, 150_000);

test.afterAll(async () => {
  client?.disconnect();
  pm?.stop();
});

test('real app boots and renders the shell', async () => {
  const r = await client.send({ type: 'eval', script: 'document.body.innerText' });
  expect(r.ok).toBe(true);
  expect(r.data).toContain('Sandbox-It');
});