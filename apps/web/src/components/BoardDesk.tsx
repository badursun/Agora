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
export function useMinute(): number {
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

export const num = (v: unknown): number => Number(v ?? 0) || 0;

/** Whether an item is checked by everyone it needs: the holder, the reviewer (where the team has one) and the leader. */
export function itemComplete(item: Item, reviewerNeeded: boolean): boolean {
  return !!item.done && !!item.leader && (!reviewerNeeded || !!item.reviewer);
}

export function checklistCount(desk: Desk): { done: number; total: number } {
  const items = desk.checklist ?? [];
  return { done: items.filter(i => itemComplete(i, !!desk.reviewerNeeded)).length, total: items.length };
}

/** The time since the current holder took the card, when someone holds it. */
export function heldFor(desk: Desk, now: number): number | undefined {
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
