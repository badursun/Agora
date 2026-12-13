// ADR-0096: a ready agent ("Helper" in the window) is data, never code: which agent kinds to start (in order of preference), where it
// works (the folder rule), launch settings (model, effort) and the instruction it gets first. Agora has no model client or tool loop of
// its own; a ready agent starts through the ordinary signed start (ADR-0052, ADR-0059, ADR-0066) under the machine's policy, with the
// same approvals as any agent. A preset never holds launch options: skipping permissions stays the owner's choice at start (decision 4).
//
// The bundled preset is `manifests/agents/presets/helper.json`, reviewed in the repository like a manifest. A person's own presets live
// in this browser (localStorage, like keybindings and launch memory), validated on every read; they name kinds only, never a command line.
// They follow the person to their other devices through the hub's `ready_presets` settings value (`net/presetsSync.ts`, ADR-0096): this
// file keeps, beside the list, when each preset last changed and which ones the person removed, so the merge is by preset.
import bundledFile from '../../../../manifests/agents/presets/helper.json';
import { plainValue } from '../components/launchSettingsModel';
import { replaceHidden } from '../net/hidden';
import type { TeamRoleName } from '../net/team';

export type FolderRule = 'project' | 'workspace';

export interface ReadyPreset {
  id: string;
  /** The person's name for it; empty for the bundled one, which the window calls "Helper" in its own words. */
  name: string;
  bundled: boolean;
  /** Agent kinds in order of preference: the first one a machine has installed is chosen. */
  kinds: string[];
  /** `project`: in the project's own folder; `workspace`: in a separate workspace when the folder is a git checkout. */
  folder: FolderRule;
  /** Launch settings (`[[launch.setting]]` ids such as `model`, `effort`) and their values; used only where the kind lists them. */
  settings: [string, string][];
  /** Sent as the agent's first message once it is ready (agents with a conversation only). */
  instruction: string;
  /** ADR-0155 decision 1: the team role an agent started from it is meant for (the Team tab's "Start from preset"); the owner gives the
   *  role once the agent is there. Only the window's built-in role presets have one for now. */
  role?: TeamRoleName;
}

export const MAX_PRESETS = 16;
export const MAX_KINDS = 8;
export const NAME_MAX = 40;
export const INSTRUCTION_MAX = 2000;
const MAX_SETTINGS = 8;

export const kindOk = (k: unknown): k is string => typeof k === 'string' && /^[a-z0-9][a-z0-9_-]{0,63}$/.test(k) && k !== 'shell';
export const idOk = (k: unknown): k is string => typeof k === 'string' && /^[a-z0-9][a-z0-9-]{0,31}$/.test(k);
const settingIdOk = (k: unknown): k is string => typeof k === 'string' && /^[a-z0-9-]{1,32}$/.test(k);
// A person's text loses every character the window shows as hidden everywhere else (ADR-0057): the one list in `net/hidden.ts`,
// mirrored from `crates/agora-core/src/hidden-characters.txt` — control characters other than a line break and a tab, bidirectional
// controls, and the invisible fillers a paste carries (U+00AD, U+200B, U+2060, U+FE0F, tag characters). A name that keeps one reads
// as another preset's, and an instruction typed into the agent's terminal carries it unseen.

/** The instruction as it is stored and sent: hidden characters out, Windows line ends folded, trimmed, cut to the limit (by code point). */
export function cleanInstruction(text: string): string {
  const clean = replaceHidden(text.replace(/\r\n?/g, '\n'), '').trim();
  const chars = Array.from(clean);
  return chars.length > INSTRUCTION_MAX ? chars.slice(0, INSTRUCTION_MAX).join('').trimEnd() : clean;
}

/** A person's name for a preset: one line, plain, cut to the limit. */
export function cleanName(text: string): string {
  return Array.from(replaceHidden(text, '').replace(/\s+/g, ' ').trim()).slice(0, NAME_MAX).join('').trim();
}

