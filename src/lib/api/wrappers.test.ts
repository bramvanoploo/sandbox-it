import { beforeEach, describe, expect, it, vi } from 'vitest';

const { invoke, listen, open } = vi.hoisted(() => ({
  invoke: vi.fn(),
  listen: vi.fn(),
  open: vi.fn(),
}));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('@tauri-apps/api/event', () => ({ listen }));
vi.mock('@tauri-apps/plugin-dialog', () => ({ open }));

import { catalogApi } from './catalog';
import { customPresetsApi } from './custom-presets';
import { discoveryApi } from './discovery';
import { inferenceApi } from './inference';
import { profilesApi } from './profiles';
import { sessionsApi } from './sessions';

describe('Tauri API wrappers', () => {
  beforeEach(() => {
    invoke.mockReset();
    listen.mockReset();
    open.mockReset();
  });

  it('forwards command name and payload for invoke-based calls', async () => {
    invoke.mockResolvedValue(null);

    await catalogApi.lookup({ binary: 'code' });
    expect(invoke).toHaveBeenCalledWith('lookup_catalog_app', { query: { binary: 'code' } });

    await profilesApi.getProfile('opencode');
    expect(invoke).toHaveBeenCalledWith('get_profile', { id: 'opencode' });

    await profilesApi.applyPreset('opencode', 'ai-agent', 'strict');
    expect(invoke).toHaveBeenLastCalledWith('apply_preset_to_profile', {
      id: 'opencode',
      category: 'ai-agent',
      presetId: 'strict',
    });

    await sessionsApi.launchApp('opencode');
    expect(invoke).toHaveBeenLastCalledWith('launch_app', { id: 'opencode' });

    await sessionsApi.checkLaunchConflicts('opencode');
    expect(invoke).toHaveBeenLastCalledWith('check_launch_conflicts', { id: 'opencode' });

    await sessionsApi.stopLaunchConflicts('opencode');
    expect(invoke).toHaveBeenLastCalledWith('stop_launch_conflicts', { id: 'opencode' });

  });

  it('discovery pickers return the selected string, null otherwise', async () => {
    open.mockResolvedValue('/usr/bin/code');
    expect(await discoveryApi.pickExecutableFile()).toBe('/usr/bin/code');
    expect(open).toHaveBeenCalledWith({ multiple: false, directory: false, title: expect.any(String) });

    open.mockResolvedValue(null);
    expect(await discoveryApi.pickExecutableFile()).toBeNull();

    open.mockResolvedValue(['/a', '/b']);
    expect(await discoveryApi.pickFolder('Pick a project')).toBeNull();
    expect(open).toHaveBeenLastCalledWith({
      multiple: false,
      directory: true,
      title: 'Pick a project',
    });
  });

  it('event listeners forward payloads to the callback', async () => {
    let handler: ((ev: { payload: unknown }) => void) | undefined;
    listen.mockImplementation((_name: string, cb: (ev: { payload: unknown }) => void) => {
      handler = cb;
      return () => {};
    });

    const seen: unknown[] = [];
    const unlisten = await sessionsApi.onSessionsChanged((sessions) => seen.push(sessions));
    expect(listen).toHaveBeenCalledWith('sandbox-it://sessions-changed', expect.any(Function));
    handler?.({ payload: [{ profileId: 'opencode' }] });
    expect(seen).toEqual([[{ profileId: 'opencode' }]]);
    expect(typeof unlisten).toBe('function');
  });

  it('onOwnDirAllowed forwards the auto-allow payload', async () => {
    let handler: ((ev: { payload: unknown }) => void) | undefined;
    listen.mockImplementation((_name: string, cb: (ev: { payload: unknown }) => void) => {
      handler = cb;
      return () => {};
    });

    const seen: unknown[] = [];
    await sessionsApi.onOwnDirAllowed((allowed) => seen.push(allowed));
    expect(listen).toHaveBeenLastCalledWith('sandbox-it://own-dir-allowed', expect.any(Function));
    handler?.({ payload: { profileId: 'pi', appName: 'Pi', path: '~/.pi-desktop' } });
    expect(seen).toEqual([{ profileId: 'pi', appName: 'Pi', path: '~/.pi-desktop' }]);
  });

  it('catalog lookup passes the resolved value through', async () => {
    const resolved = { id: 'code', name: 'VS Code' };
    invoke.mockResolvedValue(resolved);
    await expect(catalogApi.lookup({ binary: 'code' })).resolves.toBe(resolved);
  });

  it('custom preset wrappers forward command name and payload', async () => {
    invoke.mockResolvedValue(undefined);
    await customPresetsApi.list();
    expect(invoke).toHaveBeenCalledWith('list_custom_presets');
    await customPresetsApi.save({ name: 'mine' } as never);
    expect(invoke).toHaveBeenLastCalledWith('save_custom_preset', { input: { name: 'mine' } });
    await customPresetsApi.promote('p1');
    expect(invoke).toHaveBeenLastCalledWith('promote_custom_preset', { id: 'p1' });
    await customPresetsApi.demote('p1', 'ai-agent');
    expect(invoke).toHaveBeenLastCalledWith('demote_custom_preset', {
      id: 'p1',
      categoryId: 'ai-agent',
    });
    await customPresetsApi.remove('p1');
    expect(invoke).toHaveBeenLastCalledWith('delete_custom_preset', { id: 'p1' });
  });

  it('inference wrappers forward host and ports', async () => {
    invoke.mockResolvedValue(undefined);
    await inferenceApi.probe('127.0.0.1', 8080);
    expect(invoke).toHaveBeenCalledWith('inference_probe_server', { host: '127.0.0.1', port: 8080 });
    await inferenceApi.scan('127.0.0.1', [8080, 3000]);
    expect(invoke).toHaveBeenLastCalledWith('inference_scan_ports', {
      host: '127.0.0.1',
      ports: [8080, 3000],
    });
    await inferenceApi.installed('ollama');
    expect(invoke).toHaveBeenLastCalledWith('inference_is_server_installed', { serverId: 'ollama' });
  });

  it('profile wrappers cover the remaining invoke surface', async () => {
    invoke.mockResolvedValue(undefined);
    await profilesApi.listCategories();
    expect(invoke).toHaveBeenCalledWith('list_categories');
    await profilesApi.listProfiles();
    expect(invoke).toHaveBeenLastCalledWith('list_profiles');
    await profilesApi.createFromPreset({ category: 'ai-agent', presetId: 'strict' } as never);
    expect(invoke).toHaveBeenLastCalledWith('create_profile_from_preset', {
      input: { category: 'ai-agent', presetId: 'strict' },
    });
    await profilesApi.saveProfile({ id: 'opencode' } as never);
    expect(invoke).toHaveBeenLastCalledWith('save_profile', { profile: { id: 'opencode' } });
    await profilesApi.deleteProfile('opencode');
    expect(invoke).toHaveBeenLastCalledWith('delete_profile', { id: 'opencode' });
    await profilesApi.presetBaseline('ai-agent', 'strict', 'gui', '~/proj');
    expect(invoke).toHaveBeenLastCalledWith('get_preset_baseline', {
      category: 'ai-agent',
      presetId: 'strict',
      appType: 'gui',
      workingDir: '~/proj',
    });
    await profilesApi.presetBaseline('ai-agent', 'strict', 'cli');
    expect(invoke).toHaveBeenLastCalledWith('get_preset_baseline', {
      category: 'ai-agent',
      presetId: 'strict',
      appType: 'cli',
      workingDir: null,
    });
    await profilesApi.applyCustomPreset('opencode', 'mine');
    expect(invoke).toHaveBeenLastCalledWith('apply_custom_preset_to_profile', {
      id: 'opencode',
      presetId: 'mine',
    });
  });

  it('session wrappers cover the remaining invoke surface', async () => {
    invoke.mockResolvedValue(undefined);
    await sessionsApi.stopApp('opencode');
    expect(invoke).toHaveBeenCalledWith('stop_app', { id: 'opencode' });
    await sessionsApi.restartWithPreset('opencode', 'ai-agent', 'strict');
    expect(invoke).toHaveBeenLastCalledWith('restart_with_preset', {
      id: 'opencode',
      category: 'ai-agent',
      presetId: 'strict',
    });
    await sessionsApi.restartWithCustomPreset('opencode', 'mine');
    expect(invoke).toHaveBeenLastCalledWith('restart_with_custom_preset', {
      id: 'opencode',
      presetId: 'mine',
    });
    await sessionsApi.restartUnprotected('opencode');
    expect(invoke).toHaveBeenLastCalledWith('restart_unprotected', { id: 'opencode' });
    await sessionsApi.restartApp('opencode');
    expect(invoke).toHaveBeenLastCalledWith('restart_app', { id: 'opencode' });
    await sessionsApi.allowBlockedPath('opencode', '/home/u/.config/App', 'read');
    expect(invoke).toHaveBeenLastCalledWith('allow_blocked_path', {
      profileId: 'opencode',
      path: '/home/u/.config/App',
      grant: 'read',
    });
    await sessionsApi.allowBlockedPath('opencode', '/home/u/Secret', 'read_write');
    expect(invoke).toHaveBeenLastCalledWith('allow_blocked_path', {
      profileId: 'opencode',
      path: '/home/u/Secret',
      grant: 'read_write',
    });
    await sessionsApi.listSessions();
    expect(invoke).toHaveBeenLastCalledWith('list_sessions');
    // The ask surface is gone: wrappers must not resurrect it.
    expect('respondToAsk' in sessionsApi).toBe(false);
    expect('listPendingAsks' in sessionsApi).toBe(false);
    await sessionsApi.listActivity('opencode');
    expect(invoke).toHaveBeenLastCalledWith('list_activity', { profileId: 'opencode' });
    await sessionsApi.clearActivity('opencode');
    expect(invoke).toHaveBeenLastCalledWith('clear_activity', { profileId: 'opencode' });
    await sessionsApi.allowBlockedDomain('opencode', 'api.example.com:443', true);
    expect(invoke).toHaveBeenLastCalledWith('allow_blocked_domain', {
      profileId: 'opencode',
      hostPort: 'api.example.com:443',
      permanent: true,
    });
    await sessionsApi.denyBlockedDomain('opencode', 'ads.example.com:443', false);
    expect(invoke).toHaveBeenLastCalledWith('deny_blocked_domain', {
      profileId: 'opencode',
      hostPort: 'ads.example.com:443',
      permanent: false,
    });
    await sessionsApi.installLauncher('opencode');
    expect(invoke).toHaveBeenLastCalledWith('install_launcher', { id: 'opencode' });
    await sessionsApi.removeLauncher('opencode');
    expect(invoke).toHaveBeenLastCalledWith('remove_launcher', { id: 'opencode' });
  });

  it('discovery invoke wrappers forward queries', async () => {
    invoke.mockResolvedValue(undefined);
    await discoveryApi.listInstalledApps();
    expect(invoke).toHaveBeenCalledWith('discover_installed_apps');
    await discoveryApi.autocompleteCommand('code');
    expect(invoke).toHaveBeenLastCalledWith('autocomplete_command', { input: 'code' });
  });

  it('discovery progress events forward payloads', async () => {
    let handler: ((ev: { payload: unknown }) => void) | undefined;
    listen.mockImplementation((_name: string, cb: (ev: { payload: unknown }) => void) => {
      handler = cb;
      return () => {};
    });
    const seen: unknown[] = [];
    await discoveryApi.onDiscoveryProgress((p) => seen.push(p));
    expect(listen).toHaveBeenCalledWith('discovery-progress', expect.any(Function));
    handler?.({ payload: { done: 1, total: 2 } });
    expect(seen).toEqual([{ done: 1, total: 2 }]);
  });
});