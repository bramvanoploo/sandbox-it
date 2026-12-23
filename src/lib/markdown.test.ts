import { describe, expect, it } from 'vitest';
import { renderNotes } from './markdown';

describe('renderNotes', () => {
  it('renders headings, lists, and inline code', () => {
    const html = renderNotes('## v0.4.2\n### Notes\n- signed self-update via `tauri-plugin-updater`');
    expect(html).toContain('<h2');
    expect(html).toContain('<h3');
    expect(html).toContain('<li');
    expect(html).toContain('<code');
  });

  it('escapes raw HTML so injected markup cannot run', () => {
    expect(renderNotes('<script>alert(1)</script>')).not.toContain('<script>');
  });

  it('rejects javascript: links', () => {
    expect(renderNotes('[x](javascript:alert(1))')).not.toMatch(/href="javascript:/);
  });
});