/** One preset from untrusted data (the bundled file or this browser's storage); `undefined` when it is not one. */
export function cleanPreset(v: unknown, bundled = false): ReadyPreset | undefined {
  if (typeof v !== 'object' || v === null || Array.isArray(v)) return undefined;
  const r = v as Record<string, unknown>;
  if (!idOk(r.id)) return undefined;
  const kinds = [...new Set(Array.isArray(r.kinds) ? r.kinds.filter(kindOk) : [])].slice(0, MAX_KINDS);
  if (kinds.length === 0) return undefined;
  const name = bundled ? '' : cleanName(typeof r.name === 'string' ? r.name : '');
  if (!bundled && !name) return undefined;
  const raw = r.settings;
  const pairs: [string, string][] = [];
  const entries = Array.isArray(raw) ? raw : raw && typeof raw === 'object' ? Object.entries(raw as Record<string, unknown>) : [];
  for (const e of entries) {
    if (!Array.isArray(e) || e.length !== 2) continue;
    const [id, value] = e as [unknown, unknown];
    if (settingIdOk(id) && typeof value === 'string' && plainValue(value) && !pairs.some(([k]) => k === id)) pairs.push([id, value]);
  }
  return {
    id: r.id, name, bundled, kinds, folder: r.folder === 'workspace' ? 'workspace' : 'project',
    settings: pairs.slice(0, MAX_SETTINGS), instruction: cleanInstruction(typeof r.instruction === 'string' ? r.instruction : ''),
  };
}

// The bundled preset. Reviewed with the repository; still read through the same check, so a broken file shows no Helper instead of a wrong one.
const BUNDLED: ReadyPreset | undefined = cleanPreset(bundledFile, true);
export const bundledPreset = (): ReadyPreset | undefined => BUNDLED;

// ---- this browser's own presets ---------------------------------------------------------------------------------------------------

export const PRESETS_KEY = 'agora.ready-agents.v1';
type KV = Pick<Storage, 'getItem' | 'setItem'>;

export interface PresetState {
  /** The bundled preset first (when its file is good), then the person's own. */
  presets: ReadyPreset[];
  /** The one "Start Helper" and the task picker use. */
  defaultId: string;
}

const defaultKv = (): KV | undefined => { try { return typeof window !== 'undefined' ? window.localStorage : undefined; } catch { return undefined; } };

/** The person's own presets and their choice of default, cleaned; anything malformed is left out (never thrown). */
export function readPresets(kv: KV | undefined = defaultKv()): PresetState {
  const own: ReadyPreset[] = [];
  let chosen = '';
  try {
    const raw = kv?.getItem(PRESETS_KEY);
    const parsed: unknown = raw ? JSON.parse(raw) : {};
    if (parsed && typeof parsed === 'object' && !Array.isArray(parsed)) {
      const p = parsed as { presets?: unknown; default?: unknown };
      for (const e of Array.isArray(p.presets) ? p.presets : []) {
        const preset = cleanPreset(e);
        if (preset && preset.id !== BUNDLED?.id && !own.some((o) => o.id === preset.id)) own.push(preset);
        if (own.length >= MAX_PRESETS) break;
      }
      if (typeof p.default === 'string') chosen = p.default;
    }
  } catch { /* unreadable storage: the bundled preset only */ }
  const presets = [...(BUNDLED ? [BUNDLED] : []), ...own];
  return { presets, defaultId: presets.some((p) => p.id === chosen) ? chosen : presets[0]?.id ?? '' };
}

/** Stores the person's own presets (the bundled one is never stored) and their default. False when the browser could not keep it. */
export function writePresets(state: PresetState, kv: KV | undefined = defaultKv()): boolean {
  const own = state.presets.filter((p) => !p.bundled).slice(0, MAX_PRESETS)
    .map(({ id, name, kinds, folder, settings, instruction }) => ({ id, name, kinds, folder, settings, instruction }));
  try { kv?.setItem(PRESETS_KEY, JSON.stringify({ presets: own, default: state.defaultId })); return !!kv; } catch { return false; }
}

