import { useEffect, useState } from 'react';
import { t } from '../i18n';
import type { agora } from '../gen/agora.js';
import { hubNow } from '../net/hubClock';
import { useDeskActor, type DeskAct } from '../net/desk';
import { visible } from '../net/hidden';
import type { BoardModel, BoardTaskModel } from '../net/view';
import { Button } from './kit';
import { Icon } from './Icon';
import { STAGE_TODO } from './boardColumns';

// ADR-0194 (fork): what a machine keeps beside a card of its own board, shown to the owner: whether the card waits on them (a question
// or an approval), how long it has been held, its closing checklist with who checked each item, and its conversation. The owner approves
// or rejects a wait, writes on the card and changes its checklist here; the machine checks each act's signature.

type Desk = agora.v1.TaskDesk.$Properties;
type Item = agora.v1.TaskDeskItem.$Properties;

const MINUTE = 60_000;

/** Now, from the hub's clock, once a minute. */
function useMinute(): number {
  const [now, setNow] = useState(hubNow);
  useEffect(() => { const id = setInterval(() => setNow(hubNow()), MINUTE); return () => clearInterval(id); }, []);
  return now;
}

/** A span of time as the card says it: minutes below an hour, hours and minutes below a day, then days and hours. */
export function spanText(ms: number): string {
  const minutes = Math.max(0, Math.floor(ms / MINUTE));
  if (minutes < 60) return t('desk-span-minutes', { minutes });
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return t('desk-span-hours', { hours, minutes: minutes % 60 });
  return t('desk-span-days', { days: Math.floor(hours / 24), hours: hours % 24 });
}

const num = (v: unknown): number => Number(v ?? 0) || 0;

/** Whether an item is checked by everyone it needs: the holder, the reviewer (where the team has one) and the leader. */
export function itemComplete(item: Item, reviewerNeeded: boolean): boolean {
  return !!item.done && !!item.leader && (!reviewerNeeded || !!item.reviewer);
}

export function checklistCount(desk: Desk): { done: number; total: number } {
  const items = desk.checklist ?? [];
  return { done: items.filter(i => itemComplete(i, !!desk.reviewerNeeded)).length, total: items.length };
}

/** The time since the current holder took the card, when someone holds it. */
function heldFor(desk: Desk, now: number): number | undefined {
  const since = num(desk.clock?.claimedSinceMs);
  return since > 0 ? now - since : undefined;
}

/** The card's own signs: it waits on you, how long it has been held, its checklist and how often it came back. */
export function DeskChips({ task }: { task: BoardTaskModel }) {
  const now = useMinute();
  const desk = task.desk;
  if (!desk) return null;
  const held = task.status === 'claimed' ? heldFor(desk, now) : undefined;
  const { done, total } = checklistCount(desk);
  const returns = num(desk.clock?.returns);
  return <>
    {desk.wait && <span className="inline-flex items-center gap-1 rounded-xs border border-needs-you/60 px-1.5 text-xs text-needs-you" data-desk-wait="">
      <Icon name="bell" className="size-3" />{t(desk.wait.approval ? 'desk-waits-approval' : 'desk-waits-you')}
    </span>}
    {held !== undefined && <span className="kit-tag gap-1 tabular-nums" data-desk-held="" title={t('desk-held-help')}>
      <Icon name="clock" className="size-3" />{spanText(held)}
    </span>}
    {total > 0 && <span className={`kit-tag gap-1 tabular-nums ${done === total ? 'text-finished' : ''}`} data-desk-checklist="" title={t('desk-checklist-help')}>
      <Icon name="check" className="size-3" />{t('desk-checklist-count', { done, total })}
    </span>}
    {returns > 0 && <span className="kit-tag" data-desk-returns="">{t('desk-returns', { count: returns })}</span>}
  </>;
}

/** Who wrote or checked something on the card, as the board says them: the person, their bot, the card's holder by name. */
function whoOf(task: BoardTaskModel, id: string): string {
  if (id === 'person') return t('desk-by-you');
  if (id === 'telegram') return t('desk-by-telegram');
  return visible(id && id === task.ownerId && task.owner ? task.owner : id);
}

function Mark({ label, mark, who }: { label: string; mark?: agora.v1.TaskDeskMark.$Properties | null; who: (id: string) => string }) {
  return <span className={`inline-flex items-center gap-0.5 text-xs ${mark ? 'text-finished' : 'text-muted'}`}
    title={mark ? t('desk-mark-by', { who: who(mark.by ?? ''), text: visible(mark.proof ?? '') }) : t('desk-mark-not-yet')}>
    {mark ? <Icon name="check" className="size-3" /> : <span aria-hidden className="inline-block size-1.5 rounded-full bg-current" />}{label}
  </span>;
}

