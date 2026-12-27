import { listen } from '@tauri-apps/api/event';
import {
  demoUpdate,
  dismissUpdate,
  getPostUpdateState,
  getUpdateState,
  markNotesSeen,
  startUpdate,
} from '$lib/api/updates';

export type UpdateStatus = 'idle' | 'checking' | 'available' | 'downloading' | 'error';

export interface UpdateState {
  status: UpdateStatus;
  current: string;
  latest: string | null;
  selfUpdate: boolean;
  htmlUrl: string | null;
  error: string | null;
  dismissed: boolean;
}

export interface PostUpdateState {
  needsOverlay: boolean;
  version: string;
  notes: string;
  htmlUrl: string;
}

/** Whether the update banner should render for the given settings flag and state. */
export function bannerVisible(updateChecks: boolean, state: UpdateState | null): boolean {
  return (
    updateChecks &&
    state !== null &&
    !state.dismissed &&
    (state.status === 'available' || state.status === 'downloading' || state.status === 'error')
  );
}

const IDLE_STATE: UpdateState = {
  status: 'idle',
  current: '',
  latest: null,
  selfUpdate: false,
  htmlUrl: null,
  error: null,
  dismissed: false,
};

class UpdatesStore {
  state = $state<UpdateState>({ ...IDLE_STATE });
  postUpdate = $state<PostUpdateState | null>(null);
  demoKind = $state<'available' | 'error' | null>(null);

  // Serializes demo transitions so concurrent invokes apply in call order.
  private demoQueue: Promise<void> = Promise.resolve();
  // Tracks whether the current overlay came from showDemoNotes (never persisted).
  private demoNotes = false;

  /** Subscribes first, then loads the current state; returns the unlisten fn. */
  async init(): Promise<() => void> {
    const unlisten = await listen<UpdateState>('sandbox-it://update-state', (event) => {
      this.state = event.payload;
    }).catch(() => () => {});
    try {
      this.state = await getUpdateState();
      this.postUpdate = await getPostUpdateState();
    } catch {
      // Keep idle defaults outside Tauri or when loading fails.
    }
    return unlisten;
  }

  async startUpdate(): Promise<void> {
    try {
      await startUpdate();
    } catch (err) {
      this.state = { ...this.state, error: String(err) };
    }
  }

  async dismiss(): Promise<void> {
    try {
      await dismissUpdate();
    } catch (err) {
      this.state = { ...this.state, error: String(err) };
    }
  }

  /** Closes the release-notes overlay and pins the version so it shows once. */
  async markNotesSeen(): Promise<void> {
    this.postUpdate = null;
    if (this.demoNotes) {
      this.demoNotes = false;
      return;
    }
    try {
      await markNotesSeen();
    } catch (err) {
      console.warn('Failed to mark release notes seen', err);
    }
  }

  /** Dev-only: inject a mock state through the real emit path. */
  async demo(kind: 'available' | 'error'): Promise<void> {
    this.demoKind = kind;
    this.demoQueue = this.demoQueue.then(async () => {
      try {
        this.state = await demoUpdate(kind);
      } catch (err) {
        this.demoKind = null;
        this.state = { ...this.state, error: String(err) };
      }
    });
    await this.demoQueue;
  }

  /** Dev-only: clear the mock and resume the real check. */
  async stopDemo(): Promise<void> {
    this.demoKind = null;
    this.demoQueue = this.demoQueue.then(async () => {
      try {
        this.state = await demoUpdate(null);
      } catch (err) {
        this.demoKind = null;
        this.state = { ...this.state, error: String(err) };
      }
    });
    await this.demoQueue;
  }

  /** Dev-only: arm the release-notes overlay with mock content. */
  showDemoNotes(): void {
    this.demoNotes = true;
    this.postUpdate = {
      needsOverlay: true,
      version: this.state.current || '0.4.1',
      notes: 'Demo release notes:\n- Mock change one\n- Mock change two',
      htmlUrl: 'https://github.com/bramvanoploo/sandbox-it/releases',
    };
  }
}

export const updatesStore = new UpdatesStore();