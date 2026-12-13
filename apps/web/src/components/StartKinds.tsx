import { useId, useLayoutEffect, useRef, useState } from 'react';
import { t } from '../i18n';
import { isRegistryKind, runsAs } from '../net/agentKinds';
import { visible } from '../net/hidden';
import { kindIcon } from '../net/kindIcons';
import { Icon } from './Icon';
import { AgentAvatar } from './kit';
import { useRadioKeys } from './radioKeys';
import { StartTabs } from './StartTabs';
import { foldName, useStartPins } from './startPins';
import type { KindChoice } from './StartAgent';

// The colour of an agent is picked when it starts (from the id its machine gives it), so nothing here wears one: a neutral avatar.
export const NO_COLOUR = 'var(--text-muted)';

/** The kinds as the start window lists them, each group in the machine's own order: the installed hand-made ones, then the installed
 * ACP registry ones (ADR-0092, untested in Agora), then the hand-made ones that are not installed. A registry kind that is not installed is
 * left out here: there are dozens, and Settings → Agents lists them under "Add an agent". */
export function kindOrder(kinds: readonly KindChoice[]): { installed: KindChoice[]; untested: KindChoice[]; missing: KindChoice[] } {
  return {
    installed: kinds.filter((k) => k.installed && !isRegistryKind(k.kind)),
    untested: kinds.filter((k) => k.installed && isRegistryKind(k.kind)),
    missing: kinds.filter((k) => !k.installed && !isRegistryKind(k.kind)),
  };
}

/** With more agents than this in a list, a search field is shown over them. */
const SEARCH_FROM = 5;

