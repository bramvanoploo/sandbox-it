import { beforeEach, describe, expect, it, vi } from 'vitest';

const calls: string[] = [];
const invokeArgs: { cmd: string; args?: unknown }[] = [];
let invokeImpl: (cmd: string, args?: unknown) => Promise<unknown> = async () => undefined;
let listenImpl: (
  event: string,
  cb: (ev: { payload: unknown }) => void,
) => Promise<() => void> = async () => () => {};

vi.mock('@tauri-apps/api/core', () => ({
  invoke: (cmd: string, args?: unknown) => {
    calls.push(`invoke:${cmd}`);
    invokeArgs.push({ cmd, args });
    return invokeImpl(cmd, args);
  },
}));
vi.mock('@tauri-apps/api/event', () => ({
  listen: (event: string, cb: (ev: { payload: unknown }) => void) => {
    calls.push(`listen:${event}`);
    return listenImpl(event, cb);
  },
}));

import { bannerVisible, updatesStore, type UpdateState } from './updates.svelte';

const IDLE: UpdateState = {
  status: 'idle',
  current: '',
  latest: null,
  selfUpdate: false,
  htmlUrl: null,
  error: null,
  dismissed: false,
};
const POST = { needsOverlay: false, version: '0.4.1', notes: '', htmlUrl: 'https://example.com' };

describe('bannerVisible', () => {
  it('hides the banner while idle', () => {
    expect(bannerVisible(true, IDLE)).toBe(false);
  });

  it('shows the banner for available, downloading and error states', () => {
    expect(bannerVisible(true, { ...IDLE, status: 'available' })).toBe(true);
    expect(bannerVisible(true, { ...IDLE, status: 'downloading' })).toBe(true);
    expect(bannerVisible(true, { ...IDLE, status: 'error' })).toBe(true);
  });

  it('hides a dismissed update even when available', () => {
    expect(bannerVisible(true, { ...IDLE, status: 'available', dismissed: true })).toBe(false);
  });

  it('hides the banner when update checks are disabled', () => {
    expect(bannerVisible(false, { ...IDLE, status: 'available' })).toBe(false);
  });

  it('hides the banner when state failed to load (null)', () => {
    expect(bannerVisible(true, null)).toBe(false);
  });
});

describe('updatesStore', () => {
  beforeEach(() => {
    calls.length = 0;
    invokeArgs.length = 0;
    updatesStore.state = { ...IDLE };
    updatesStore.postUpdate = null;
    updatesStore.demoKind = null;
    invokeImpl = async (cmd) => {
      if (cmd === 'get_update_state') {
        return { ...IDLE, status: 'available', current: '0.4.1', latest: '0.4.2' };
      }
      if (cmd === 'get_post_update_state') return { ...POST };
      if (cmd === 'start_update' || cmd === 'dismiss_update' || cmd === 'mark_notes_seen') {
        return undefined;
      }
      throw new Error(`unexpected command ${cmd}`);
    };
    listenImpl = async () => () => {};
  });

  it('registers the event listener before loading the initial state', async () => {
    await updatesStore.init();
    expect(calls[0]).toBe('listen:sandbox-it://update-state');
    expect(calls.indexOf('invoke:get_update_state')).toBeGreaterThan(0);
  });

  it('loads update state and post-update info on init', async () => {
    await updatesStore.init();
    expect(updatesStore.state.latest).toBe('0.4.2');
    expect(updatesStore.postUpdate?.version).toBe('0.4.1');
  });

  it('applies event payloads to state', async () => {
    let handler: ((ev: { payload: unknown }) => void) | undefined;
    listenImpl = async (_event, cb) => {
      handler = cb;
      return () => {};
    };
    await updatesStore.init();
    handler?.({ payload: { ...IDLE, status: 'error', error: 'boom' } });
    expect(updatesStore.state.status).toBe('error');
    expect(updatesStore.state.error).toBe('boom');
  });

  it('startUpdate records failures on the state', async () => {
    invokeImpl = async (cmd) => {
      if (cmd === 'start_update') throw new Error('install failed');
      throw new Error(`unexpected command ${cmd}`);
    };
    await updatesStore.startUpdate();
    expect(updatesStore.state.error).toBe('Error: install failed');
  });

  it('markNotesSeen clears the overlay and persists', async () => {
    updatesStore.postUpdate = { ...POST, needsOverlay: true };
    await updatesStore.markNotesSeen();
    expect(updatesStore.postUpdate).toBeNull();
    expect(calls).toContain('invoke:mark_notes_seen');
  });

  it('demo applies the injected state', async () => {
    invokeImpl = async (cmd) => {
      if (cmd === 'demo_update') {
        return { ...IDLE, status: 'available', current: '0.4.1', latest: '0.4.9' };
      }
      throw new Error(`unexpected command ${cmd}`);
    };
    await updatesStore.demo('available');
    expect(updatesStore.state.status).toBe('available');
    expect(updatesStore.state.latest).toBe('0.4.9');
    expect(updatesStore.demoKind).toBe('available');
  });

  it('serializes demo transitions in call order', async () => {
    invokeImpl = async (cmd, args) => {
      if (cmd === 'demo_update') {
        const kind = (args as { kind: 'available' | 'error' | null }).kind;
        if (kind === 'error') return { ...IDLE, status: 'error', error: 'demo' };
        return { ...IDLE, status: 'available' };
      }
      throw new Error(`unexpected command ${cmd}`);
    };
    const first = updatesStore.demo('available');
    const second = updatesStore.demo('error');
    await Promise.all([first, second]);
    expect(updatesStore.state.status).toBe('error');
    const kinds = invokeArgs
      .filter((call) => call.cmd === 'demo_update')
      .map((call) => (call.args as { kind: string | null }).kind);
    expect(kinds).toEqual(['available', 'error']);
  });

  it('stopDemo resumes the real check', async () => {
    invokeImpl = async (cmd) => {
      if (cmd === 'demo_update') return { ...IDLE, status: 'checking' };
      throw new Error(`unexpected command ${cmd}`);
    };
    await updatesStore.stopDemo();
    expect(calls).toContain('invoke:demo_update');
    expect(updatesStore.state.status).toBe('checking');
  });

  it('showDemoNotes arms the overlay without persisting', async () => {
    updatesStore.state = { ...IDLE, current: '0.4.1' };
    updatesStore.showDemoNotes();
    expect(updatesStore.postUpdate?.needsOverlay).toBe(true);
    expect(updatesStore.postUpdate?.version).toBe('0.4.1');
    expect(updatesStore.postUpdate?.notes.length).toBeGreaterThan(0);
    expect(calls.length).toBe(0);
  });

  it('demo release notes overlay never persists', async () => {
    updatesStore.showDemoNotes();
    await updatesStore.markNotesSeen();
    expect(updatesStore.postUpdate).toBeNull();
    expect(calls.length).toBe(0);

    updatesStore.postUpdate = { needsOverlay: true, version: '9.9.9', notes: 'x', htmlUrl: 'y' };
    await updatesStore.markNotesSeen();
    expect(calls).toContain('invoke:mark_notes_seen');
  });
});