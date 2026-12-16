import { useEffect, useState } from 'react';
import { t } from '../i18n';
import type { MachineModel } from '../net/view';
import { Button } from './kit';

// Fork (t-1797420158970111): how often Agora types its reminders into this machine's agents, on the machine's page. Minutes, 0 for off.

export const REMINDERS_CAPABILITY = 'node.mesh_reminders.v1';

/** ADR-0194 (fork): the machine keeps its board's desk, and takes the claim limit and approval with the reminders. */
export const TASK_DESK_CAPABILITY = 'node.task_desk.v1';

export interface Reminders { idleMinutes: number; leaderMinutes: number; claimLimit?: number; approval?: boolean }

export interface ReminderActions {
  load: (node: string) => Promise<Reminders>;
  save: (node: string, r: Reminders) => Promise<Reminders>;
}

export function canSetReminders(m: MachineModel): boolean {
  return !!m.online && !!m.capabilities?.includes(REMINDERS_CAPABILITY);
}

/** The choices offered; a value set in the policy file that is not one of them is offered too. */
const CHOICES = [0, 5, 10, 15, 30, 60, 120, 240];

function choices(current: number): number[] {
  return CHOICES.includes(current) ? CHOICES : [...CHOICES, current].sort((a, b) => a - b);
}

function Choice({ id, label, help, value, onChange }: { id: string; label: string; help: string; value: number; onChange: (v: number) => void }) {
  return <label className="grid gap-1 text-sm" htmlFor={id}>
    <span>{label}</span>
    <select id={id} className="kit-input" value={value} onChange={(e) => onChange(Number(e.target.value))}>
      {choices(value).map((m) => <option key={m} value={m}>{m === 0 ? t('reminders-off') : t('reminders-minutes', { minutes: m })}</option>)}
    </select>
    <span className="muted text-xs">{help}</span>
  </label>;
}

export function MachineReminders({ machine, actions }: { machine: MachineModel; actions: ReminderActions }) {
  const [saved, setSaved] = useState<Reminders>();
  const [draft, setDraft] = useState<Reminders>();
  const [failed, setFailed] = useState(false);
  const [busy, setBusy] = useState(false);
  const [done, setDone] = useState(false);

  useEffect(() => { let on = true; actions.load(machine.id).then((r) => { if (on) { setSaved(r); setDraft(r); } }, () => { if (on) setFailed(true); }); return () => { on = false; }; }, [machine.id, actions]);

  if (!saved || !draft) return failed ? <p role="alert" className="m-0 text-sm text-danger">{t('reminders-load-failed')}</p> : <p className="muted m-0 text-sm">{t('reminders-loading')}</p>;
  const changed = draft.idleMinutes !== saved.idleMinutes || draft.leaderMinutes !== saved.leaderMinutes
    || (draft.claimLimit ?? 0) !== (saved.claimLimit ?? 0) || !!draft.approval !== !!saved.approval;
  const desk = !!machine.capabilities?.includes(TASK_DESK_CAPABILITY);
  const save = async () => {
    setBusy(true); setDone(false); setFailed(false);
    try { const r = await actions.save(machine.id, draft); setSaved(r); setDraft(r); setDone(true); } catch { setFailed(true); } finally { setBusy(false); }
  };
  return <div className="grid gap-3" data-reminders>
    <p className="muted m-0 text-sm">{t('reminders-explain')}</p>
    <Choice id={`reminders-idle-${machine.id}`} label={t('reminders-idle')} help={t('reminders-idle-help')} value={draft.idleMinutes} onChange={(v) => setDraft({ ...draft, idleMinutes: v })} />
    <Choice id={`reminders-leader-${machine.id}`} label={t('reminders-leader')} help={t('reminders-leader-help')} value={draft.leaderMinutes} onChange={(v) => setDraft({ ...draft, leaderMinutes: v })} />
    {desk && <>
      <label className="grid gap-1 text-sm" htmlFor={`desk-limit-${machine.id}`}>
        <span>{t('desk-claim-limit')}</span>
        <select id={`desk-limit-${machine.id}`} className="kit-input" value={draft.claimLimit ?? 0} onChange={(e) => setDraft({ ...draft, claimLimit: Number(e.target.value) })}>
          {[0, 1, 2, 3, 4, 5].map((n) => <option key={n} value={n}>{n === 0 ? t('reminders-off') : t('desk-claim-limit-n', { count: n })}</option>)}
        </select>
        <span className="muted text-xs">{t('desk-claim-limit-help')}</span>
      </label>
      <label className="flex items-start gap-2 text-sm">
        <input type="checkbox" className="mt-1" checked={!!draft.approval} onChange={(e) => setDraft({ ...draft, approval: e.target.checked })} />
        <span className="grid gap-1"><span>{t('desk-approval')}</span><span className="muted text-xs">{t('desk-approval-help')}</span></span>
      </label>
    </>}
    {failed && <p role="alert" className="m-0 text-sm text-danger">{t('reminders-save-failed')}</p>}
    <div className="flex flex-wrap items-center gap-2">
      <Button variant="primary" disabled={busy || !changed} onClick={save}>{t('reminders-save')}</Button>
      {done && !changed && <span role="status" className="muted text-sm">{t('reminders-saved')}</span>}
    </div>
  </div>;
}
