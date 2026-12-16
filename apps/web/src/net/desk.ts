import { useSyncExternalStore } from 'react';

// ADR-0194 (fork): the owner's acts on a card of a machine's own board (approve or reject its wait, write on it, change its checklist),
// signed by this device. The window sets the actor where it may act (the owner's window); elsewhere the desk is shown read-only.

export type DeskAct =
  | { decide: { approve: boolean; reason: string } }
  | { note: string }
  | { addItems: { items: string[] } }
  | { removeItem: number };

export type DeskActor = (node: string, projectId: string, taskId: string, act: DeskAct) => Promise<void>;

let actor: DeskActor | undefined;
const listeners = new Set<() => void>();

export function setDeskActor(next: DeskActor | undefined): void {
  actor = next;
  for (const l of listeners) l();
}

export function useDeskActor(): DeskActor | undefined {
  return useSyncExternalStore(l => { listeners.add(l); return () => listeners.delete(l); }, () => actor, () => actor);
}

/** The act's name and signed text, as the machine reads them (`task_desk::act_words`). */
export function actWords(act: DeskAct): [string, string] {
  if ('decide' in act) return [act.decide.approve ? 'approve' : 'reject', act.decide.reason];
  if ('note' in act) return ['note', act.note];
  if ('addItems' in act) return ['add', act.addItems.items.join('\n')];
  return ['remove', String(act.removeItem)];
}
