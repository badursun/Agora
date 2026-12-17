import { useState } from 'react';
import { t } from '../i18n';
import type { agora } from '../gen/agora.js';
import { useDeskActor, type DeskAct } from '../net/desk';
import { visible } from '../net/hidden';
import type { BoardTaskModel } from '../net/view';
import { Button } from './kit';
import { Icon } from './Icon';
import { checklistCount, heldFor, itemComplete, num, spanText, useMinute } from './BoardDesk';

// ADR-0194 (fork): the card's desk in its details, loaded when the details open (t-1797507405541017).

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

export default DeskPanel;