// "Which agent" in the start window: the machine's agents as rows of one height, a radio group with one tab stop; the pinned ones first. The
// ones the machine cannot find are in a tab of their own, as the same rows, and cannot be chosen: each opens to say why (ADR-0069). A long
// list has a search over both tabs. The plain terminal is not an agent and is not here (StartMode.tsx). A row's name is the kind's name
// alone (how it runs is its description), so a person and a script find it by that name.
export function KindCards({ kinds, value, onChange, disabled, label, why }: {
  kinds: readonly KindChoice[]; value: string; onChange: (kind: string) => void; disabled?: boolean; label: string;
  /** Why a kind the machine cannot find does not start. */
  why: (kind: KindChoice) => string;
}) {
  const id = useId();
  const { pins, toggle } = useStartPins();
  const [query, setQuery] = useState('');
  const [picked, setTab] = useState<'installed' | 'missing'>();
  const list = useRef<HTMLUListElement>(null);
  const order = kindOrder(kinds);
  const have = order.installed.length + order.untested.length;
  const search = Math.max(have, order.missing.length) > SEARCH_FROM;
  const wanted = search ? foldName(query.trim()) : '';
  const found = (k: KindChoice) => !wanted || foldName(`${k.name} ${k.kind}`).includes(wanted);
  const pinned = pins.flatMap((p) => [...order.installed, ...order.untested].filter((k) => k.kind === p)).filter(found);
  const rest = (group: KindChoice[]) => group.filter((k) => found(k) && !pins.includes(k.kind));
  const untested = rest(order.untested);
  const all = [...pinned, ...rest(order.installed), ...untested];
  const missing = order.missing.filter(found);
  const tab = !order.missing.length ? 'installed' : picked ?? (have ? 'installed' : 'missing');
  const keys = useRadioKeys(all.length, all.findIndex((k) => k.kind === value), (i) => onChange(all[i]!.kind), () => !!disabled);
  // A row that moves to or from the top keeps the keyboard on its pin, and in view.
  const moved = useRef('');
  useLayoutEffect(() => {
    if (!moved.current) return;
    const button = [...(list.current?.querySelectorAll<HTMLButtonElement>('[data-pin]') ?? [])].find((b) => b.dataset.pin === moved.current);
    moved.current = '';
    button?.focus();
  }, [pins]);
  // The chosen agent is in view when the list opens; only the list itself scrolls for it, never the step around it.
  useLayoutEffect(() => {
    const chosen = list.current?.querySelector('[data-chosen]'), box = chosen?.closest('[data-scrolls]');
    if (!chosen || !box) return;
    const below = chosen.getBoundingClientRect().bottom - box.getBoundingClientRect().bottom;
    if (below > 0) box.scrollTop += below;
  }, [tab]);
  const mark = (k: KindChoice) => <AgentAvatar size="s" accent={NO_COLOUR} kind={visible(k.name) || visible(k.kind)} icon={kindIcon(k.kind)} />;
  const row = (k: KindChoice, i: number) => {
    const on = k.kind === value, pin = pins.includes(k.kind);
    const shown = visible(k.name);
    return <li key={k.kind} className="start-row" data-chosen={on ? '' : undefined}>
      <button {...keys.item(i)} type="button" role="radio" aria-checked={on} aria-label={shown} aria-describedby={`${id}-${i}`}
        disabled={disabled} data-kind={k.kind} className="start-row__main" onClick={() => onChange(k.kind)}>
        {mark(k)}
        <span className="start-row__name" title={shown}>{shown}</span>
        {on && <Icon name="check" className="size-4 flex-none text-accent" />}
        <span id={`${id}-${i}`} className="start-row__how">{t(runsAs(k.level ?? 0) === 'terminal' ? 'start-runs-terminal' : 'start-runs-chat')}{isRegistryKind(k.kind) && <span className="sr-only">, {t('agents-untested')}</span>}</span>
      </button>
      <button type="button" data-pin={k.kind} className="start-row__pin" aria-pressed={pin} disabled={disabled} aria-label={t('start-pin-name', { name: shown })} title={t(pin ? 'project-unpin' : 'project-pin')}
        onClick={() => { moved.current = k.kind; toggle(k.kind); }}><Icon name="pin" className="size-3.5" /></button>
    </li>;
  };
  const none = <p role="status" className="m-0 px-2 py-2 text-caption text-muted">{t('start-search-none')}</p>;
  return <div className="grid gap-2">
    {order.missing.length > 0 && <StartTabs label={t('start-agent-groups')} value={tab} onChange={setTab} tabs={[
      { value: 'installed', label: t('start-group-installed'), count: all.length },
      { value: 'missing', label: t('start-group-missing'), count: missing.length },
    ]} />}
    {search && <div className="start-search"><Icon name="search" className="size-4" />
      <input type="search" data-start-search={query ? 'on' : ''} value={query} disabled={disabled} aria-label={t('start-search')} placeholder={t('start-search')} onChange={(e) => setQuery(e.target.value)}
        onKeyDown={(e) => {
          if (e.nativeEvent.isComposing || e.keyCode === 229) return;
          const first = list.current?.querySelector<HTMLElement>('[role=radio], summary');
          if (e.key === 'Escape' && query) setQuery('');
          else if (e.key === 'ArrowDown' && first) first.focus();
          else if (e.key === 'Enter' && wanted && tab === 'installed' && all[0]) onChange(all[0].kind);
          else return;
          e.preventDefault();
        }} /></div>}
    {tab === 'installed' ? !have ? <p className="m-0 text-caption text-muted">{t('start-none-installed')}</p>
      : <ul ref={list} role="radiogroup" aria-label={label} data-scrolls={all.length > 7 || undefined} className="start-rows" onKeyDown={keys.onKeyDown}>
        {!all.length && <li>{none}</li>}
        {all.slice(0, all.length - untested.length).map(row)}
        {untested.length > 0 && <li key=" untested" aria-hidden className="px-2 pt-2 pb-1 text-caption font-medium text-muted">{t('start-group-untested')}</li>}
        {untested.map((k, i) => row(k, all.length - untested.length + i))}
      </ul>
      : <ul ref={list} data-scrolls={missing.length > 7 || undefined} className="start-rows" aria-label={t('start-group-missing')}>
        {!missing.length && <li>{none}</li>}
        {missing.map((k) => <li key={k.kind}><details data-missing-kind={k.kind} className="start-missing">
          <summary className="start-row start-row__main text-muted">
            {mark(k)}<span className="start-row__name" title={visible(k.name)}>{visible(k.name)}</span>
            <span className="start-row__how">{t('start-missing-why')}</span><Icon name="chevron" className="start-missing__turn size-3.5 flex-none" />
          </summary>
          <p data-start-missing="" className="m-0 px-2 pt-1 pb-2 text-caption text-muted">{why(k)}</p>
        </details></li>)}
      </ul>}
  </div>;
}
