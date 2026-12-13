import { Icon } from './Icon';
import { Tooltip } from './kit';

/** Asks the machine for a list of the start window again (its conversations, its accounts): an icon, its words on hover and focus. */
export function StartRefresh({ label, disabled, onClick }: { label: string; disabled?: boolean; onClick: () => void }) {
  return <span className="start-refresh"><Tooltip text={label}><button type="button" className="ide-iconbtn size-7" aria-label={label} disabled={disabled} onClick={onClick}><Icon name="refresh" className="size-4" /></button></Tooltip></span>;
}
