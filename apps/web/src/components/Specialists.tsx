import { useEffect, useRef, useState } from 'react';
import { t } from '../i18n';
import type { agora } from '../gen/agora.js';
import type { AgentTileModel } from '../model';
import { roleOf, runBytes, runHex, TEAM_ROLES, WIRE_ROLE, type TeamV, type TeamRow } from '../net/team';
import { uint64 } from '../net/teamActions';
import { Icon } from './Icon';
import type { TeamSource } from './ProjectTeam';
import { Button } from './kit';

import { specialistIcons as icons, specialistIcon as badge } from './RoleBrief';

type Catalogue = agora.v1.SpecialistCatalogue.$Properties;
type Definition = agora.v1.SpecialistDefinition.$Properties;
type Request = agora.v1.SpecialistRequest.$Properties;
type Props = { project: string; node: string; version: string; rows: TeamRow<AgentTileModel>[]; send: NonNullable<TeamSource['send']> };
const field = 'rounded-m border border-line bg-surface-0 p-2 text-sm text-ink min-w-0';


export default function Specialists({ project, node, version, rows, send }: Props) {
  const [data, setData] = useState<Catalogue>();
  const [draft, setDraft] = useState<Definition>();
  const [busy, setBusy] = useState(false);
  const [unsupported, setUnsupported] = useState(false);
  const [failed, setFailed] = useState(false);
  const [refresh, reload] = useState(0);
  const sendNow = useRef(send);
  useEffect(() => { sendNow.current = send; }, [send]);
  const request = async (action: Request) => {
    const reply = await sendNow.current({ node, body: { specialistRequest: {
      projectId: project, expectedTeamVersion: uint64(version), ...action,
    } } }) as agora.v1.CommandOk.$Properties;
    const c = reply.specialistCatalogue;
    if (!c || c.projectId !== project) throw new Error();
    return c;
  };
  useEffect(() => {
    let current = true;
    setFailed(false);
    setUnsupported(false);
    void request({ read: true }).then(c => { if (current) setData(c); }, error => {
      if (!current) return;
      if (error?.code === 'protocol.capability_missing') setUnsupported(true);
      else setFailed(true);
    });
    return () => { current = false; };
  }, [node, project, version, refresh]);
  if (unsupported) return null;
  const ready = !!data && String(data.teamVersion ?? 0) === version && !busy;
  async function save(action: Request) {
    if (!ready) return;
    setBusy(true);
    setFailed(false);
    try {
      await request(action);
      setDraft(undefined);
      reload(n => n + 1);
    } catch { setFailed(true); }
    finally { setBusy(false); }
  }
  const bytes = new TextEncoder().encode(draft?.instructions ?? '').length;
  return <section className="grid gap-3 rounded-m border border-line bg-surface-1 p-3 text-sm" aria-busy={busy}>
    <div className="flex flex-wrap items-center justify-between gap-2">
      <strong className="flex items-center gap-2"><Icon name="stack" />{t('specialists-title')}</strong>
      <Button disabled={!ready || !!draft || (data?.definitions?.length ?? 0) >= 32}
        onClick={() => setDraft({ base: WIRE_ROLE.developer, icon: 'code' })}>{t('specialists-add')}</Button>
    </div>
    {failed && <div role="alert">{t('specialists-error')}</div>}
    {(failed || (!ready && data && !busy)) && <Button onClick={() => reload(n => n + 1)}>{t('specialists-refresh')}</Button>}
    {draft && <form className="grid gap-2" onSubmit={e => {
      e.preventDefault();
      if (draft.role && !window.confirm(t('specialists-confirm'))) return;
      void save(draft.role ? { edit: draft } : { create: draft });
    }}>
      <p className="m-0 text-xs text-muted">{t('specialists-help')}</p>
      <div className="flex flex-wrap gap-2">
        <input required className={field + ' grow'} maxLength={48} aria-label={t('layout-save-name')} placeholder={t('layout-save-name')}
          value={draft.name ?? ''} onChange={e => setDraft({ ...draft, name: e.target.value })} />
        <select className={field} aria-label={t('team-role-label')} value={draft.base ?? 0}
          onChange={e => setDraft({ ...draft, base: Number(e.target.value) })}>
          {TEAM_ROLES.filter(r => r !== 'leader').map(r => <option key={r} value={WIRE_ROLE[r]}>{t(`team-role-${r}`)}</option>)}
        </select>
      </div>
      <div role="group" aria-label={t('specialists-icon')} className="flex flex-wrap gap-1">
        {icons.map((icon, i) => <button key={icon} type="button" aria-label={t('specialists-icon') + ' ' + (i + 1)}
          className={field + (draft.icon === icon ? ' ring-2 ring-accent' : '')} aria-pressed={draft.icon === icon}
          onClick={() => setDraft({ ...draft, icon })}><Icon name={icon} /></button>)}
      </div>
      <textarea required rows={6} className={field} aria-label={t('specialists-instructions')} placeholder={t('specialists-instructions')}
        value={draft.instructions ?? ''} onChange={e => setDraft({ ...draft, instructions: e.target.value })} />
      <div className="flex flex-wrap items-center justify-end gap-2">
        <small className="me-auto text-muted">{bytes} / 8192 B</small>
        <Button type="button" disabled={busy} onClick={() => setDraft(undefined)}>{t('team-cancel')}</Button>
        <Button variant="primary" type="submit" disabled={!ready || bytes > 8192 || !draft.name?.trim() || !draft.instructions?.trim()}>{t('layout-save')}</Button>
      </div>
    </form>}
    {data?.definitions?.map(d => {
      const base = roleOf(d.base);
      const assigned = data.assignments?.filter(a => String(a.role?.id) === String(d.role?.id)) ?? [];
      const available = rows.filter(r => r.state === 'live' && r.member.role === base && r.member.boundRun &&
        !data.assignments?.some(a => runHex(a.runId) === r.member.boundRun && a.agent?.nodeId === r.member.identity.node));
      return <article key={String(d.role?.id)} className="grid min-w-0 gap-2 rounded-m border border-line bg-surface-0 p-3">
        <div className="flex flex-wrap items-center gap-2">
          <strong className="inline-flex items-center gap-1.5 rounded-full bg-surface-2 px-2 py-1"><Icon name={badge(d.icon)} /><bdi>{d.name}</bdi></strong>
          <small className="me-auto text-muted">{t(`team-role-${base}`)}</small>
          <Button disabled={!ready || !!draft} onClick={() => setDraft(d)}>{t('tool-edit')}</Button>
          <Button variant="danger-ghost" disabled={!ready || !!draft} onClick={() => { if (window.confirm(t('specialists-confirm'))) void save({ remove: d.role }); }}>{t('tool-delete')}</Button>
        </div>
        <p className="m-0 max-h-40 overflow-auto whitespace-pre-wrap break-words text-muted">{d.instructions}</p>
        {assigned.map(a => <div key={JSON.stringify([a.agent?.nodeId, a.agent?.agentId])} className="flex items-center gap-2">
          <span className="me-auto">{a.agent?.nodeId} / {a.agent?.agentId}</span>
          <Button disabled={!ready || !!draft} onClick={() => void save({ clear: a })}>{t('specialists-unassign')}</Button>
        </div>)}
        {!!available.length && <select className={field} aria-label={t('specialists-assignee')} disabled={!ready || !!draft} value=""
          onChange={e => {
            const member = available[Number(e.target.value)]?.member;
            if (!member) return;
            const { identity: id, boundRun } = member;
            if (boundRun) void save({ assign: { role: d.role, runId: runBytes(boundRun), agent: {
              nodeId: id.node, agentId: id.agent, firstRunId: runBytes(id.firstRun),
            } } });
          }}>
          <option value="" disabled>{t('specialists-assignee')}</option>
          {available.map((r, i) => <option key={i} value={i}>{r.member.identity.node} / {r.agent?.name ?? r.member.identity.agent}</option>)}
        </select>}
      </article>;
    })}
  </section>;
}

// A label on a named agent only. Never convert it to a role binding or
// serialize it into an ordinary flow statement.
export async function assignmentLabels(send: Props['send'], team: TeamV) {
  const ok = await send({ node: team.writer, body: { specialistRequest: {
    projectId: team.projectId, read: true,
  } } }) as agora.v1.CommandOk.$Properties;
  const data = ok.specialistCatalogue;
  const result = new Map<string, string>();
  if (data?.projectId !== team.projectId || String(data.teamVersion) !== team.version) return result;
  for (const a of data.assignments ?? []) {
    const member = team.members.find(m => m.identity.node === a.agent?.nodeId &&
      m.identity.agent === a.agent?.agentId && m.identity.firstRun === runHex(a.agent?.firstRunId));
    if (!member?.boundRun || member.boundRun !== runHex(a.runId)) continue;
    const d = data.definitions?.find(d => d.role && a.role && String(d.role.id) === String(a.role.id)
      && String(d.role.revision) === String(a.role.revision) && roleOf(d.base) === member.role);
    if (d?.name) result.set(JSON.stringify([member.identity.node, member.identity.agent, member.identity.firstRun]), d.name);
  }
  return result;
}
