import { Icon, type IconName } from './Icon';
import { useRadioKeys } from './radioKeys';

export interface SwitchItem { value: string; label: string; name?: string; icon?: IconName }

/** A few values side by side in one bar of the start window, the chosen one filled. `name` is the whole of a shortened label. */
export function StartSwitch({ items, value, label, disabled, onChange }: { items: readonly SwitchItem[]; value: string; label: string; disabled?: boolean; onChange: (value: string) => void }) {
  const keys = useRadioKeys(items.length, items.findIndex((i) => i.value === value), (i) => onChange(items[i]!.value), () => !!disabled);
  return <div role="radiogroup" aria-label={label} data-many={items.length > 4 || undefined} className="start-switch" onKeyDown={keys.onKeyDown}>
    {items.map((item, i) => <button key={item.value} {...keys.item(i)} type="button" role="radio" aria-checked={item.value === value} aria-label={item.name ?? item.label} title={item.name ?? item.label} disabled={disabled} onClick={() => onChange(item.value)}>
      {item.icon && <Icon name={item.icon} className="size-3.5 flex-none" />}<span className="min-w-0 truncate">{item.label}</span>
    </button>)}
  </div>;
}
