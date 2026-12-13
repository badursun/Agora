// @vitest-environment jsdom
// Evidence audit M1.5, web round 3 (2026-12-13): the Clipboard tab's rows show a copy as the person decides on it, and a click pastes the
// raw text into a terminal, often an agent's. A program's OSC 52 offer holding a hidden character is refused (T106) because the person
// cannot see it; a copy made in the window (the person selects what a program printed) or another device's item holds the same characters
// (Tag characters U+E0041.. carry invisible text an agent reads; U+202E reorders what a person reads) and was drawn as it is.
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { setLanguage } from '../i18n';
import { registerClipboardTarget } from '../net/clipboardTarget';
import { copyHistory } from '../net/copyHistory';
import type { SharedEntry, SharedState } from '../net/sharedClipboard';
import { ClipboardPanel, type SharedView } from './ClipboardPanel';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLDivElement;
let root: Root;
const unregister: (() => void)[] = [];

function terminal(label: string, paste = vi.fn((_text: string, _refused: () => void) => true)) {
  const element = document.createElement('div');
  const field = document.createElement('textarea');
  element.append(field);
  document.body.append(element);
  element.getClientRects = () => [{}] as unknown as DOMRectList;
  unregister.push(registerClipboardTarget(element, paste, { label, machine: 'laptop', kind: 'terminal' }));
  return { field, paste };
}
const draw = () => act(() => root.render(<ClipboardPanel now={60_000} />));
const button = (name: RegExp) => [...host.querySelectorAll('button')].find((b) => name.test(b.textContent ?? '') || name.test(b.getAttribute('aria-label') ?? ''));

beforeEach(() => {
  setLanguage('en');
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
});
afterEach(() => {
  act(() => root.unmount());
  for (const off of unregister.splice(0)) off();
  copyHistory.setKeep(true);
  copyHistory.clear();
  document.body.replaceChildren();
});


const TAGS = String.fromCodePoint(0xe0069, 0xe0067, 0xe006e); // "ign" in Tag characters: invisible
const HIDDEN = /[\u202A-\u202E\u2066-\u2069\u200B-\u200F]|[\u{E0000}-\u{E007F}]/u;

describe('the Clipboard tab\'s rows and hidden characters (T139 drawing)', () => {
  it('draws a hidden or direction-changing character of a copy as its escape and still pastes the text as it is', async () => {
    const t1 = terminal('claude · amber');
    const text = `npm test\u202E ${TAGS}\u200B`;
    copyHistory.record(text);
    draw();
    const shown = host.querySelector('.clipboard-row__text')?.textContent ?? '';
    expect(shown).toContain('npm test');
    expect(shown).not.toMatch(HIDDEN);
    expect(shown).toContain('\\u{202e}');
    // The pasted bytes are the copy's own: only the picture changes.
    t1.field.focus();
    draw();
    await act(async () => { host.querySelector<HTMLButtonElement>('[data-clipboard-paste]')?.click(); });
    expect(t1.paste).toHaveBeenCalledWith(text, expect.any(Function));
  });
});
