import * as Dialog from '@radix-ui/react-dialog';
import { createContext, useContext, useMemo, useState, type ReactNode } from 'react';
import { t } from '../i18n';
import type { AgentTileModel } from '../model';
import type { BoardModel } from '../net/view';
import { visible } from '../net/hidden';
import { permissionState } from '../net/teamGrant';
import { teamBoard, teamKey, teamRows, type TeamRoleName } from '../net/team';
import { teamCandidates, teamRefusal, teamRequest } from '../net/teamActions';
import { LeaderActionContext } from './CloseAgent';
import { TeamContext, type TeamSource } from './ProjectTeam';
import { Button } from './kit';

// A project can have both a shared and a local board. Never pick between distinct writers for the person.
export function leaderChoices(source: TeamSource | undefined, boards: readonly BoardModel[]) {
  const choices = new Map<string, Choice | undefined>();
  if (!source?.send) return choices;
  const groups = new Map<string, AgentTileModel[]>();
  for (const agent of source.agents) {
    if (!agent.projectId || agent.closed) continue;
    const group = groups.get(agent.projectId);
    if (group) group.push(agent);
    else groups.set(agent.projectId, [agent]);
  }
  const seen = new Set<string>();
  for (const board of boards) {
    const target = teamBoard(board);
    if (!target || !source.speaks(board)) continue;
    const agents = groups.get(target.projectId);
    if (!agents) continue;
    const key = teamKey(target.projectId, target.writer?.id);
    if (seen.has(key)) continue;
    seen.add(key);
    const team = source.teams?.get(key);
    if (team?.stale) continue;
    const leader = team?.members.find(m => m.role === 'leader');
    const current = team && leader && teamRows({ ...team, members: [leader] }, agents, source.online)[0];
    for (const c of teamCandidates(agents, target, source.online)) {
      const id = c.agent.id;
      const remove = current?.agent?.id === id && current.member.identity.firstRun === c.identity.firstRun;
      const label = remove ? 'team-remove-leader' : current ? 'team-change-leader' : 'team-make-leader';
      choices.set(id, choices.has(id) ? undefined : {
        key: () => JSON.stringify([key, team?.version, c.identity, c.run]),
        label, name: c.agent.name, old: current && (current.agent?.name ?? current.member.identity.agent),
        endsPermission: () => permissionState(team?.grant, current?.member, Date.now()) === 'in-force',
        request: () => teamRequest(target, team, remove ? { kind: 'clear', identity: c.identity }
          : { kind: 'role', role: 'leader', identity: c.identity, run: c.run }),
      });
    }
  }
  return choices;
}

/** t-1797364488373121 (fork): an agent's role in its project's team, and the change that gives it another (or none). */
export interface RoleEdit {
  current?: TeamRoleName;
  /** The change for `role` (`undefined`: no role); sent to the board's writer through the team source. */
  request: (role: TeamRoleName | undefined) => ReturnType<typeof teamRequest> | undefined;
  send: (request: ReturnType<typeof teamRequest>) => Promise<unknown>;
}

/** The role edit of each agent the owner may give a role to now (one board's team per project; none where two writers would compete). */
export function roleEdits(source: TeamSource | undefined, boards: readonly BoardModel[]): Map<string, RoleEdit | undefined> {
  const out = new Map<string, RoleEdit | undefined>();
  const send = source?.send;
  if (!send) return out;
  const seen = new Set<string>();
  for (const board of boards) {
    const target = teamBoard(board);
    if (!target || !source.speaks(board)) continue;
    const key = teamKey(target.projectId, target.writer?.id);
    if (seen.has(key)) continue;
    seen.add(key);
    const team = source.teams?.get(key);
    if (team?.stale) continue;
    const agents = source.agents.filter((a) => a.projectId === target.projectId && !a.closed);
    for (const c of teamCandidates(agents, target, source.online)) {
      const member = team?.members.find((m) => m.identity.node === c.identity.node && m.identity.agent === c.identity.agent && m.identity.firstRun === c.identity.firstRun);
      out.set(c.agent.id, out.has(c.agent.id) ? undefined : {
        current: member?.role,
        send,
        request: (role) => role === member?.role ? undefined
          : role ? teamRequest(target, team, { kind: 'role', role, identity: c.identity, run: c.run })
          : member ? teamRequest(target, team, { kind: 'clear', identity: c.identity }) : undefined,
      });
    }
  }
  return out;
}

/** The role edit of an agent, where the owner's window can change it. */
export const RoleEditContext = createContext<ReadonlyMap<string, RoleEdit | undefined>>(new Map());

interface Choice {
  key: () => string; label: string; name: string; old?: string; endsPermission: () => boolean;
  request: () => ReturnType<typeof teamRequest>;
}

export function LeaderMenu({ boards, children }: { boards: readonly BoardModel[]; children: ReactNode }) {
  const source = useContext(TeamContext);
  const choices = useMemo(() => leaderChoices(source, boards), [source, boards]);
  const [ask, setAsk] = useState<{ id: string; key: string; endsPermission: boolean }>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string>();
  const item = useMemo(() => (agent: AgentTileModel) => {
    const choice = choices.get(agent.id);
    return choice && { label: t(choice.label), run: () => { setError(undefined); setAsk({ id: agent.id, key: choice.key(), endsPermission: choice.endsPermission() }); } };
  }, [choices]);
  const choice = ask && choices.get(ask.id);
  const confirm = async () => {
    if (!source?.send || !choice || choice.key() !== ask?.key || busy) return;
    setBusy(true);
    try { await source.send(choice.request()); setAsk(undefined); }
    catch (e) { setError(teamRefusal(e)); }
    finally { setBusy(false); }
  };
  const edits = useMemo(() => roleEdits(source, boards), [source, boards]);
  return <LeaderActionContext.Provider value={item}><RoleEditContext.Provider value={edits}>
    {children}
    {choice && ask && choice.key() === ask.key && <Dialog.Root open onOpenChange={open => { if (!open && !busy) setAsk(undefined); }}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-50 bg-surface-0/70 backdrop-blur-sm" />
        <Dialog.Content className="kit-dialog z-[60]" aria-describedby={undefined}>
          <div className="col-span-2 grid min-w-0 gap-3">
            <Dialog.Title className="kit-dialog__title">{t(choice.label)}</Dialog.Title>
            <p className="m-0 text-sm">{t(choice.label === 'team-remove-leader' ? 'team-confirm-remove-leader'
              : choice.old ? 'team-leader-confirm-change' : 'team-leader-confirm', { agent: visible(choice.name), old: visible(choice.old ?? '') })}</p>
            {ask.endsPermission && <p className="m-0 text-xs text-muted">{t('team-permission-ends-on-change')}</p>}
            {error && <p role="alert" className="m-0 text-danger">{t(error)}</p>}
            <div className="flex flex-wrap justify-end gap-2">
              <Button disabled={busy} onClick={() => setAsk(undefined)}>{t('team-cancel')}</Button>
              <Button variant="primary" disabled={busy} onClick={() => void confirm()}>{t(choice.label)}</Button>
            </div>
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>}
  </RoleEditContext.Provider></LeaderActionContext.Provider>;
}
