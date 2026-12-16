import * as Dialog from '@radix-ui/react-dialog';
import { useContext, useState } from 'react';
import { t } from '../i18n';
import type { AgentTileModel } from '../model';
import { AGENT_COLOURS, setAgentColour, useAgentColour, type AgentColour } from '../net/agentColour';
import { cleanAgentName, MAX_AGENT_NAME, setAgentName } from '../net/agentNames';
import { visible } from '../net/hidden';
import { TEAM_ROLES, type TeamRoleName } from '../net/team';
import { teamRefusal } from '../net/teamActions';
import { AgentGlyph } from './AgentGlyph';
import { Button } from './kit';
import { RoleEditContext } from './LeaderMenu';
import { MAX_SESSION_NAME, SessionRenameContext, sessionNameOk } from '../net/sessionRename';

// t-1797364488373121 (fork, 2026-12-16): the pencil on an agent's card opens one window for what the person says about the agent: its
// name (this person's own label, as F2 on the card), its colour (the card's and the tab's tint, chosen per device) and its role in its
// project's team (sent to the board's writer, which tells the agent; offered only where this window may change the team).

export function EditAgentDialog({ agent, onClose }: { agent: AgentTileModel; onClose: () => void }) {
  const edit = useContext(RoleEditContext).get(agent.id);
  const savedColour = useAgentColour(agent.id);
  const [name, setName] = useState(agent.name);
  const [colour, setColour] = useState<AgentColour | undefined>(savedColour);
  const [role, setRole] = useState<TeamRoleName | undefined>(edit?.current);
  // ADR-0190 (fork): the conversation's name in the agent's own tool, where its machine renames.
  const renamer = useContext(SessionRenameContext);
  const canRename = !!renamer?.offered(agent);
  const [talk, setTalk] = useState(agent.sessionName ?? '');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string>();
  const save = async () => {
    if (busy) return;
    setError(undefined);
    const request = edit && edit.request(role);
    if (request && edit) {
      setBusy(true);
      try { await edit.send(request); } catch (e) { setError(teamRefusal(e)); setBusy(false); return; }
      setBusy(false);
    }
    const wanted = talk.trim();
    if (canRename && renamer && wanted && wanted !== (agent.sessionName ?? '')) {
      if (!sessionNameOk(wanted)) { setError('agent-edit-talk-bad'); return; }
      setBusy(true);
      try { await renamer.rename(agent, wanted); } catch { setError('agent-edit-talk-failed'); setBusy(false); return; }
      setBusy(false);
    }
    // A name left as it was is not the person's own: the automatic name stays automatic.
    if (cleanAgentName(name) !== agent.name) setAgentName(agent.id, name);
    if (colour !== savedColour) setAgentColour(agent.id, colour);
    onClose();
  };
  const swatch = (c: AgentColour | undefined) => (
    <button key={c ?? 'none'} type="button" role="radio" aria-checked={colour === c} data-agent-colour-choice={c ?? 'none'}
      aria-label={c ? t(`agent-colour-${c}`) : t('agent-colour-none')} title={c ? t(`agent-colour-${c}`) : t('agent-colour-none')}
      onClick={() => setColour(c)}
      className={`grid size-8 place-items-center rounded-full border border-line pointer-coarse:size-11 ${colour === c ? 'ring-2 ring-accent ring-offset-2 ring-offset-surface-raised' : ''}`}
      style={c ? { background: `color-mix(in oklab, var(--agent-${c}) 35%, var(--surface-1))` } : undefined}>
      {!c && <span aria-hidden className="text-xs text-muted">—</span>}
    </button>
  );
  return <Dialog.Root open onOpenChange={(open) => { if (!open && !busy) onClose(); }}>
    <Dialog.Portal>
      <Dialog.Overlay className="fixed inset-0 z-50 bg-surface-0/70 backdrop-blur-sm" />
      <Dialog.Content aria-describedby={undefined} data-edit-agent={agent.id} className="kit-dialog z-[60] w-[min(28rem,calc(100vw-1rem))] max-h-[calc(100dvh-2rem)]"
        onKeyDown={(e) => { if (e.key === 'Enter' && (e.target as HTMLElement).tagName === 'INPUT' && !e.nativeEvent.isComposing) { e.preventDefault(); void save(); } }}>
        <div className="col-span-2 grid min-w-0 gap-4">
          <div className="flex items-center gap-3">
            <AgentGlyph agent={agent} />
            <Dialog.Title className="kit-dialog__title min-w-0 truncate">{t('agent-edit-title', { name: visible(agent.name) })}</Dialog.Title>
          </div>
          <label className="grid gap-1 text-sm">
            <span className="font-medium">{t('agent-edit-name')}</span>
            <input type="text" autoFocus value={name} maxLength={MAX_AGENT_NAME * 2} placeholder={visible(agent.autoName ?? agent.name)}
              onChange={(e) => setName(e.target.value)} onFocus={(e) => e.currentTarget.select()} data-edit-agent-name=""
              className="min-w-0 rounded-xs border border-line bg-surface-0 px-2 py-1.5" />
            <span className="text-xs text-muted">{t('agent-edit-name-hint')}</span>
          </label>
          {(canRename || agent.sessionName) && <label className="grid gap-1 text-sm">
            <span className="font-medium">{t('agent-edit-talk')}</span>
            <input type="text" value={talk} maxLength={MAX_SESSION_NAME} disabled={!canRename} placeholder={t('agent-edit-talk-none')}
              onChange={(e) => setTalk(e.target.value)} data-edit-agent-talk=""
              className="min-w-0 rounded-xs border border-line bg-surface-0 px-2 py-1.5" />
            <span className="text-xs text-muted">{t(canRename ? 'agent-edit-talk-hint' : 'agent-edit-talk-off')}</span>
          </label>}
          <div className="grid gap-1 text-sm">
            <span className="font-medium" id={`colour-${agent.id}`}>{t('agent-edit-colour')}</span>
            <div role="radiogroup" aria-labelledby={`colour-${agent.id}`} className="flex flex-wrap gap-2">
              {swatch(undefined)}
              {AGENT_COLOURS.map((c) => swatch(c))}
            </div>
          </div>
          <div className="grid gap-1 text-sm">
            <span className="font-medium" id={`role-${agent.id}`}>{t('team-role-label')}</span>
            {edit ? <div role="radiogroup" aria-labelledby={`role-${agent.id}`} className="flex flex-wrap gap-1">
              {([undefined, ...TEAM_ROLES] as const).map((r) => <button key={r ?? 'none'} type="button" role="radio" aria-checked={role === r} data-edit-agent-role={r ?? 'none'}
                className={`kit-tag cursor-pointer pointer-coarse:min-h-11 ${role === r ? 'ring-2 ring-accent text-ink' : ''}`} onClick={() => setRole(r)}>
                {r ? t(`team-role-${r}`) : t('agent-edit-role-none')}
              </button>)}
            </div> : <span className="text-xs text-muted" data-edit-agent-role-off="">{t('agent-edit-role-off')}</span>}
          </div>
          {error && <p role="alert" className="m-0 text-danger">{t(error)}</p>}
          <div className="flex flex-wrap justify-end gap-2">
            <Button disabled={busy} onClick={onClose}>{t('team-cancel')}</Button>
            <Button variant="primary" disabled={busy} data-edit-agent-save="" onClick={() => void save()}>{t('agent-edit-save')}</Button>
          </div>
        </div>
      </Dialog.Content>
    </Dialog.Portal>
  </Dialog.Root>;
}
