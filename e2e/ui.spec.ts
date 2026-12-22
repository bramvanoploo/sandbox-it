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
  await tauriPage.getByRole('button', { name: /E2E Custom(?! Match)/ }).click();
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

test('exact match activates the built-in preset and hides the save card', async ({ tauriPage, page }) => {
  await tauriPage.getByRole('button', { name: /E2E Match/ }).click();
  await expect(
    tauriPage.getByRole('button', { name: /Offline Browsing/ }).getByText('Active'),
  ).toBeVisible();
  await expect(tauriPage.getByText(/Modified ·/)).toHaveCount(0);
  await expect(tauriPage.getByText('Save as custom preset')).toHaveCount(0);
  // Exactly one apply: the effect must not re-fire after the profile updates.
  // Twin (custom) matches offline-browsing too — the built-in must win, and the
  // custom apply must never fire (built-in-wins race regression).
  const calls = await getCapturedInvokes(page);
  expect(calls.filter((c) => c.cmd === 'apply_preset_to_profile')).toHaveLength(1);
  expect(calls.some((c) => c.cmd === 'apply_custom_preset_to_profile')).toBe(false);
});

test('exact match with prompt overrides is not auto-applied', async ({ tauriPage, page }) => {
  await tauriPage.getByRole('button', { name: /E2E Prompt(?! Offline)/ }).click();
  // The apply commands clear the prompt allow-list; auto-activation must not
  // destroy user data without confirmation: the match stays un-applied.
  await expect(
    tauriPage.getByRole('button', { name: /Safe Browsing/ }).getByText('Active'),
  ).toBeVisible();
  await expect(tauriPage.getByText('Save as custom preset')).toHaveCount(0);
  const calls = await getCapturedInvokes(page);
  expect(calls.some((c) => c.cmd === 'apply_preset_to_profile')).toBe(false);
  expect(calls.some((c) => c.cmd === 'apply_custom_preset_to_profile')).toBe(false);
});

test('guard-suppressed match of another preset hides the save card', async ({ tauriPage, page }) => {
  await tauriPage.getByRole('button', { name: /E2E Prompt Offline/ }).click();
  // Matches offline-browsing (not its stored safe-browsing); the guard suppresses
  // the apply, and the card must diff against the matched preset → hidden.
  await expect(
    tauriPage.getByRole('button', { name: /Offline Browsing/ }).getByText('Active'),
  ).toBeVisible();
  await expect(tauriPage.getByText('Save as custom preset')).toHaveCount(0);
  const calls = await getCapturedInvokes(page);
  expect(calls.some((c) => c.cmd === 'apply_preset_to_profile')).toBe(false);
});

test('exact match activates the custom preset', async ({ tauriPage }) => {
  await tauriPage.getByRole('button', { name: /E2E Custom Match/ }).click();
  await expect(tauriPage.getByRole('button', { name: /Mine/ }).getByText('Active')).toBeVisible();
  await expect(tauriPage.getByText('Save as custom preset')).toHaveCount(0);
  await expect(tauriPage.getByText(/Modified ·/)).toHaveCount(0);
});

test('tweaking back onto the active preset clears customization', async ({ tauriPage }) => {
  await tauriPage.getByRole('button', { name: /E2E Revert/ }).click();
  await expect(
    tauriPage.getByRole('button', { name: /Safe Browsing/ }).getByText('Active'),
  ).toBeVisible();
  await expect(tauriPage.getByText('Save as custom preset')).toHaveCount(0);
});

test('running app activates the match without restarting', async ({ tauriPage, page }) => {
  await expect(tauriPage.getByText('Sandbox-It').first()).toBeVisible();
  await emitMockEvent(page, 'sandbox-it://sessions-changed', [{ ...session, profileId: 'e2e-match' }]);
  await tauriPage.getByRole('button', { name: /E2E Match/ }).click();
  await expect(
    tauriPage.getByRole('button', { name: /Offline Browsing/ }).getByText('Active'),
  ).toBeVisible();
  const calls = await getCapturedInvokes(page);
  expect(calls.some((c) => c.cmd === 'apply_preset_to_profile')).toBe(true);
  expect(calls.some((c) => c.cmd === 'restart_with_preset')).toBe(false);
  expect(calls.some((c) => c.cmd === 'restart_with_custom_preset')).toBe(false);
});