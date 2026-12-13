// @vitest-environment jsdom
// The start window's folder explorer: a place to walk through, by pointer and by keyboard, on every system's kind of path.
import { act, useState } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { setLanguage } from '../i18n';
import { parentPath, pathCrumbs } from '../net/directory';
import { FolderBrowser } from './FolderBrowser';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLElement;
let root: Root;
beforeEach(() => { setLanguage('en'); host = document.createElement('div'); document.body.append(host); root = createRoot(host); });
afterEach(() => { act(() => root.unmount()); host.remove(); });

const TREE: Record<string, string[]> = { '/home/dev': ['api', 'docs', 'web'], '/home/dev/docs': [], '/home/dev/web': ['src'], '/home': ['dev'], '/': ['home'] };
const listing = (path: string) => ({ path, parent: parentPath(path), entries: (TREE[path] ?? []).map((name) => ({ name, isGit: name === 'web' })), truncated: false });
const opened = vi.fn();
function Walk() {
  const [path, setPath] = useState('/home/dev');
  return <FolderBrowser listing={listing(path)} busy={false} onOpen={(p) => { opened(p); setPath(p || '/home/dev'); }} />;
}
const rows = () => [...host.querySelectorAll<HTMLButtonElement>('.folder-browser__list button')];
const trail = () => [...host.querySelectorAll('.folder-browser__trail button')].map((b) => b.textContent);
const key = (k: string) => act(() => { (document.activeElement ?? document.body).dispatchEvent(new KeyboardEvent('keydown', { key: k, bubbles: true, cancelable: true })); });
const click = (el: Element | null | undefined) => { if (!el) throw new Error('missing element'); act(() => { (el as HTMLElement).click(); }); };

describe('the folder explorer', () => {
  beforeEach(() => { opened.mockClear(); act(() => root.render(<Walk />)); });

  it('says where one is, opens a folder, and goes back by any part of the path', () => {
    expect(trail()).toEqual(['/', 'home', 'dev']);
    click(rows().find((r) => r.textContent?.startsWith('web')));
    expect(opened).toHaveBeenLastCalledWith('/home/dev/web');
    expect(trail()).toEqual(['/', 'home', 'dev', 'web']);
    click([...host.querySelectorAll('.folder-browser__trail button')][1]);
    expect(opened).toHaveBeenLastCalledWith('/home');
    click(host.querySelector('[aria-label="Home folder"], .folder-browser__bar button:nth-of-type(2)'));
    expect(opened).toHaveBeenLastCalledWith('');
  });

  it('is one stop for Tab; the arrows move and open, back lands on the folder just left, a letter finds the next one', () => {
    expect(rows().map((r) => r.tabIndex)).toEqual([0, -1, -1]);
    act(() => rows()[0]!.focus());
    key('ArrowDown');
    expect(document.activeElement).toBe(rows()[1]);
    key('w');
    expect(document.activeElement).toBe(rows()[2]);
    key('ArrowRight');
    expect(trail().at(-1)).toBe('web');
    expect(document.activeElement).toBe(rows()[0]);
    key('ArrowLeft');
    expect(trail().at(-1)).toBe('dev');
    expect(document.activeElement?.textContent).toContain('web');
  });

  it('says a folder without folders is empty, and keeps the keyboard there', () => {
    act(() => rows()[1]!.focus());
    key('ArrowRight');
    expect(rows()).toHaveLength(0);
    expect(host.querySelector('.folder-browser__empty')).not.toBeNull();
    key('Backspace');
    expect(trail().at(-1)).toBe('dev');
  });
});

describe('the parts of a path', () => {
  it('are each a folder to go back to, on Unix, a Windows drive and a share', () => {
    expect(pathCrumbs('/home/dev').map((c) => c.path)).toEqual(['/', '/home', '/home/dev']);
    expect(pathCrumbs('C:\\Users\\dev').map((c) => c.path)).toEqual(['C:\\', 'C:\\Users', 'C:\\Users\\dev']);
    expect(pathCrumbs('\\\\nas\\work\\api').at(-1)).toEqual({ name: 'api', path: '\\\\nas\\work\\api' });
    expect(pathCrumbs('')).toEqual([]);
  });
});
