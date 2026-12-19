import type { DiscoveredApp } from '$lib/types/discovery';
import type { AppCategory } from '$lib/types/profile';

const BROWSER_RE = /\b(firefox|chromium|chrome|brave|vivaldi|zen|librewolf|epiphany|safari)\b/i;
const SYSTEM_RE = /\b(disks|gnome-disks|gparted|baobab|system monitor|activity monitor|disk utility|system settings|keychain access|btop|htop|blueman|pavucontrol|nautilus|dolphin|thunar)\b/i;
const VIDEO_RE = /\b(obs|kdenlive|blender|shotcut|gimp|inkscape|davinci|handbrake)\b/i;
const AUDIO_RE = /\b(audacity|ardour|reaper|bitwig|lmms|qjackctl|carla|music)\b/i;
const AI_AGENT_RE =
  /\b(antigravity|agentic|omarchy-agent|claude|opencode|codex|aider|goose|cursor|windsurf|cline|kiro)\b/i;
const PRODUCTIVITY_RE = /\b(obsidian|libreoffice|slack|discord|signal|telegram|thunderbird|element|notion|mail|calendar|notes|reminders|contacts|facetime)\b/i;
const DESKTOP_UTILITY_RE = /\b(calculator|gnome-calculator|evince|okular|loupe|eog|file-roller|ark|textedit|font book|preview|dictionary)\b/i;

function commandBasename(cmd: string): string {
  const clean = cmd.trim().replace(/\/+$/, '');
  const idx = clean.lastIndexOf('/');
  return idx >= 0 ? clean.slice(idx + 1) : clean;
}

function hasAny(haystack: Set<string>, needles: string[]): boolean {
  return needles.some((n) => haystack.has(n));
}

export function suggestCategoryForApp(app: DiscoveredApp): AppCategory | null {
  const cats = new Set(app.categories.map((c) => c.trim().toLowerCase()));
  const keywords = app.keywords.map((k) => k.trim().toLowerCase());
  const mimes = app.mimeTypes.map((m) => m.trim().toLowerCase());
  const nameAndCmd = `${app.name} ${commandBasename(app.command)}`;
  const agentSearchText = [app.name, commandBasename(app.command), app.comment ?? '', ...app.args].join(' ');

  if (cats.has('webbrowser') || BROWSER_RE.test(nameAndCmd)) {
    return 'web-browser';
  }

  if (
    hasAny(cats, [
      'system',
      'settings',
      'hardwaresettings',
      'monitor',
      'filesystem',
      'filemanager',
      'packagemanager',
    ]) ||
    keywords.some((k) =>
      ['disk', 'partition', 'drive', 'smart', 'system monitor', 'gparted', 'bluetooth'].includes(k),
    ) ||
    SYSTEM_RE.test(nameAndCmd)
  ) {
    return 'system-utility';
  }

  if (
    hasAny(cats, ['video', 'graphics', '3dgraphics', 'rastergraphics', 'vectorgraphics']) ||
    VIDEO_RE.test(nameAndCmd) ||
    mimes.some((m) => m.startsWith('video/'))
  ) {
    return 'video-creative';
  }

  if (
    hasAny(cats, ['audio', 'music', 'midi', 'mixer', 'sequencer']) ||
    AUDIO_RE.test(nameAndCmd) ||
    mimes.some((m) => m.startsWith('audio/'))
  ) {
    return 'audio-production';
  }

  if (cats.has('audiovideo')) {
    return 'video-creative';
  }

  if (AI_AGENT_RE.test(agentSearchText) || hasAny(cats, ['development', 'ide'])) {
    return 'ai-agent';
  }

  if (
    hasAny(cats, [
      'office',
      'instantmessaging',
      'chat',
      'email',
      'wordprocessor',
      'spreadsheet',
      'presentation',
      'calendar',
    ]) ||
    PRODUCTIVITY_RE.test(nameAndCmd)
  ) {
    return 'productivity-chat';
  }

  if (app.terminal) {
    return 'cli-tool';
  }

  if (
    hasAny(cats, [
      'utility',
      'accessories',
      'calculator',
      'viewer',
      'documentviewer',
      'texteditor',
      'archiving',
    ]) ||
    DESKTOP_UTILITY_RE.test(nameAndCmd)
  ) {
    return 'desktop-utility';
  }

  return null;
}