/** A fresh id for a new preset, not used by any in `taken`. */
export function newPresetId(taken: readonly ReadyPreset[], random: () => number = Math.random): string {
  for (;;) {
    const id = `own-${Math.floor(random() * 0x100000000).toString(36)}`;
    if (!taken.some((p) => p.id === id)) return id;
  }
}

/** The default preset, or the first one, or none (a broken bundled file and nothing of the person's own). */
export function defaultPreset(state: PresetState): ReadyPreset | undefined {
  return state.presets.find((p) => p.id === state.defaultId) ?? state.presets[0];
}

// A store the window's parts share, so a change in Settings shows in the palette and the task picker at once (and from another tab).
const listeners = new Set<() => void>();
let current: PresetState | undefined;
export const presetStore = {
  state: (): PresetState => (current ??= readPresets()),
  set: (next: PresetState): boolean => {
    const kept = writePresets(next);
    stampPresets(presetStore.state(), next);
    current = next;
    listeners.forEach((l) => l());
    return kept;
  },
  subscribe: (l: () => void) => { listeners.add(l); return () => { listeners.delete(l); }; },
  /** Forget what was read (tests, and another tab's change). */
  reload: () => { current = undefined; listeners.forEach((l) => l()); },
};
if (typeof window !== 'undefined') window.addEventListener('storage', (e) => { if (e.key === PRESETS_KEY || e.key === META_KEY) presetStore.reload(); });

// ---- keeping the list the same on the person's devices ------------------------------------------------------------------------------

/** When each of the person's own presets last changed here, and the ones they removed (so a removal reaches their other devices). */
export const META_KEY = 'agora.ready-agents.sync.v1';
/** The most removal marks kept; past it the oldest go first. */
export const MAX_MARKS = 64;
/** The map key of the person's choice of default among the entries; no preset id can be it. */
export const DEFAULT_ENTRY = '~default';

type StoredPreset = Pick<ReadyPreset, 'name' | 'kinds' | 'folder' | 'settings' | 'instruction'>;
/** One entry of the synced list: a preset of the person's own, a mark that they removed one, or their choice of default. `at` is when
 *  it last changed (ms); `created` orders the list the same on every device. */
export type ReadyEntry =
  | { kind: 'preset'; at: number; created: number; preset: StoredPreset }
  | { kind: 'removed'; at: number; created: number }
  | { kind: 'default'; at: number; id: string };
export type ReadyEntries = ReadonlyMap<string, ReadyEntry>;
interface Mark { at: number; created: number; removed?: true }
interface Meta { presets: Record<string, Mark>; defaultAt: number }

const num = (v: unknown) => (typeof v === 'number' && Number.isFinite(v) && v > 0 ? Math.floor(v) : 0);

function readMeta(kv: Pick<Storage, 'getItem'> | undefined = defaultKv()): Meta {
  const meta: Meta = { presets: {}, defaultAt: 0 };
  try {
    const raw: unknown = JSON.parse(kv?.getItem(META_KEY) ?? '{}');
    if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return meta;
    const r = raw as { presets?: unknown; defaultAt?: unknown };
    meta.defaultAt = num(r.defaultAt);
    if (r.presets && typeof r.presets === 'object' && !Array.isArray(r.presets)) {
      for (const [id, m] of Object.entries(r.presets as Record<string, unknown>)) {
        if (!idOk(id) || !m || typeof m !== 'object') continue;
        const { at, created, removed } = m as { at?: unknown; created?: unknown; removed?: unknown };
        meta.presets[id] = { at: num(at), created: num(created), ...(removed === true ? { removed: true as const } : {}) };
      }
    }
  } catch { /* nothing known: every preset counts as made before this was kept */ }
  return meta;
}

