import { describe, expect, it } from 'vitest';
import { suggestCategoryForApp } from './category-detection';
import type { DiscoveredApp } from '$lib/types/discovery';

function mkApp(overrides: Partial<DiscoveredApp>): DiscoveredApp {
  return {
    id: 'test-app',
    name: 'Test App',
    command: '/usr/bin/test-app',
    args: [],
    icon: null,
    terminal: false,
    desktopFile: '/usr/share/applications/test-app.desktop',
    categories: [],
    keywords: [],
    mimeTypes: [],
    comment: null,
    macosLaunchBlocked: false,
    ...overrides,
  };
}

describe('suggestCategoryForApp', () => {
  it('detects Disks and system utilities via categories, keywords, and name', () => {
    const disks = mkApp({
      id: 'org.gnome.DiskUtility',
      name: 'Disks',
      command: 'gnome-disks',
      categories: ['GNOME', 'GTK', 'System'],
      keywords: ['disk', 'drive', 'partition', 'format'],
      comment: 'Manage Drives and Media',
    });
    expect(suggestCategoryForApp(disks)).toBe('system-utility');

    const disksUtilityOnly = mkApp({
      id: 'org.gnome.DiskUtility',
      name: 'Disks',
      command: 'gnome-disks',
      categories: ['Utility'],
      keywords: ['drive', 'partition'],
    });
    expect(suggestCategoryForApp(disksUtilityOnly)).toBe('system-utility');
  });

  it('detects browsers, audio production, video/creative, and productivity/chat', () => {
    expect(
      suggestCategoryForApp(
        mkApp({ name: 'Firefox', command: '/usr/lib/firefox/firefox', categories: ['Network', 'WebBrowser'] }),
      ),
    ).toBe('web-browser');

    expect(
      suggestCategoryForApp(
        mkApp({
          name: 'Audacity',
          command: 'audacity',
          categories: ['AudioVideo', 'Audio'],
          mimeTypes: ['audio/flac', 'audio/x-wav'],
        }),
      ),
    ).toBe('audio-production');

    expect(
      suggestCategoryForApp(
        mkApp({ name: 'OBS Studio', command: 'obs', categories: ['AudioVideo', 'Recorder'] }),
      ),
    ).toBe('video-creative');

    expect(
      suggestCategoryForApp(
        mkApp({ name: 'LibreOffice Writer', command: 'libreoffice', categories: ['Office', 'WordProcessor'] }),
      ),
    ).toBe('productivity-chat');

    expect(
      suggestCategoryForApp(
        mkApp({ name: 'Discord', command: 'discord', categories: ['Network', 'InstantMessaging'] }),
      ),
    ).toBe('productivity-chat');
  });

  it('detects general desktop utilities and terminal tools', () => {
    expect(
      suggestCategoryForApp(
        mkApp({ name: 'Calculator', command: 'gnome-calculator', categories: ['Utility', 'Calculator'] }),
      ),
    ).toBe('desktop-utility');

    expect(
      suggestCategoryForApp(
        mkApp({ name: 'htop', command: 'htop', terminal: true, categories: ['System', 'Monitor'] }),
      ),
    ).toBe('system-utility');

    expect(
      suggestCategoryForApp(
        mkApp({ name: 'OpenCode', command: 'opencode', terminal: true }),
      ),
    ).toBe('ai-agent');

    expect(
      suggestCategoryForApp(
        mkApp({ name: 'My Terminal Tool', command: 'mytool', terminal: true }),
      ),
    ).toBe('cli-tool');
  });

  it('detects Antigravity, agentic wrappers, and IDEs as ai-agent while keeping plain text editors desktop-utility', () => {
    expect(
      suggestCategoryForApp(
        mkApp({
          id: 'antigravity',
          name: 'Antigravity',
          command: '/usr/bin/antigravity',
          categories: ['Development'],
          comment: 'Antigravity - Agentic Desktop Application',
          mimeTypes: ['x-scheme-handler/antigravity'],
        }),
      ),
    ).toBe('ai-agent');

    expect(
      suggestCategoryForApp(
        mkApp({
          id: 'org.omarchy.agy',
          name: 'Antigravity',
          command: 'omarchy-agent',
          args: ['--agent', 'agy', '--app-id=org.omarchy.agy'],
          categories: ['Development'],
        }),
      ),
    ).toBe('ai-agent');

    expect(
      suggestCategoryForApp(
        mkApp({
          id: 'code',
          name: 'Visual Studio Code',
          command: '/usr/bin/code',
          categories: ['Utility', 'TextEditor', 'Development', 'IDE'],
        }),
      ),
    ).toBe('ai-agent');

    expect(
      suggestCategoryForApp(
        mkApp({
          id: 'org.gnome.TextEditor',
          name: 'Text Editor',
          command: 'gnome-text-editor',
          categories: ['Utility', 'TextEditor'],
        }),
      ),
    ).toBe('desktop-utility');
  });

  it('detects macOS system apps that lack category metadata', () => {
    expect(
      suggestCategoryForApp(
        mkApp({ name: 'Activity Monitor', command: '/System/Applications/Utilities/Activity Monitor.app/Contents/MacOS/Activity Monitor' }),
      ),
    ).toBe('system-utility');

    expect(
      suggestCategoryForApp(
        mkApp({ name: 'Calendar', command: '/System/Applications/Calendar.app/Contents/MacOS/Calendar' }),
      ),
    ).toBe('productivity-chat');

    expect(
      suggestCategoryForApp(
        mkApp({ name: 'TextEdit', command: '/System/Applications/TextEdit.app/Contents/MacOS/TextEdit' }),
      ),
    ).toBe('desktop-utility');

    expect(
      suggestCategoryForApp(
        mkApp({ name: 'Music', command: '/System/Applications/Music.app/Contents/MacOS/Music' }),
      ),
    ).toBe('audio-production');
  });

  it('returns null instead of guessing wrong when metadata is ambiguous', () => {
    expect(
      suggestCategoryForApp(
        mkApp({ name: 'Mystery App', command: '/opt/mystery/run', categories: [] }),
      ),
    ).toBeNull();
  });
});
