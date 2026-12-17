import { useRef, useState } from 'react';
import { t } from '../i18n';
import { boardEditError, type BoardEditApi } from '../net/boardEdit';
import type { ArchivedTaskModel, BoardTaskModel } from '../net/view';
import { Button } from './kit';

/** t-7127: every recorded task in Done; each goes off the board by itself. A `local:` id is an older window's
 *  name for a machine board's card; a machine's own board archives too (fork, t-1797507405541014). */
export const archivableDone = (tasks: readonly BoardTaskModel[]): string[] =>
  tasks.flatMap(task => (task.status === 'done' && task.taskId && !task.taskId.startsWith('local:') ? [task.taskId] : []));

type Run = { phase: 'ask' } | { phase: 'run'; done: number; total: number } | { phase: 'end'; done: number; total: number; error?: string };

/**
 * t-7127: "Archive all Done" for the owner of a project's shared board, at the head of its Done column. It asks once, then archives the
 * Done tasks one after another with the same command the card's Archive sends (no new message), shows how far it is, and stops at the first
 * refusal, saying why. A task another change moved out of Done meanwhile is refused by the hub and ends the run: nothing is skipped silently.
 * Cancel stops after the task in flight.
 */
export function ArchiveDone({ projectId, ids, edit }: { projectId: string; ids: readonly string[]; edit: NonNullable<BoardEditApi['edit']> }) {
  const [run, setRun] = useState<Run>();
  const stop = useRef(false);
  const busy = useRef(false);
  const start = async () => {
    if (busy.current) return;
    busy.current = true;
    stop.current = false;
    const list = [...ids];
    let done = 0;
    let error: string | undefined;
    setRun({ phase: 'run', done, total: list.length });
    try {
      for (const taskId of list) {
        if (stop.current) break;
        await edit(projectId, { archive: { taskId, archived: true } });
        done += 1;
        setRun({ phase: 'run', done, total: list.length });
      }
    } catch (e) {
      error = boardEditError(e);
    } finally {
      busy.current = false;
      setRun({ phase: 'end', done, total: list.length, ...(error ? { error } : {}) });
    }
  };
  if (!run) {
    if (ids.length === 0) return null;
    return <Button size="sm" variant="danger-ghost" data-board-archive-done="" onClick={() => setRun({ phase: 'ask' })}>{t('board-archive-done')}</Button>;
  }
  return <div className="grid gap-2 rounded-s border border-line bg-surface-1 p-2 text-sm" data-board-archive-done-panel={run.phase}>
    {run.phase === 'ask' && <>
      <p className="m-0">{t('board-archive-done-confirm', { count: ids.length })}</p>
      <div className="flex flex-wrap gap-2">
        <Button size="sm" onClick={() => setRun(undefined)}>{t('give-cancel')}</Button>
        <Button size="sm" variant="danger" data-board-archive-done-go="" onClick={() => void start()}>{t('board-archive-done-go', { count: ids.length })}</Button>
      </div>
    </>}
    {run.phase === 'run' && <>
      <p role="status" className="m-0" data-board-archive-done-progress="">{t('board-archive-done-progress', { done: run.done, total: run.total })}</p>
      <div><Button size="sm" onClick={() => { stop.current = true; }}>{t('give-cancel')}</Button></div>
    </>}
    {run.phase === 'end' && <>
      <p role={run.error ? 'alert' : 'status'} className={`m-0${run.error ? ' text-danger' : ''}`} data-board-archive-done-end="">
        {run.error
          ? t('board-archive-done-failed', { done: run.done, total: run.total, reason: t(run.error) })
          : run.done < run.total ? t('board-archive-done-stopped', { done: run.done, total: run.total }) : t('board-archive-done-finished', { count: run.done })}
      </p>
      <div><Button size="sm" onClick={() => setRun(undefined)}>{t('board-archive-done-close')}</Button></div>
    </>}
  </div>;
}

/**
 * Fork (t-1797507405541113): the board's Archive, at the head of its Done column: the archived tasks this window knows, each with Bring
 * back (the same Archive command with `archived` false) for the owner. Folded until opened.
 */
export function ArchiveList({ projectId, tasks, edit }: { projectId: string; tasks: readonly ArchivedTaskModel[]; edit?: BoardEditApi['edit'] }) {
  const [open, setOpen] = useState(false);
  const [busy, setBusy] = useState<string>();
  const [error, setError] = useState<string>();
  if (tasks.length === 0) return null;
  const restore = async (taskId: string) => {
    if (!edit || busy) return;
    setBusy(taskId);
    setError(undefined);
    try {
      await edit(projectId, { archive: { taskId, archived: false } });
    } catch (e) {
      setError(boardEditError(e));
    } finally {
      setBusy(undefined);
    }
  };
  return <div className="grid gap-1" data-board-archive="">
    <Button size="sm" variant="ghost" aria-expanded={open} data-board-archive-toggle="" onClick={() => setOpen(o => !o)}>
      {t('board-archive-open', { count: tasks.length })}
    </Button>
    {open && <ul className="m-0 grid max-h-64 list-none gap-1 overflow-y-auto rounded-s border border-line bg-surface-1 p-2 text-sm">
      {[...tasks].reverse().map(task => <li key={task.id} className="flex items-center justify-between gap-2" data-board-archived={task.taskId}>
        <span className="min-w-0 truncate" title={task.title}>{task.title || task.taskId}</span>
        {edit && <Button size="sm" variant="ghost" disabled={!!busy} onClick={() => void restore(task.taskId)}>{t('board-archive-restore')}</Button>}
      </li>)}
    </ul>}
    {error && <p role="alert" className="m-0 text-caption text-danger">{t(error)}</p>}
  </div>;
}
