import { useId } from 'react';
import { Icon, type IconName } from './Icon';
import { useRadioKeys } from './radioKeys';

export interface StartCard<T extends string> { value: T; title: string; about: string; icon: IconName; disabled?: boolean; risk?: boolean; kind?: string }

/** One choice of a few, each a card with its icon and a line on what it means; the chosen one is filled (red for one with a risk, ADR-0102).
 * A card is named by its title alone, its second line describes it. `wide` puts them one under the other, with the whole line shown. */
export function StartCards<T extends string>({ cards, value, onChange, label, disabled, wide }: { cards: readonly StartCard<T>[]; value: T; onChange: (value: T) => void; label: string; disabled?: boolean; wide?: boolean }) {
  const id = useId();
  const keys = useRadioKeys(cards.length, cards.findIndex((c) => c.value === value), (i) => onChange(cards[i]!.value), (i) => !!disabled || !!cards[i]?.disabled);
  return <div role="radiogroup" aria-label={label} className="start-cards" data-wide={wide || undefined} onKeyDown={keys.onKeyDown}>
    {cards.map((c, i) => <button key={c.value} {...keys.item(i)} type="button" role="radio" data-start-card={c.value} data-kind={c.kind} data-risk={c.risk || undefined} aria-checked={c.value === value}
      aria-label={c.title} aria-describedby={`${id}-${i}`} disabled={disabled || c.disabled} className="start-card" onClick={() => onChange(c.value)}>
      <span aria-hidden className="start-card__icon"><Icon name={c.icon} className="size-4" /></span>
      <span className="grid min-w-0">
        <span className="truncate font-semibold">{c.title}</span>
        <span id={`${id}-${i}`} className={`text-caption text-muted ${wide ? '' : 'truncate'}`} title={wide ? undefined : c.about}>{c.about}</span>
      </span>
    </button>)}
  </div>;
}