/** The card's desk in its details: the wait and its decision, the checklist, the conversation. */
export function DeskPanel({ task, node, projectId }: { task: BoardTaskModel; node?: string; projectId: string }) {
  const actor = useDeskActor();
  const now = useMinute();
  const [reason, setReason] = useState('');
  const [note, setNote] = useState('');
  const [item, setItem] = useState('');
  const [busy, setBusy] = useState(false);
  const [failed, setFailed] = useState(false);
  const desk = task.desk;
  if (!desk || !task.taskId) return null;
  const taskId = task.taskId;
  const who = (id: string) => whoOf(task, id);
  const act = node && actor ? async (a: DeskAct, after?: () => void) => {
    setBusy(true); setFailed(false);
    try { await actor(node, projectId, taskId, a); after?.(); } catch { setFailed(true); } finally { setBusy(false); }
  } : undefined;
  const clock = desk.clock;
  const held = heldFor(desk, now);
  const wait = desk.wait;
  const items = desk.checklist ?? [];
  const { done, total } = checklistCount(desk);
  return <section className="grid gap-3" data-desk-panel="" aria-label={t('desk-title')}>
    {wait && <div className="grid gap-2 rounded-s border border-needs-you/60 p-3">
      <strong className="text-sm text-needs-you">{t(wait.approval ? 'desk-waits-approval-long' : 'desk-waits-you-long', { agent: who(wait.agentId ?? '') })}</strong>
      {(wait.approval ? wait.summary : wait.reason) && <p dir="auto" className="m-0 whitespace-pre-wrap text-sm wrap-anywhere">{visible((wait.approval ? wait.summary : wait.reason) ?? '')}</p>}
      {!!wait.refs?.length && <ul className="m-0 grid gap-0.5 ps-4 text-caption text-muted">{wait.refs.map(r => <li key={r} dir="ltr" className="font-mono wrap-anywhere">{visible(r)}</li>)}</ul>}
      <span className="text-caption text-muted">{t('desk-waiting-for', { time: spanText(now - num(wait.sinceMs)) })}</span>
      {act && <div className="grid gap-2">
        <input className="kit-input" value={reason} maxLength={500} placeholder={t('desk-reason-placeholder')} aria-label={t('desk-reason')} onChange={e => setReason(e.target.value)} />
        <div className="flex flex-wrap gap-2">
          <Button variant="primary" disabled={busy} onClick={() => act({ decide: { approve: true, reason: reason.trim() } }, () => setReason(''))}>{t('desk-approve')}</Button>
          <Button disabled={busy || !reason.trim()} title={reason.trim() ? undefined : t('desk-reject-needs-reason')}
            onClick={() => act({ decide: { approve: false, reason: reason.trim() } }, () => setReason(''))}>{t('desk-reject')}</Button>
        </div>
      </div>}
    </div>}
    <div className="flex flex-wrap gap-x-4 gap-y-1 text-caption text-muted" data-desk-clock="">
      {held !== undefined && <span>{t('desk-held-for', { time: spanText(held) })}</span>}
      {num(clock?.claimedMs) > 0 && <span>{t('desk-time-working', { time: spanText(num(clock?.claimedMs)) })}</span>}
      {num(clock?.waitingMs) > 0 && <span>{t('desk-time-waiting', { time: spanText(num(clock?.waitingMs)) })}</span>}
      {num(clock?.reviewMs) > 0 && <span>{t('desk-time-review', { time: spanText(num(clock?.reviewMs)) })}</span>}
      {num(clock?.returns) > 0 && <span>{t('desk-returns', { count: num(clock?.returns) })}</span>}
    </div>
    <div className="grid gap-2">
      <h3 className="m-0 text-sm font-semibold">{total ? t('desk-checklist-title-count', { done, total }) : t('desk-checklist-title')}</h3>
      {items.length === 0 && <p className="m-0 text-caption text-muted">{t('desk-checklist-empty')}</p>}
      {items.length > 0 && <ol className="m-0 grid gap-1 ps-5" data-desk-items="">
        {items.map((i, n) => <li key={n} className="text-sm">
          <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
            <span dir="auto" className={`min-w-0 wrap-anywhere ${itemComplete(i, !!desk.reviewerNeeded) ? 'text-muted line-through' : ''}`}>{visible(i.text ?? '')}</span>
            <Mark label={t('desk-mark-done')} mark={i.done} who={who} />
            {desk.reviewerNeeded && <Mark label={t('desk-mark-reviewer')} mark={i.reviewer} who={who} />}
            <Mark label={t('desk-mark-leader')} mark={i.leader} who={who} />
            {act && <button type="button" className="text-xs text-muted underline" disabled={busy} onClick={() => act({ removeItem: n })}>{t('desk-item-remove')}</button>}
          </div>
        </li>)}
      </ol>}
      {act && <form className="flex gap-2" onSubmit={e => { e.preventDefault(); const text = item.trim(); if (text) void act({ addItems: { items: [text] } }, () => setItem('')); }}>
        <input className="kit-input min-w-0 flex-1" value={item} maxLength={200} placeholder={t('desk-item-placeholder')} aria-label={t('desk-item-add')} onChange={e => setItem(e.target.value)} />
        <Button type="submit" disabled={busy || !item.trim()}>{t('desk-item-add')}</Button>
      </form>}
    </div>
    <div className="grid gap-2">
      <h3 className="m-0 text-sm font-semibold">{t('desk-notes-title')}</h3>
      {(desk.notes ?? []).length === 0 && <p className="m-0 text-caption text-muted">{t('desk-notes-empty')}</p>}
      {(desk.notes ?? []).length > 0 && <ul className="m-0 grid max-h-64 list-none gap-2 overflow-auto p-0" data-desk-notes="">
        {(desk.notes ?? []).map((n, k) => <li key={k} className="grid gap-0.5 rounded-s bg-surface-0 px-2 py-1">
          <span className="text-caption text-muted">{t('desk-note-by', { who: who(n.by ?? ''), time: spanText(now - num(n.atMs)) })}</span>
          <span dir="auto" className="whitespace-pre-wrap text-sm wrap-anywhere">{visible(n.text ?? '')}</span>
        </li>)}
      </ul>}
      {act && <form className="grid gap-2" onSubmit={e => { e.preventDefault(); const text = note.trim(); if (text) void act({ note: text }, () => setNote('')); }}>
        <textarea className="kit-input min-h-16" value={note} maxLength={4096} placeholder={t('desk-note-placeholder')} aria-label={t('desk-note-add')} onChange={e => setNote(e.target.value)} />
        <div><Button type="submit" disabled={busy || !note.trim()}>{t('desk-note-add')}</Button></div>
      </form>}
    </div>
    {failed && <p role="alert" className="m-0 text-sm text-danger">{t('desk-failed')}</p>}
  </section>;
}

