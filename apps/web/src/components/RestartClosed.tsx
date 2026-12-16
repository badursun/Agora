import { useContext, useEffect, useState } from 'react';
import * as Dialog from '@radix-ui/react-dialog';
import { t } from '../i18n';
import type { AgentTileModel } from '../model';
import { PromptVersions } from './PromptInfo';
import type { ClosedPlan, PromptDetails } from '../net/directory';
import { visible } from '../net/hidden';
import { localAgentId } from '../net/restartAgent';
import { RestartAgentContext } from './CloseAgent';
import { Icon } from './Icon';
import { ConfirmDialog } from './kit';
import { LaunchSettings } from './LaunchSettings';
import { StartCards } from './StartCards';
import { ASK, chosenIds, confirmedIds, confirmSkip, harmless, initialLaunch, keepAsking, labelOf, pickPermission, skipping, toggleHarmless, usableOptions, type LaunchOptionChoice, type LaunchState } from './launchChoice';
import { chosenSettings, noSettings, presetSettings, usableSettings, type SettingsState } from './launchSettingsModel';
import type { KindChoice } from './StartAgent';

/** ADR-0192 (fork): the plan with the launch choices made again in this window (the kind's options and settings as the machine lists
 * them now); unchanged choices send the kept plan exactly as it was. */
export function chosenPlan(plan: ClosedPlan, touched: boolean, launch: LaunchState, settings: SettingsState, kind: KindChoice | undefined): ClosedPlan {
  if (!touched || !kind) return plan;
  const offered = usableOptions(kind.options ?? []);
  return { ...plan, launchOptions: chosenIds(launch, offered),
    settings: chosenSettings(settings, kind.settings ?? []).map(([id, value]) => ({ id, value })),
    skipsPermissions: confirmedIds(launch, offered).length > 0 };
}

/** The choices a kept plan holds, as this window shows them; undefined when the plan holds an option the kind no longer lists (shown read only). */
export function planChoices(plan: ClosedPlan, kind: KindChoice): { launch: LaunchState; settings: SettingsState } | undefined {
  const offered = usableOptions(kind.options ?? []);
  if (plan.launchOptions.some(id => !offered.some(o => o.id === id))) return undefined;
  const skip = offered.find(o => o.skipsPermissions && plan.launchOptions.includes(o.id));
  return {
    launch: { permission: skip?.id ?? ASK, harmless: offered.filter(o => !o.skipsPermissions && plan.launchOptions.includes(o.id)).map(o => o.id) },
    settings: presetSettings(plan.settings.map(s => [s.id, s.value] as const), kind.settings ?? []),
  };
}

