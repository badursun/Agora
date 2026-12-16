// How this viewer groups the fleet console's tiles and the agent list: by project (the default, docs/ux/sidebar-projects.md), machine,
// kind or state. Remembered in this browser only (a viewer's own choice,
// like the text size); storage that is blocked or full only means the choice holds for this visit.
import { useSyncExternalStore } from 'react';
import { GROUP_BYS, type GroupBy } from './fleet';

const KEY = 'agora.fleet.group';
let current: GroupBy | undefined;

export const parseGroupBy = (raw: unknown): GroupBy => GROUP_BYS.find((g) => g === raw) ?? 'project';

export function loadGroupBy(kv: Pick<Storage, 'getItem'> | undefined = storage()): GroupBy {
  if (current) return current;
  let raw: unknown;
  try { raw = kv?.getItem(KEY); } catch { raw = undefined; }
  current = parseGroupBy(raw);
  return current;
}

export function saveGroupBy(by: GroupBy, kv: Pick<Storage, 'setItem'> | undefined = storage()) {
  current = by;
  try { kv?.setItem(KEY, by); } catch { /* holds for this visit */ }
  for (const l of listeners) l();
}

// The fleet console and the agent list are one choice: both follow it.
const listeners = new Set<() => void>();
const subscribe = (cb: () => void) => { listeners.add(cb); return () => { listeners.delete(cb); }; };
// No server render reads storage (it guards for a missing window), so both snapshots are the remembered choice.
export const useGroupBy = (): GroupBy => useSyncExternalStore(subscribe, () => loadGroupBy(), () => loadGroupBy());

// For tests: forget what this visit held.
export const resetGroupBy = () => { current = undefined; };

function storage(): Storage | undefined {
  try { return typeof window !== 'undefined' ? window.localStorage : undefined; } catch { return undefined; }
}

const FIXED = 'fleet.fixedOrder';
let fixed: boolean | undefined;
function loadFixedOrder(): boolean {
  if (fixed !== undefined) return fixed;
  // Fork (#1283, t-1797364488373031): rows keep their place unless the person chose to sort them by what needs them.
  try { return storage()?.getItem(FIXED) !== 'false'; } catch { return true; }
}

export function saveFixedOrder(value: boolean) {
  fixed = value;
  try { storage()?.setItem(FIXED, String(value)); } catch { /* holds for this visit */ }
  for (const notify of listeners) notify();
}

/** The order setting now, outside React. */
export const fixedOrderNow = () => loadFixedOrder();
export const useFixedOrder = () => useSyncExternalStore(subscribe, loadFixedOrder, loadFixedOrder);
