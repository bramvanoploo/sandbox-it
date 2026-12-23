import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

export type UpdateStatus = 'idle' | 'checking' | 'available' | 'downloading' | 'error';

export interface UpdateState {
  status: UpdateStatus;
  current: string;
  latest: string | null;
  selfUpdate: boolean;
  htmlUrl: string | null;
  notes: string | null;
  error: string | null;
  dismissed: boolean;
}

export interface PostUpdateState {
  needsOverlay: boolean;
  version: string;
  notes: string;
  htmlUrl: string;
}

const IDLE_STATE: UpdateState = {
  status: 'idle',
  current: '',
  latest: null,
  selfUpdate: false,
  htmlUrl: null,
  notes: null,
  error: null,
  dismissed: false,
};

class UpdatesStore {
  state = $state<UpdateState>({ ...IDLE_STATE });
  postUpdate = $state<PostUpdateState | null>(null);

  /** Loads the current state and subscribes to updates; returns the unlisten fn. */
  async init(): Promise<() => void> {
    try {
      this.state = await invoke<UpdateState>('get_update_state');
      this.postUpdate = await invoke<PostUpdateState>('get_post_update_state');
    } catch {
      // Keep idle defaults outside Tauri or when loading fails.
    }
    return listen<UpdateState>('sandbox-it://update-state', (event) => {
      this.state = event.payload;
    }).catch(() => () => {});
  }

  async startUpdate(): Promise<void> {
    try {
      await invoke('start_update');
    } catch (err) {
      this.state = { ...this.state, error: String(err) };
    }
  }

  async dismiss(): Promise<void> {
    try {
      await invoke('dismiss_update');
    } catch (err) {
      this.state = { ...this.state, error: String(err) };
    }
  }

  /** Closes the release-notes overlay and pins the version so it shows once. */
  async markNotesSeen(): Promise<void> {
    this.postUpdate = null;
    try {
      await invoke('mark_notes_seen');
    } catch (err) {
      console.warn('Failed to mark release notes seen', err);
    }
  }
}

export const updatesStore = new UpdatesStore();