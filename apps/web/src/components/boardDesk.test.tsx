// @vitest-environment jsdom
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { setLanguage } from '../i18n';
import { actWords, setDeskActor } from '../net/desk';
import type { BoardTaskModel } from '../net/view';
import { DeskChips, checklistCount, spanText } from './BoardDesk';
import { DeskPanel } from './BoardDeskPanel';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLElement;
let root: Root;
beforeEach(() => { setLanguage('en'); host = document.createElement('div'); document.body.append(host); root = createRoot(host); });
afterEach(() => { act(() => root.unmount()); host.remove(); setDeskActor(undefined); });

const mark = { by: 'a2', atMs: 1, proof: 'npm test' };
const task = (over: Partial<BoardTaskModel> = {}): BoardTaskModel => ({
  id: 'p/t-1', taskId: 't-1', title: 'Run the suite', status: 'claimed', owner: 'codex · teal', ownerId: 'a2',
  desk: {
    wait: { approval: true, summary: 'All green', sinceMs: Date.now() - 5 * 60_000, agentId: 'a2', refs: [] },
    checklist: [{ text: 'Tests pass', done: mark, reviewer: mark, leader: mark }, { text: 'Docs', done: mark }],
    notes: [{ atMs: Date.now() - 60_000, by: 'person', text: 'Looks good' }],
    clock: { claimedSinceMs: Date.now() - 90 * 60_000, returns: 2 },
    reviewerNeeded: true,
  },
  ...over,
});

describe('ADR-0194: a machine board card desk', () => {
  it('says a span in minutes, hours or days', () => {
    expect(spanText(5 * 60_000)).toBe('5 min');
    expect(spanText(90 * 60_000)).toBe('1 h 30 min');
    expect(spanText(26 * 3_600_000)).toBe('1 d 2 h');
  });

  it('counts an item only when everyone it needs checked it', () => {
    expect(checklistCount(task().desk!)).toEqual({ done: 1, total: 2 });
    expect(checklistCount({ ...task().desk!, reviewerNeeded: false, checklist: [{ text: 'x', done: mark, leader: mark }] })).toEqual({ done: 1, total: 1 });
  });

  it('shows on the card that it waits for you, how long it is held, its checklist and its returns', () => {
    act(() => root.render(<ul><DeskChips task={task()} /></ul>));
    expect(host.querySelector('[data-desk-wait]')?.textContent).toContain('Waits for you to accept it');
    expect(host.querySelector('[data-desk-held]')?.textContent).toContain('1 h 30 min');
    expect(host.querySelector('[data-desk-checklist]')?.textContent).toBe('1/2');
    expect(host.querySelector('[data-desk-returns]')?.textContent).toBe('Came back 2 times');
  });

  it('approves and rejects through the signed actor, a rejection only with a reason, and names the holder', async () => {
    const actor = vi.fn(async () => {});
    setDeskActor(actor);
    act(() => root.render(<DeskPanel task={task()} node="build" projectId="p" />));
    expect(host.textContent).toContain('codex · teal finished this card');
    const buttons = [...host.querySelectorAll('button')];
    const reject = buttons.find(b => b.textContent === 'Reject') as HTMLButtonElement;
    expect(reject.disabled).toBe(true);
    await act(async () => { (buttons.find(b => b.textContent === 'Approve') as HTMLButtonElement).click(); });
    expect(actor).toHaveBeenCalledWith('build', 'p', 't-1', { decide: { approve: true, reason: '' } });
  });

  it('is read-only without an actor', () => {
    act(() => root.render(<DeskPanel task={task()} node="build" projectId="p" />));
    expect([...host.querySelectorAll('button')].some(b => b.textContent === 'Approve')).toBe(false);
    expect(host.textContent).toContain('Looks good');
  });

  it('signs the same words the machine reads', () => {
    expect(actWords({ decide: { approve: false, reason: 'no' } })).toEqual(['reject', 'no']);
    expect(actWords({ addItems: { items: ['a', 'b'] } })).toEqual(['add', 'a\nb']);
    expect(actWords({ removeItem: 2 })).toEqual(['remove', '2']);
  });
});