export function RestartClosed({ agent, compact }: {agent: AgentTileModel; compact?: boolean}) {
  const restart = useContext(RestartAgentContext);
  const closed = restart?.closed;
  const prompts = restart?.prompts;
  const [versions, setVersions] = useState<PromptDetails>();
  const [open, setOpen] = useState(false);
  const [plan, setPlan] = useState<ClosedPlan>();
  const [busy, setBusy] = useState(false);
  const [failed, setFailed] = useState(false);
  // ADR-0192 (fork): the kind as the machine lists it now, and the choices made again here (`touched` once any is changed).
  const [kind, setKind] = useState<KindChoice>();
  const [launch, setLaunch] = useState<LaunchState>(initialLaunch);
  const [settings, setSettings] = useState<SettingsState>(noSettings);
  const [touched, setTouched] = useState(false);
  const node = agent.machineId;
  const choosing = !!node && !!closed?.kinds && !!closed.choose?.(node);
  useEffect(() => {
    if (!open || !plan || !choosing || !closed?.kinds) return;
    let active = true;
    closed.kinds(node).then(all => {
      const found = all.find(k => k.kind === plan.kind && k.installed);
      const choices = found && planChoices(plan, found);
      if (!active || !found || !choices) return;
      setKind(found); setLaunch(choices.launch); setSettings(choices.settings); setTouched(false);
    }, () => { /* Shown read only, as on a machine without the capability. */ });
    return () => { active = false; };
  }, [open, plan, choosing, closed, node]);
  useEffect(() => {
    if (!open || !plan?.promptRevision || !node || !prompts?.available(node)) return;
    let active = true;
    prompts.read(node, plan.agentId).then(value => {
      if (active && value.revision === plan.promptRevision) setVersions(value);
    }, () => { /* The original restart plan can still be used. */ });
    return () => { active = false; };
  }, [node, open, plan, prompts]);
  if (!node || !agent.closed || agent.interrupted || !closed?.available(node)) return null;
  const confirm = async (fresh: boolean, upgrade = false) => {
    if (!plan || busy) return;
    setBusy(true);
    try {
      if (upgrade) {
        if (!prompts || !versions?.replacementRevision || versions.revision !== plan.promptRevision) return;
        await prompts.upgrade(node, plan, versions.replacementRevision);
      } else await closed.start(node, chosenPlan(plan, touched, launch, settings, kind), fresh);
      setOpen(false);
    }
    catch { setFailed(true); }
    finally { setBusy(false); }
  };
  return <Dialog.Root open={open} onOpenChange={value => {
    if (busy) return;
    setOpen(value);
    if (!value) return;
    setFailed(false);
    setPlan(undefined);
    setVersions(undefined);
    setKind(undefined);
    setTouched(false);
    void closed.inspect(node, localAgentId(agent.id)).then(setPlan, () => setFailed(true));
  }}>
    <Dialog.Trigger className={compact ? 'ide-iconbtn size-6' : 'button button--primary justify-self-start'} title={t('action-start-again')} aria-label={t('action-start-again')}>
      <Icon name="play" className="size-4" />{!compact && t('action-start-again')}
    </Dialog.Trigger>
    <Dialog.Portal>
      <Dialog.Overlay className="fixed inset-0 z-40 bg-surface-0/70 backdrop-blur-sm" />
      <Dialog.Content className="fixed left-1/2 top-1/2 z-50 grid max-h-[calc(100dvh-2rem)] w-[min(32rem,calc(100vw-2rem))] -translate-x-1/2 -translate-y-1/2 gap-3 overflow-auto rounded-l border border-line bg-surface-raised p-5 text-ink shadow-pop">
        <Dialog.Title className="m-0 break-words text-title font-semibold">{t('restart-title', { name: visible(agent.name) })}</Dialog.Title>
        <Dialog.Description className="m-0 break-all text-muted">{visible(agent.machine)} · {visible(node)} · {visible(localAgentId(agent.id))}</Dialog.Description>
        {plan && <div className="grid gap-2 break-all">
          <strong>{visible(plan.kind)} · {plan.accountId === 'none' ? t('restart-ordinary') : visible(plan.accountId)}</strong>
          <code>{visible(plan.path)}</code>
          {!kind && plan.settings.map(s => <span key={s.id}>{visible(s.id)} · {visible(s.value)}</span>)}
          {!kind && !!plan.launchOptions.length && <span>{plan.launchOptions.map(visible).join(' · ')}</span>}
          {versions && <PromptVersions value={versions} />}
          {!versions && plan.promptRevision && <span>{t('shared-prompt')} · {visible(plan.promptRevision.slice(0,10))}</span>}
          {!kind && plan.skipsPermissions && <strong className="text-danger">{t('restart-skip')}</strong>}
        </div>}
        {plan && kind && <Choices kind={kind} launch={launch} settings={settings} disabled={busy}
          onLaunch={next => { setLaunch(next); setTouched(true); }} onSettings={next => { setSettings(next); setTouched(true); }} />}
        {failed ? <span role="alert" className="text-danger">{t('restart-unavailable')}</span> : !plan && <span role="status">{t('loading-label')}</span>}
        <div className="flex flex-wrap justify-end gap-2">
          <Dialog.Close disabled={busy} className="button">{t('start-cancel')}</Dialog.Close>
          {plan && !failed && <>
            <button type="button" disabled={busy} className="button" onClick={() => void confirm(true)}>{t('start-session-new')}</button>
            {versions?.replacementRevision && !touched && <button type="button" disabled={busy} className="button" onClick={() => void confirm(true, true)}>{t('prompt-upgrade')}</button>}
            {plan.sessionId && <button type="button" disabled={busy} className="button button--primary" onClick={() => void confirm(false)}>{t('restart-last')}</button>}
          </>}
        </div>
      </Dialog.Content>
    </Dialog.Portal>
  </Dialog.Root>;
}

// ADR-0192 (fork): the launch choices of Start again, with the controls and words of Start an agent: its settings (model, effort), then how
// it acts. Picking "act without asking" asks first, in a dialog of its own, as at a start (ADR-0059).
function Choices({ kind, launch, settings, disabled, onLaunch, onSettings }: {
  kind: KindChoice; launch: LaunchState; settings: SettingsState; disabled: boolean;
  onLaunch: (next: LaunchState) => void; onSettings: (next: SettingsState) => void;
}) {
  const offered: LaunchOptionChoice[] = usableOptions(kind.options ?? []);
  const takes = usableSettings(kind.settings ?? []);
  const skips = skipping(offered), plain = harmless(offered);
  const pending = offered.find(o => o.id === launch.pending);
  const skipName = (o: LaunchOptionChoice) => (o.label === 'option-skip-permissions' ? t('start-permission-skip') : labelOf(o, t));
  return <div className="grid gap-3" data-restart-choices="">
    {takes.length > 0 && <LaunchSettings settings={takes} chosen={settings} onChange={onSettings} disabled={disabled} />}
    {offered.length > 0 && <div className="grid gap-2">
      <h3 className="m-0 text-strong font-semibold normal-case tracking-normal text-ink">{t('start-permissions')}</h3>
      {skips.length > 0 && <StartCards wide label={t('start-permissions')} value={launch.permission} disabled={disabled}
        onChange={id => onLaunch(pickPermission(launch, id))}
        cards={[{ value: ASK, icon: 'lock', title: t('start-permission-ask'), about: t('start-permission-ask-about') },
          ...skips.map(o => ({ value: o.id, icon: 'bolt' as const, risk: true, title: skipName(o), about: t('start-permission-skip-about') }))]} />}
      {plain.map(o => <label key={o.id} className="flex items-center gap-2 text-body"><input type="checkbox" checked={launch.harmless.includes(o.id)} disabled={disabled}
        onChange={e => onLaunch(toggleHarmless(launch, o.id, e.target.checked))} />{labelOf(o, t)}</label>)}
    </div>}
    {launch.permission !== ASK && <strong className="text-danger">{t('restart-skip')}</strong>}
    <ConfirmDialog stacked keepFirst open={!!pending} icon="bolt" title={t('session-confirm-title')} body={pending ? t('start-confirm-skip-body', { name: skipName(pending) }) : ''}
      cancel={t('session-confirm-no')} confirm={t('start-permission-skip-yes')} onCancel={() => onLaunch(keepAsking(launch))} onConfirm={() => onLaunch(confirmSkip(launch))} />
  </div>;
}
