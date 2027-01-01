import DOMPurify from 'dompurify';
import { marked } from 'marked';

let hookRegistered = false;

function ensureLinkHook(): void {
  if (hookRegistered) return;
  hookRegistered = true;
  DOMPurify.addHook('afterSanitizeAttributes', (node) => {
    if (node.tagName !== 'A') return;
    const href = node.getAttribute('href')?.trim() ?? '';
    if (!/^https?:\/\//i.test(href)) {
      node.removeAttribute('href');
      node.removeAttribute('target');
      node.removeAttribute('rel');
      return;
    }
    node.setAttribute('target', '_blank');
    node.setAttribute('rel', 'noopener noreferrer');
  });
}

/** Renderiza Markdown para HTML sanitizado, restringindo links externos a http(s) em nova aba. */
export async function renderSafeMarkdown(text: string): Promise<string> {
  if (!text.trim()) return '';
  ensureLinkHook();
  const raw = await marked.parse(text);
  return DOMPurify.sanitize(raw);
}