function writeMeta(meta: Meta, kv: Pick<Storage, 'setItem'> | undefined = defaultKv()) {
  const marks = Object.entries(meta.presets).filter(([, m]) => m.removed).sort((a, b) => a[1].at - b[1].at || (a[0] < b[0] ? -1 : 1));
  for (const [id] of marks.slice(0, Math.max(0, marks.length - MAX_MARKS))) delete meta.presets[id];
  try { kv?.setItem(META_KEY, JSON.stringify(meta)); } catch { /* holds for this visit */ }
}

const own = (s: PresetState) => s.presets.filter((p) => !p.bundled);
const storedOf = (p: ReadyPreset): StoredPreset => ({ name: p.name, kinds: p.kinds, folder: p.folder, settings: p.settings, instruction: p.instruction });

/** Notes what a change made here touched, so the merge can tell: each preset made or edited, each one removed, a new default. */
function stampPresets(prev: PresetState, next: PresetState, now = Date.now(), kv: KV | undefined = defaultKv()) {
  const meta = readMeta(kv);
  const before = new Map(own(prev).map((p) => [p.id, p]));
  const after = new Map(own(next).map((p) => [p.id, p]));
  let order = Math.max(0, ...Object.values(meta.presets).map((m) => m.created), before.size);
  for (const [id, p] of after) {
    const old = before.get(id);
    if (old && JSON.stringify(storedOf(old)) === JSON.stringify(storedOf(p)) && !meta.presets[id]?.removed) continue;
    meta.presets[id] = { at: now, created: meta.presets[id]?.created || ++order };
  }
  for (const id of before.keys()) if (!after.has(id)) meta.presets[id] = { at: now, created: meta.presets[id]?.created || 1, removed: true };
  if (next.defaultId !== prev.defaultId) meta.defaultAt = now;
  writeMeta(meta, kv);
}

/** The list as entries: the person's own presets (a preset kept before changes were noted counts as made at time 1, in list order),
 *  the marks of those removed, and the default once chosen. What the person typed elsewhere in this browser never comes into it. */
export function presetEntries(state: PresetState = presetStore.state(), kv: Pick<Storage, 'getItem'> | undefined = defaultKv()): Map<string, ReadyEntry> {
  const meta = readMeta(kv);
  const out = new Map<string, ReadyEntry>();
  own(state).forEach((p, i) => {
    const m = meta.presets[p.id];
    out.set(p.id, { kind: 'preset', at: m && !m.removed ? m.at || 1 : 1, created: (m && !m.removed ? m.created : 0) || i + 1, preset: storedOf(p) });
  });
  for (const [id, m] of Object.entries(meta.presets)) if (m.removed && !out.has(id)) out.set(id, { kind: 'removed', at: m.at || 1, created: m.created || 1 });
  const first = state.presets[0]?.id;
  if (meta.defaultAt > 0 || (state.defaultId && state.defaultId !== first)) out.set(DEFAULT_ENTRY, { kind: 'default', at: meta.defaultAt || 1, id: state.defaultId });
  return out;
}

/** Takes the merged list in as this browser's: at most 16 presets in the order they were made, each checked again as a stored one is.
 *  Presets that do not fit stay in what the hub keeps, for devices with room. */
export function applyPresetEntries(items: ReadyEntries, kv: KV | undefined = defaultKv()): void {
  const meta: Meta = { presets: {}, defaultAt: 0 };
  const live: { id: string; created: number; preset: ReadyPreset }[] = [];
  let chosen = '';
  for (const [id, e] of items) {
    if (e.kind === 'default') { chosen = e.id; meta.defaultAt = e.at; continue; }
    if (e.kind === 'removed') { if (idOk(id)) meta.presets[id] = { at: e.at, created: e.created, removed: true }; continue; }
    const preset = cleanPreset({ id, ...e.preset });
    if (!preset || preset.id === BUNDLED?.id) continue;
    live.push({ id, created: e.created, preset });
  }
  live.sort((a, b) => a.created - b.created || (a.id < b.id ? -1 : 1));
  const kept = live.slice(0, MAX_PRESETS);
  for (const { id, created } of kept) meta.presets[id] = { at: items.get(id)?.at ?? 1, created };
  const presets = [...(BUNDLED ? [BUNDLED] : []), ...kept.map((k) => k.preset)];
  const prev = presetStore.state();
  const next: PresetState = { presets, defaultId: presets.some((p) => p.id === chosen) ? chosen : presets.some((p) => p.id === prev.defaultId) ? prev.defaultId : presets[0]?.id ?? '' };
  writePresets(next, kv);
  writeMeta(meta, kv);
  current = next;
  listeners.forEach((l) => l());
}

