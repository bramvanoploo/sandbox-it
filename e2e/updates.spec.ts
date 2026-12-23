import { emitMockEvent, getCapturedInvokes } from '@srsholmes/tauri-playwright';
import { test, expect } from './fixtures';

const DISMISSED = {
  status: 'available',
  current: '0.4.1',
  latest: '0.4.2',
  selfUpdate: false,
  htmlUrl: 'https://github.com/bramvanoploo/sandbox-it/releases',
  error: null,
  dismissed: true,
};

test('update banner shows the available release', async ({ tauriPage }) => {
  await expect(tauriPage.getByText('Sandbox-It').first()).toBeVisible();
  await expect(tauriPage.getByText('Update available')).toBeVisible();
  await expect(tauriPage.getByText('0.4.1 → 0.4.2')).toBeVisible();
});

test('dismiss hides the update banner', async ({ tauriPage, page }) => {
  await expect(tauriPage.getByText('Update available')).toBeVisible();
  await tauriPage.getByRole('button', { name: 'Dismiss update notice' }).click();
  await emitMockEvent(page, 'sandbox-it://update-state', DISMISSED);
  await expect(tauriPage.getByText('Update available')).toHaveCount(0);
  const calls = await getCapturedInvokes(page);
  expect(calls).toContainEqual(expect.objectContaining({ cmd: 'dismiss_update' }));
});

test('settings toggles persist through set_app_settings', async ({ tauriPage, page }) => {
  await tauriPage.getByRole('button', { name: 'Settings' }).click();
  await tauriPage.getByRole('switch', { name: 'Check for updates' }).click();
  let calls = await getCapturedInvokes(page);
  expect(
    calls.some((c) => c.cmd === 'set_app_settings' && c.args?.settings?.update_checks === false),
  ).toBe(true);
  await tauriPage.locator('#theme-mode-select').click();
  await tauriPage.getByRole('option', { name: 'Dark', exact: true }).click();
  calls = await getCapturedInvokes(page);
  expect(
    calls.some((c) => c.cmd === 'set_app_settings' && c.args?.settings?.theme_mode === 'dark'),
  ).toBe(true);
  // Range inputs don't accept fill(); set the value and dispatch change (the persisting event).
  await tauriPage.getByLabel('Interface scale').evaluate((el) => {
    (el as HTMLInputElement).value = '1.2';
    el.dispatchEvent(new Event('change', { bubbles: true }));
  });
  calls = await getCapturedInvokes(page);
  expect(
    calls.some((c) => c.cmd === 'set_app_settings' && c.args?.settings?.scale === 1.2),
  ).toBe(true);
});