const PRIORITY_ORDER = (task: BoardTaskModel) => -(task.fields?.priority ?? 0);

/** The top of a machine board: the cards that wait on you first, then what comes next (To do, then by priority). */
export function DeskStrip({ board, onOpen }: { board: BoardModel; onOpen: (task: BoardTaskModel, trigger: HTMLElement) => void }) {
  const waiting = board.tasks.filter(task => task.desk?.wait && task.status !== 'done');
  const next = board.tasks
    .filter(task => task.status === 'open' && !task.desk?.wait)
    .sort((a, b) => Number(b.fields?.stage === STAGE_TODO) - Number(a.fields?.stage === STAGE_TODO) || PRIORITY_ORDER(a) - PRIORITY_ORDER(b))
    .slice(0, 3);
  if (!board.tasks.some(task => task.desk)) return null;
  const chip = (task: BoardTaskModel, tone: string) => <button key={task.id} type="button" onClick={e => onOpen(task, e.currentTarget)}
    className={`inline-flex max-w-72 items-center gap-1 rounded-s border px-2 py-0.5 text-sm ${tone}`} title={visible(task.title)}>
    <span className="min-w-0 truncate" dir="auto">{visible(task.title) || t('board-task-untitled')}</span>
  </button>;
  return <div className="grid gap-1 border-b border-line px-3 py-2" data-desk-strip="">
    <div className="flex flex-wrap items-center gap-2">
      <strong className="text-sm text-needs-you">{t('desk-strip-waiting', { count: waiting.length })}</strong>
      {waiting.length === 0 && <span className="text-caption text-muted">{t('desk-strip-none')}</span>}
      {waiting.map(task => chip(task, 'border-needs-you/60 text-needs-you'))}
    </div>
    {next.length > 0 && <div className="flex flex-wrap items-center gap-2">
      <span className="text-caption text-muted">{t('desk-strip-next')}</span>
      {next.map(task => chip(task, 'border-line text-ink'))}
    </div>}
  </div>;
}
