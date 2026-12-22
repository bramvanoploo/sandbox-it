import { emitMockEvent, getCapturedInvokes } from '@srsholmes/tauri-playwright';
import { test, expect, session } from './fixtures';

test('overview marks the selected preset modified and lists its changes', async ({ tauriPage }) => {
  // E2E Browser is auto-selected; Overview is the default tab.
  await expect(tauriPage.getByText('Sandbox-It').first()).toBeVisible();
  await expect(tauriPage.getByText('Modified · 2')).toBeVisible();
  await expect(tauriPage.getByText('Allowed websites')).toBeVisible();
  await expect(tauriPage.getByText('+ other.com:443')).toBeVisible();
  await expect(tauriPage.getByText('Can edit')).toBeVisible();
  await expect(tauriPage.getByText('+ ~/Projects')).toBeVisible();

  // The custom-preset profile matches no built-in preset exactly → no pill,
  // and the save card diffs against the custom preset.
  await tauriPage.getByRole('button', { name: /E2E Custom/ }).click();
  await expect(tauriPage.getByText(/Modified ·/)).toHaveCount(0);
  await expect(tauriPage.getByText('the Mine preset')).toBeVisible();
  await expect(tauriPage.getByText('+ extra.com:443')).toBeVisible();
});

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