// ---- which kind on which machine --------------------------------------------------------------------------------------------------

export interface KindOnMachine { kind: string; installed: boolean }

/** The kind to preselect on a machine: the one the person chose last for this preset there (if it is still installed), else the first of
 * the preset's kinds the machine has installed, else none (the person picks another agent, or adds one). Never a plain terminal. */
export function pickKind(preset: ReadyPreset, kinds: readonly KindOnMachine[], remembered?: string): string | undefined {
  const has = (k: string) => k !== 'shell' && kinds.some((x) => x.kind === k && x.installed);
  if (remembered && has(remembered)) return remembered;
  return preset.kinds.find(has);
}

/** Whether a machine can run any agent at all (a Helper needs one agent installed and signed in there). */
export const anyAgent = (kinds: readonly KindOnMachine[]) => kinds.some((k) => k.installed && k.kind !== 'shell');

const KIND_KEY = 'agora.ready-agents.kind.v1';
const MAX_REMEMBERED = 64;

/** The kind last started for `presetId` on `node` from this browser (ADR-0096: "the choice is remembered per machine"). */
export function rememberedKind(presetId: string, node: string, kv: KV | undefined = defaultKv()): string | undefined {
  try {
    const all: unknown = JSON.parse(kv?.getItem(KIND_KEY) ?? '{}');
    const v = all && typeof all === 'object' ? (all as Record<string, unknown>)[`${presetId}\u0000${node}`] : undefined;
    return kindOk(v) ? v : undefined;
  } catch { return undefined; }
}

export function rememberKind(presetId: string, node: string, kind: string, kv: KV | undefined = defaultKv()): void {
  if (!kindOk(kind) || !presetId || !node) return;
  try {
    const raw: unknown = JSON.parse(kv?.getItem(KIND_KEY) ?? '{}');
    const all = raw && typeof raw === 'object' && !Array.isArray(raw) ? Object.entries(raw as Record<string, unknown>).filter(([, v]) => kindOk(v)) : [];
    const key = `${presetId}\u0000${node}`;
    const next = [...all.filter(([k]) => k !== key), [key, kind]].slice(-MAX_REMEMBERED);
    kv?.setItem(KIND_KEY, JSON.stringify(Object.fromEntries(next)));
  } catch { /* nothing is remembered */ }
}

// ---- which agents were started as a Helper here -----------------------------------------------------------------------------------

const STARTED_KEY = 'agora.ready-agents.started.v1';
const MAX_STARTED = 200;

/** Remembers that `agentKey` (`<node>/<agent>`) was started from a preset in this browser, so the task picker can say "Helper". */
export function rememberReady(agentKey: string, kv: KV | undefined = defaultKv()): void {
  if (!agentKey) return;
  try {
    const raw: unknown = JSON.parse(kv?.getItem(STARTED_KEY) ?? '[]');
    const list = Array.isArray(raw) ? raw.filter((x): x is string => typeof x === 'string' && x !== agentKey) : [];
    kv?.setItem(STARTED_KEY, JSON.stringify([...list, agentKey].slice(-MAX_STARTED)));
  } catch { /* nothing is remembered */ }
}

export function startedAsReady(agentKey: string, kv: KV | undefined = defaultKv()): boolean {
  try {
    const raw: unknown = JSON.parse(kv?.getItem(STARTED_KEY) ?? '[]');
    return Array.isArray(raw) && raw.includes(agentKey);
  } catch { return false; }
}
