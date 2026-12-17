import { Suspense, useContext } from 'react';
import { t } from '../i18n';
import { visible } from '../net/hidden';
import { TEAM_ROLES, teamBoard, teamKey, teamRows } from '../net/team';
import type { BoardModel } from '../net/view';
import { Button, RoleBadge } from './kit';
import { TeamContext } from './ProjectTeam';
import { lazyPart, PartBoundary } from './UpdatedNotice';

const Specialists = lazyPart(() => import('./Specialists'));

// ADR-0195 (fork): the Roles place. A chosen project's roles, each with Agora's built-in instructions (they ship with the release, so
// they are read, never written) and the project's own text for that role (ADR-0188), written here. Who holds which role stays on the
// project's Team tab.

/** The projects whose team this window can show (the boards that offer a Team tab). */
export function teamBoards(boards: readonly BoardModel[], speaks: ((board: BoardModel) => boolean) | undefined): BoardModel[] {
  return boards.filter((b) => b.teamWriter !== null && !!speaks?.(b));
}

export function RolesPage({ boards, chosen, onChoose, onTeam }: {
  boards: readonly BoardModel[];
  chosen?: string;
  onChoose: (projectId: string) => void;
  /** Opens the project's Team tab, where its roles are given to agents. */
  onTeam: (projectId: string) => void;
}) {
  const source = useContext(TeamContext);
  const teams = teamBoards(boards, source ? (b) => source.speaks(b) : undefined);
  const board = teams.find((b) => b.projectId === chosen) ?? teams[0];
  const target = board ? teamBoard(board) ?? { projectId: board.projectId } : undefined;
  const team = target ? source?.teams?.get(teamKey(target.projectId, target.writer?.id)) : undefined;
  const send = source?.send;
  const editable = !!board && !!target && !!send && !!source?.specialists && !team?.stale;
  return <div className="shell-scroll" data-roles-page="">
    <div className="grid max-w-4xl gap-3">
      <h2 className="shell-main__title">{t('roles-title')}</h2>
      <p className="m-0 text-sm text-muted">{t('roles-intro')}</p>
      {teams.length > 1 && <label className="flex max-w-md flex-col gap-1 text-sm">
        <span>{t('roles-project-choose')}</span>
        <select className="kit-input" value={board?.projectId ?? ''} onChange={(e) => onChoose(e.target.value)} data-roles-project="">
          {teams.map((b) => <option key={b.projectId} value={b.projectId}>{visible(b.project)}</option>)}
        </select>
      </label>}
      {board && <div className="flex flex-wrap items-center gap-2">
        <strong className="me-auto text-base">{visible(board.project)}</strong>
        <Button onClick={() => onTeam(board.projectId)}>{t('roles-open-team')}</Button>
      </div>}
      {editable && target && send
        ? <PartBoundary><Suspense fallback={null}>
          <Specialists about key={teamKey(target.projectId, target.writer?.id)} project={target.projectId} node={target.writer?.id ?? ''}
            send={send} rows={teamRows(team, source?.agents ?? [], source?.online ?? new Set())} version={team?.version ?? '0'} />
        </Suspense></PartBoundary>
        : <>
          <p className="m-0 rounded-m border border-line bg-surface-1 p-3 text-sm text-muted" data-roles-read-only="">
            {t(teams.length === 0 ? 'roles-no-projects' : 'roles-read-only')}</p>
          <section className="grid gap-3 [grid-template-columns:repeat(auto-fill,minmax(18rem,1fr))]" aria-label={t('roles-catalogue')}>
            {TEAM_ROLES.map((role) => <article key={role} data-role-card={role} className="kit-card min-w-0 content-start justify-start gap-2">
              <div className="flex items-center gap-2"><RoleBadge role={role} /></div>
              <span className="text-xs font-semibold text-muted">{t('roles-built-in')}</span>
              <p className="m-0 whitespace-pre-wrap text-sm wrap-anywhere">{t(`team-role-${role}-about`)}</p>
            </article>)}
          </section>
        </>}
    </div>
  </div>;
}
