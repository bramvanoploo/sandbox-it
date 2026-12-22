import { emitMockEvent, getCapturedInvokes } from '@srsholmes/tauri-playwright';
import { test, expect, session } from './fixtures';

test('shell renders mocked profiles and launch flips to Stop', async ({ tauriPage, page }) => {
  await expect(tauriPage.getByText('Sandbox-It').first()).toBeVisible();
  await expect(tauriPage.getByRole('button', { name: /E2E Browser/ })).toBeVisible();

  // The tab strip (nav "Application sections") also has a "Launch" tab; the
  // action button comes first in DOM order.
  await tauriPage.getByRole('button', { name: 'Launch', exact: true }).first().click();
  await emitMockEvent(page, 'sandbox-it://sessions-changed', [session]);

  await expect(tauriPage.getByText('Protected · PID 4242')).toBeVisible();
  await expect(tauriPage.locator('header').getByRole('button', { name: 'Stop' })).toBeVisible();

  const calls = await getCapturedInvokes(page);
  expect(calls).toContainEqual(expect.objectContaining({ cmd: 'launch_app', args: { id: 'e2e-ui-browser' } }));

  // Tray counts are native; per the spec the webview asserts the same state:
  // the Activity tab badge must sum blocked counts across entries (2 + 1 = 3).
  await tauriPage.getByRole('button', { name: /Activity/ }).first().click();
  await expect(tauriPage.getByRole('button', { name: 'Activity 3' })).toBeVisible();
  await expect(tauriPage.getByText('example.com')).toBeVisible();
  await expect(tauriPage.getByText('×2')).toBeVisible();
});