// t-1797364488373121 (fork, 2026-12-16): a colour the person gives an agent, drawn as its card's and its tab's background tint. Chosen
// per device, as a project's and a machine's colour are (ADR-0113): kept in this browser under `agora.agentColours.v1`,
// `{ v: 1, agents: { "<node>/<agent>": "<colour>" } }`. The colours are the agents' own tokens without amber, which means only "needs you".
import { useSyncExternalStore } from 'react';

export const AGENT_COLOURS = ['teal', 'violet', 'rose', 'sky', 'mint', 'slate', 'blue', 'indigo', 'pink', 'fuchsia', 'cyan', 'emerald', 'lime'] as const;
export type AgentColour = (typeof AGENT_COLOURS)[number];
export const AGENT_COLOURS_KEY = 'agora.agentColours.v1';
const MAX = 500;

export function parseAgentColours(text: string | null | undefined): Map<string, AgentColour> {
  const out = new Map<string, AgentColour>();
  if (!text) return out;
  let data: unknown;
  try { data = JSON.parse(text); } catch { return out; }
  const agents = (data as { v?: unknown; agents?: unknown } | null)?.v === 1 ? (data as { agents?: unknown }).agents : undefined;
  if (!agents || typeof agents !== 'object') return out;
  for (const [id, c] of Object.entries(agents as Record<string, unknown>)) {
    if (out.size >= MAX) break;
    if (id.length <= 256 && (AGENT_COLOURS as readonly unknown[]).includes(c)) out.set(id, c as AgentColour);
  }
  return out;
}

const storage = (): Storage | undefined => { try { return typeof window !== 'undefined' ? window.localStorage : undefined; } catch { return undefined; } };
let current: Map<string, AgentColour> | undefined;
const listeners = new Set<() => void>();
const load = () => (current ??= parseAgentColours((() => { try { return storage()?.getItem(AGENT_COLOURS_KEY); } catch { return null; } })()));

/** Gives `id` the colour `c`, or takes its colour away (`undefined`). */
export function setAgentColour(id: string, c: AgentColour | undefined): void {
  const next = new Map(load());
  if (c) { next.delete(id); next.set(id, c); } else next.delete(id);
  while (next.size > MAX) next.delete(next.keys().next().value as string);
  current = next;
  try { storage()?.setItem(AGENT_COLOURS_KEY, JSON.stringify({ v: 1, agents: Object.fromEntries(next) })); } catch { /* this visit only */ }
  for (const l of [...listeners]) l();
}
export const agentColourOf = (id: string): AgentColour | undefined => load().get(id);
const subscribe = (l: () => void) => { listeners.add(l); return () => { listeners.delete(l); }; };
export const useAgentColour = (id: string): AgentColour | undefined => useSyncExternalStore(subscribe, () => agentColourOf(id), () => undefined);
/** The style that tints a card or a tab with the agent's colour (app.css `[data-agent-colour]`). */
export const agentTint = (c: AgentColour | undefined) => (c ? { '--agent-tint': `var(--agent-${c})` } as Record<string, string> : undefined);
/** Forgets what this module holds (tests). */
export const resetAgentColours = () => { current = undefined; };
let version = 0;
listeners.add(() => { version++; });
/** A number that changes when any agent's colour does: for lists that read `agentColourOf` for many rows. */
export const useAgentColoursVersion = (): number => useSyncExternalStore(subscribe, () => version, () => 0);
