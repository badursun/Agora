// The start window's tabs, where only one of a few lists is of use at a time. The arrow keys move along them and Enter or Space opens one,
// since opening one may ask the machine.
import { useRef, type KeyboardEvent } from 'react';
import { Icon, type IconName } from './Icon';

export interface StartTab<T extends string> { value: T; label: string; title?: string; icon?: IconName; count?: number }

export function StartTabs<T extends string>({ tabs, value, label, disabled, onChange }: { tabs: readonly StartTab<T>[]; value: T; label: string; disabled?: boolean; onChange: (tab: T) => void }) {
  const list = useRef<HTMLDivElement>(null);
  const onKey = (e: KeyboardEvent) => {
    const all = [...(list.current?.querySelectorAll<HTMLButtonElement>('[role=tab]') ?? [])];
    const at = all.indexOf(document.activeElement as HTMLButtonElement);
    const forward = getComputedStyle(e.currentTarget).direction === 'rtl' ? 'ArrowLeft' : 'ArrowRight';
    const next = e.key === 'Home' ? 0 : e.key === 'End' ? all.length - 1 : e.key === 'ArrowLeft' || e.key === 'ArrowRight' ? (at + (e.key === forward ? 1 : -1) + all.length) % all.length : undefined;
    if (next === undefined) return;
    e.preventDefault();
    all[next]?.focus();
  };
  return <div ref={list} role="tablist" aria-label={label} className="start-tabs" onKeyDown={onKey}>
    {tabs.map((tab) => <button key={tab.value} type="button" role="tab" data-start-tab={tab.value} aria-selected={tab.value === value} tabIndex={tab.value === value ? 0 : -1} disabled={disabled && tab.value !== value} title={tab.title} onClick={() => onChange(tab.value)}>
      {tab.icon && <Icon name={tab.icon} className="size-3.5" />}{tab.label}{tab.count !== undefined && <span className="start-tabs__count">{tab.count}</span>}
    </button>)}
  </div>;
}
