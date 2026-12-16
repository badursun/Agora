import { t } from '../i18n';
import { agentKind, endedWithError, type AgentTileModel } from '../model';
import type { AgentNumberLabel } from '../net/agentNumber';
import { AgentAvatar, StateRing } from './kit';
import { shownState } from './StateBadge';
import { Icon } from './Icon';

// t-1797364488373052 / t-1797364488373059 (fork, 2026-12-16): an agent as one mark, the same in a pane's tab and in the agent list:
// its avatar inside the ring of its state (a turning arc while it works, its colour for the rest: StateRing), and its number as a small
// count on the ring's corner, as a shop's basket shows how many it holds. The state and the full id are read out as words; nothing
// else stands beside the name.

/** The number alone ("40" of "#40" or "mac #40"); the machine stays in the tooltip and the words. */
export const shortNumber = (label: AgentNumberLabel): string => label.text.slice(label.text.lastIndexOf('#') + 1);

export function AgentGlyph({ agent, number, size = 's' }: { agent: AgentTileModel; number?: AgentNumberLabel; size?: 's' | 'm' }) {
  const shown = shownState(agent);
  const failed = endedWithError(agent);
  const word = failed ? t('fleet-failed') : shown.word ?? t(`state-${shown.state}`);
  return (
    <span className={`agent-glyph agent-glyph--${size}`} data-agent-glyph={failed ? 'failed' : shown.state} title={[word, ...(number ? [number.full] : []), ...(agent.skipsPermissions ? [t('agent-does-not-ask')] : [])].join(' · ')}>
      <StateRing state={shown.state} failed={failed}><AgentAvatar accent={agent.accent} kind={agentKind(agent)} size="s" /></StateRing>
      {number && <span aria-hidden className="agent-glyph__no" data-agent-number={number.full}>{shortNumber(number)}</span>}
      {/* An agent that acts without asking keeps its one warning, a red bolt on the mark's other corner (never a sign of its own). */}
      {agent.skipsPermissions && <span aria-hidden className="agent-glyph__risk" data-no-ask=""><Icon name="bolt" className="size-2.5" /></span>}
      <span className="sr-only">{[word, ...(number ? [t('agent-number', { id: number.full })] : []), ...(agent.skipsPermissions ? [t('agent-does-not-ask')] : [])].join(', ')}</span>
    </span>
  );
}
