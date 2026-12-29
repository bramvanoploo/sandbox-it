import { emitMockEvent, getCapturedInvokes } from '@srsholmes/tauri-playwright';
import { homedir } from 'node:os';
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

test('blocked file entry offers an Allow action that records the path rule', async ({
  tauriPage,
  page,
}) => {
  await expect(tauriPage.getByText('Sandbox-It').first()).toBeVisible();
  await tauriPage.getByRole('button', { name: /Activity/ }).first().click();
  // Filter to the single files entry so exactly one Allow button is visible.
  await tauriPage.getByPlaceholder('Filter by domain, path…').fill('/etc/shadow');
  // Exact: the outcome-filter chip is also a button whose name contains "Allow".
  // The entry is write-blocked, so the button reads "Allow write".
  const allow = tauriPage.getByRole('button', { name: 'Allow write', exact: true });
  await expect(allow).toHaveCount(1);
  await allow.click();
  await expect(tauriPage.getByText(/Allowed \/etc\/shadow/)).toBeVisible();
  const calls = await getCapturedInvokes(page);
  expect(calls).toContainEqual(
    expect.objectContaining({
      cmd: 'allow_blocked_path',
      args: { profileId: 'e2e-ui-browser', path: '/etc/shadow', grant: 'write' },
    }),
  );
});

test('read-blocked file entry offers a read vs read+write choice', async ({
  tauriPage,
  page,
}) => {
  await expect(tauriPage.getByText('Sandbox-It').first()).toBeVisible();
  await tauriPage.getByRole('button', { name: /Activity/ }).first().click();
  await emitMockEvent(page, 'sandbox-it://activity-batch', [
    {
      id: 10,
      profileId: 'e2e-ui-browser',
      timestamp: new Date().toISOString(),
      lastSeen: new Date().toISOString(),
      count: 1,
      outcome: 'blocked',
      kind: 'files',
      target: '/home/u/.ssh/id_rsa',
      reason: 'read denied',
      rule: null,
      rawLine: 'blocked /home/u/.ssh/id_rsa',
      readBlocked: true,
    },
  ]);
  // Exact: substring matching would also hit the "Allow read and write" item.
  await tauriPage.getByPlaceholder('Filter by domain, path…').fill('.ssh');
  const trigger = tauriPage.getByRole('button', { name: 'Allow', exact: true });
  await expect(trigger).toHaveCount(1);
  await trigger.click();
  await tauriPage.getByRole('menuitem', { name: 'Allow read', exact: true }).click();
  let calls = await getCapturedInvokes(page);
  expect(calls).toContainEqual(
    expect.objectContaining({
      cmd: 'allow_blocked_path',
      args: { profileId: 'e2e-ui-browser', path: '/home/u/.ssh/id_rsa', grant: 'read' },
    }),
  );
  await trigger.click();
  await tauriPage.getByRole('menuitem', { name: 'Allow read and write', exact: true }).click();
  calls = await getCapturedInvokes(page);
  expect(calls).toContainEqual(
    expect.objectContaining({
      cmd: 'allow_blocked_path',
      args: { profileId: 'e2e-ui-browser', path: '/home/u/.ssh/id_rsa', grant: 'read_write' },
    }),
  );
});

