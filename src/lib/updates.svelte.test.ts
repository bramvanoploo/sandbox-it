import { beforeEach, describe, expect, it, vi } from 'vitest';

const calls: string[] = [];
let invokeImpl: (cmd: string) => Promise<unknown> = async () => undefined;
let listenImpl: (
  event: string,
  cb: (ev: { payload: unknown }) => void,
) => Promise<() => void> = async () => () => {};

vi.mock('@tauri-apps/api/core', () => ({
  invoke: (cmd: string) => {
    calls.push(`invoke:${cmd}`);
    return invokeImpl(cmd);
  },
}));
vi.mock('@tauri-apps/api/event', () => ({
  listen: (event: string, cb: (ev: { payload: unknown }) => void) => {
    calls.push(`listen:${event}`);
    return listenImpl(event, cb);
  },
}));

import { updatesStore, type UpdateState } from './updates.svelte';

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

describe('updatesStore', () => {
  beforeEach(() => {
    calls.length = 0;
    updatesStore.state = { ...IDLE };
    updatesStore.postUpdate = null;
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
});