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
import { discoveryApi } from './discovery';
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
      keepPromptOverrides: false,
    });

    await sessionsApi.launchApp('opencode');
    expect(invoke).toHaveBeenLastCalledWith('launch_app', { id: 'opencode' });

    await sessionsApi.checkLaunchConflicts('opencode');
    expect(invoke).toHaveBeenLastCalledWith('check_launch_conflicts', { id: 'opencode' });

    await sessionsApi.stopLaunchConflicts('opencode');
    expect(invoke).toHaveBeenLastCalledWith('stop_launch_conflicts', { id: 'opencode' });

    await sessionsApi.respondToAsk('req-1', 'allow_once');
    expect(invoke).toHaveBeenLastCalledWith('respond_to_ask', {
      requestId: 'req-1',
      decision: 'allow_once',
    });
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
});