test('write-blocked entry on a hidden path offers a write vs read+write choice', async ({
  tauriPage,
  page,
}) => {
  await expect(tauriPage.getByText('Sandbox-It').first()).toBeVisible();
  await tauriPage.getByRole('button', { name: /E2E Hidden/ }).click();
  await tauriPage.getByRole('button', { name: /Activity/ }).first().click();
  const target = `${homedir()}/E2E-Hidden/secret.txt`;
  await emitMockEvent(page, 'sandbox-it://activity-batch', [
    {
      id: 11,
      profileId: 'e2e-hidden',
      timestamp: new Date().toISOString(),
      lastSeen: new Date().toISOString(),
      count: 1,
      outcome: 'blocked',
      kind: 'files',
      target,
      reason: 'write denied',
      rule: null,
      rawLine: `blocked ${target}`,
    },
  ]);
  // The list_activity mock answers every profile with the browser fixture's
  // entries, so filter down to the emitted one.
  await tauriPage.getByPlaceholder('Filter by domain, path…').fill('E2E-Hidden');
  const trigger = tauriPage.getByRole('button', { name: 'Allow', exact: true });
  await expect(trigger).toHaveCount(1);
  await trigger.click();
  await tauriPage.getByRole('menuitem', { name: 'Allow write', exact: true }).click();
  let calls = await getCapturedInvokes(page);
  expect(calls).toContainEqual(
    expect.objectContaining({
      cmd: 'allow_blocked_path',
      args: { profileId: 'e2e-hidden', path: target, grant: 'write' },
    }),
  );
  await trigger.click();
  await tauriPage.getByRole('menuitem', { name: 'Allow read and write', exact: true }).click();
  await expect(tauriPage.getByText(/applies on next launch/)).toBeVisible();
  calls = await getCapturedInvokes(page);
  expect(calls).toContainEqual(
    expect.objectContaining({
      cmd: 'allow_blocked_path',
      args: { profileId: 'e2e-hidden', path: target, grant: 'read_write' },
    }),
  );
});

