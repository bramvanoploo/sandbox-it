import MarkdownIt from 'markdown-it';

// breaks: true matches GitHub's rendering of single newlines. html stays false
// (the default), so raw HTML in release notes is escaped and javascript: links
// are rejected — safe to inject via {@html}.
const md = new MarkdownIt({ breaks: true });

export function renderNotes(notes: string): string {
  return md.render(notes);
}