test('single-entry activity rows are not expandable and restart offer persists across tab switches', async ({
  tauriPage,
  page,
}) => {
  await expect(tauriPage.getByText('Sandbox-It').first()).toBeVisible();
  await emitMockEvent(page, 'sandbox-it://sessions-changed', [session]);
  await tauriPage.getByRole('button', { name: /Activity/ }).first().click();
  await expect(tauriPage.getByText('example.com')).toBeVisible();
  await emitMockEvent(page, 'sandbox-it://activity-batch', [
    {
      id: 3,
      profileId: 'e2e-ui-browser',
      timestamp: new Date().toISOString(),
      lastSeen: new Date().toISOString(),
      count: 1,
      outcome: 'blocked',
      kind: 'network',
      target: 'example.com',
      reason: 'domain not allowed',
      rule: null,
      rawLine: 'blocked example.com',
    },
  ]);

  // Only the multi-entry example.com group should render an aria-expanded button;
  // the single-entry /etc/shadow row must not.
  const expandable = tauriPage.locator('button[aria-expanded]');
  await expect(expandable).toHaveCount(1);
  await expect(expandable).toContainText('example.com');

  await tauriPage.getByRole('button', { name: 'Allow write', exact: true }).click();
  await expect(tauriPage.getByRole('button', { name: 'Restart E2E Browser' })).toBeVisible();

  await tauriPage.getByRole('button', { name: 'Overview', exact: true }).click();
  await tauriPage.getByRole('button', { name: /Activity/ }).first().click();
  await expect(tauriPage.getByRole('button', { name: 'Restart E2E Browser' })).toBeVisible();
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

test('legacy prompt overrides no longer suppress auto-apply', async ({ tauriPage, page }) => {
  // The prompts block is legacy-only now: an exact match applies as usual,
  // overrides included.
  await tauriPage.getByRole('button', { name: /E2E Prompt(?! Offline)/ }).click();
  await expect(
    tauriPage.getByRole('button', { name: /Safe Browsing/ }).getByText('Active'),
  ).toBeVisible();
  await expect(tauriPage.getByText('Save as custom preset')).toHaveCount(0);
  const calls = await getCapturedInvokes(page);
  expect(calls.filter((c) => c.cmd === 'apply_preset_to_profile')).toHaveLength(1);
  expect(calls.some((c) => c.cmd === 'apply_custom_preset_to_profile')).toBe(false);
});

test('legacy prompt profile applies the matched built-in, not the stored one', async ({
  tauriPage,
  page,
}) => {
  // Matches offline-browsing (not its stored safe-browsing): the matched preset
  // wins, applied once, save card hidden (empty diff against the match).
  await tauriPage.getByRole('button', { name: /E2E Prompt Offline/ }).click();
  await expect(
    tauriPage.getByRole('button', { name: /Offline Browsing/ }).getByText('Active'),
  ).toBeVisible();
  await expect(tauriPage.getByText('Save as custom preset')).toHaveCount(0);
  const calls = await getCapturedInvokes(page);
  expect(calls.filter((c) => c.cmd === 'apply_preset_to_profile')).toHaveLength(1);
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

test('hardware tab warns when a required capability is off and locks it when on', async ({
  tauriPage,
}) => {
  // Display off: warn, and keep the switch usable so the user can fix it.
  await tauriPage.getByRole('button', { name: /E2E No Display/ }).click();
  await tauriPage.getByRole('button', { name: /Hardware/ }).click();
  await expect(tauriPage.getByText('Breaks this app')).toBeVisible();
  await expect(tauriPage.getByRole('switch', { name: 'Display & Windows' })).toBeEnabled();

  // Display on: the switch is locked so it cannot be turned off.
  await tauriPage.getByRole('button', { name: /E2E Compat/ }).click();
  await tauriPage.getByRole('button', { name: /Hardware/ }).click();
  await expect(tauriPage.getByRole('switch', { name: 'Display & Windows' })).toBeDisabled();
});

test('files tab blocks a deny rule that hides the app own files', async ({ tauriPage }) => {
  await tauriPage.getByRole('button', { name: /E2E Compat/ }).click();
  await tauriPage.getByRole('button', { name: /Files/ }).click();
  const denyRead = tauriPage.getByPlaceholder('~/.ssh, ~/.aws/*');
  await denyRead.fill('~/.config/E2E');
  await denyRead.locator('xpath=..').getByRole('button', { name: 'Add' }).click();
  await expect(tauriPage.getByText(/covers the app's own files/)).toBeVisible();

  // An absolute (picker-style) path covering the resolved own dir is caught too.
  await denyRead.fill(`${homedir()}/.config/E2E`);
  await denyRead.locator('xpath=..').getByRole('button', { name: 'Add' }).click();
  await expect(tauriPage.getByText(/covers the app's own files/)).toBeVisible();
  await expect(tauriPage.getByText('Nothing is hidden.')).toBeVisible();
});

test('overview does not flag deny rules when filesystem protection is off', async ({
  tauriPage,
}) => {
  // Deny covers an own dir, but filesystem.disabled means it has no effect → no banner.
  await tauriPage.getByRole('button', { name: /E2E FS Disabled/ }).click();
  await expect(tauriPage.getByText("This app can't run as configured")).toHaveCount(0);
});

test('brand logo renders in the sidebar header and on the About page', async ({ tauriPage }) => {
  const sidebarLogo = tauriPage.locator('aside [data-testid="brand-logo"]');
  await expect(sidebarLogo).toBeVisible();
  await expect(sidebarLogo).toContainText('Sandbox-It');
  await expect(sidebarLogo.locator('svg polygon')).toHaveCount(4); // outer hex + 3-face cube

  // Splash should be dismissed once profiles have loaded.
  await expect(tauriPage.getByTestId('app-loading-splash')).toHaveCount(0);

  await tauriPage.getByRole('button', { name: 'About' }).click();
  await expect(tauriPage.locator('main [data-testid="brand-logo"]')).toBeVisible();
});

test('animated loading splash stays centered while profiles are pending', async ({ page }) => {
  // Stub __TAURI_INTERNALS__.invoke before boot so list_profiles stays pending
  // long enough to assert the splash, wave-grid canvas, and pointer interaction.
  await page.addInitScript(() => {
    (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__ = {
      transformCallback: () => 0,
      invoke: (cmd: string) => {
        if (cmd === 'list_profiles') {
          return new Promise((resolve) =>
            setTimeout(() => resolve({ profiles: [], warnings: [] }), 700),
          );
        }
        if (cmd === 'list_categories' || cmd === 'list_sessions' || cmd === 'list_custom_presets') {
          return Promise.resolve([]);
        }
        return Promise.resolve(null);
      },
    };
  });

  await page.goto('http://localhost:1420/');
  const splash = page.getByTestId('app-loading-splash');
  await expect(splash).toBeVisible();
  await expect(splash).toContainText('Sandbox-It');
  await expect(page.getByTestId('app-splash-version')).toHaveText(/^v\d+\.\d+\.\d+/);
  await expect(splash.locator('svg')).toHaveAttribute('width', '192');
  await expect(splash.locator('svg')).toHaveAttribute('height', '192');

  const vp = page.viewportSize()!;
  const box = await splash.boundingBox();
  expect(box).not.toBeNull();
  expect(Math.abs(box!.x + box!.width / 2 - vp.width / 2)).toBeLessThan(2);
  expect(Math.abs(box!.y + box!.height / 2 - vp.height / 2)).toBeLessThan(2);

  const canvas = page.getByTestId('app-splash-wave-grid');
  await expect(canvas).toBeVisible();
  const mode = await page.evaluate(() =>
    (window as unknown as { __SANDBOX_IT_SPLASH_MODE__?: string }).__SANDBOX_IT_SPLASH_MODE__,
  );
  expect(['worker', 'main']).toContain(mode);
  const sized = await canvas.evaluate((el) => {
    const c = el as HTMLCanvasElement;
    return c.width > 0 && c.height > 0;
  });
  expect(sized).toBe(true);

  // Move pointer across the interactive wave grid with no runtime errors.
  const errors: string[] = [];
  page.on('pageerror', (err) => errors.push(err.message));
  await page.mouse.move(320, 420);
  await page.mouse.move(640, 380);
  expect(errors).toEqual([]);

  // Splash should remain visible for at least 4s even after list_profiles resolves at 700ms.
  await page.waitForTimeout(1200);
  await expect(splash).toBeVisible();

  await expect(splash).toHaveCount(0, { timeout: 7000 });
  const stopCleanedUp = await page.evaluate(
    () => (window as unknown as { __SANDBOX_IT_STOP_SPLASH_BG__?: unknown }).__SANDBOX_IT_STOP_SPLASH_BG__ === undefined,
  );
  expect(stopCleanedUp).toBe(true);
});

test('splash wave grid adapts to custom bootstrap theme colors', async ({ page }) => {
  await page.addInitScript(() => {
    localStorage.setItem(
      'sandbox-it-theme-bootstrap',
      JSON.stringify({ dark: true, bg: '#2e3440', fg: '#eceff4', primary: '#88c0d0' }),
    );
    // Keep list_profiles pending so Svelte's themeStore.init() doesn't reset the
    // bootstrapped Nord colors before we assert them on the splash screen.
    (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__ = {
      transformCallback: () => 0,
      invoke: (cmd: string) => {
        if (cmd === 'list_profiles') {
          return new Promise((resolve) =>
            setTimeout(() => resolve({ profiles: [], warnings: [] }), 700),
          );
        }
        if (cmd === 'get_app_settings') {
          return Promise.resolve({ theme_mode: 'system-full', scale: 1 });
        }
        if (cmd === 'get_system_theme') {
          return Promise.resolve({
            colorScheme: 'dark',
            accentColor: '#88c0d0',
            source: 'test',
            palette: { background: '#2e3440', foreground: '#eceff4', card: null, border: null, muted: null },
          });
        }
        return Promise.resolve(null);
      },
    };
  });
  await page.goto('http://localhost:1420/');
  const splash = page.getByTestId('app-loading-splash');
  await expect(splash).toBeVisible();
  const bgVar = await page.evaluate(() =>
    getComputedStyle(document.documentElement).getPropertyValue('--background').trim(),
  );
  expect(bgVar).toBe('#2e3440');
  const fgVar = await page.evaluate(() =>
    getComputedStyle(document.documentElement).getPropertyValue('--foreground').trim(),
  );
  expect(fgVar).toBe('#eceff4');
  const primaryVar = await page.evaluate(() =>
    getComputedStyle(document.documentElement).getPropertyValue('--primary').trim(),
  );
  expect(primaryVar).toBe('#88c0d0');
});