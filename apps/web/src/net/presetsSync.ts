// Keeping a person's Helper presets (ADR-0096, `readyAgent/presets.ts`) the same on all their devices: the hub keeps them under the key
// `ready_presets`, the fourth `UserSettings` key, opaque to it. Read, merge and write as for the agent names (ADR-0140, `settingsSync.ts`):
// by preset the later `at` wins, the hub's on a tie; a removal is a mark, so it reaches the other devices; a newer format is left alone;
// another person's value replaces this browser's; an older hub, which refuses the key, leaves the presets in this browser and says
// nothing. What goes into the value is the list's own presets, each as the window checks one, and nothing else this browser holds.
//
// The value, format 1 (JSON, presets in id order so the same list gives the same bytes on every device):
//   { "agora-ready-presets": 1,
//     "presets": { "<id>": { "name", "kinds", "folder", "settings": [[id, value]], "instruction", "created", "at" } | { "removed": true, "created", "at" } },
//     "default": { "id", "at" } }
// Every entry is checked again on read, as a preset from this browser's storage is (`cleanPreset`); one that fails is left out.
import { SAFE } from '../plugins/safe';
import {
  DEFAULT_ENTRY, MAX_MARKS, MAX_PRESETS, type ReadyEntries, type ReadyEntry, applyPresetEntries, cleanPreset, idOk, presetEntries, presetStore,
} from '../readyAgent/presets';
import { type KeyedCodec, type Raw, type Read, type SyncEnv, createKeyedSync, isObject, mergeByTime } from './settingsSync';

export const SETTINGS_KEY = 'ready_presets';
export const FORMAT_KEY = 'agora-ready-presets';
export const FORMAT = 1;
/** The tag of the person whose presets this browser last synced with (`UserSettingsValue.tag`). */
export const TAG_KEY = 'agora.ready-agents.sync.tag.v1';

const time = (v: unknown) => (typeof v === 'number' && Number.isFinite(v) && v > 0 ? Math.floor(v) : 0);

/** Reads the hub's value. Empty, or not this format at all, reads as nothing kept yet; a newer format is not read. Never throws. */
export function readValue(text: string): Read<ReadyEntry> {
  let value: unknown;
  try { value = text ? JSON.parse(text) : undefined; } catch { return { ok: true, remote: { items: new Map() } }; }
  if (!isObject(value)) return { ok: true, remote: { items: new Map() } };
  const format = value[FORMAT_KEY];
  if (typeof format !== 'number' || !Number.isInteger(format) || format < 1) return { ok: true, remote: { items: new Map() } };
  if (format > FORMAT) return { ok: false, newer: true };
  const items = new Map<string, ReadyEntry>();
  let live = 0;
  let marks = 0;
  if (isObject(value.presets)) {
    for (const [id, e] of Object.entries(value.presets)) {
      if (!idOk(id) || !isObject(e)) continue;
      const at = time(e.at);
      const created = time(e.created) || 1;
      if (e.removed === true) {
        if (marks++ < MAX_MARKS) items.set(id, { kind: 'removed', at, created });
        continue;
      }
      const preset = cleanPreset({ ...e, id });
      if (!preset || live++ >= 4 * MAX_PRESETS) continue;
      items.set(id, { kind: 'preset', at, created, preset: { name: preset.name, kinds: preset.kinds, folder: preset.folder, settings: preset.settings, instruction: preset.instruction } });
    }
  }
  if (isObject(value.default) && idOk(value.default.id)) items.set(DEFAULT_ENTRY, { kind: 'default', at: time(value.default.at), id: value.default.id });
  const extra = Object.keys(value).filter((k) => k !== FORMAT_KEY && k !== 'presets' && k !== 'default').sort();
  return { ok: true, remote: { items, ...(extra.length > 0 ? { extra: Object.fromEntries(extra.map((k) => [k, value[k]])) } : {}) } };
}

/** The value for the hub: presets in id order. */
export function valueOf(items: ReadyEntries, extra?: Raw): Raw {
  const ids = [...items.keys()].filter((k) => k !== DEFAULT_ENTRY).sort();
  const presets: Record<string, Raw> = {};
  for (const id of ids) {
    const e = items.get(id);
    if (e?.kind === 'removed') presets[id] = { removed: true, created: e.created, at: e.at };
    else if (e?.kind === 'preset') {
      presets[id] = { name: e.preset.name, kinds: e.preset.kinds, folder: e.preset.folder, settings: e.preset.settings.map(([k, v]) => [k, v]), instruction: e.preset.instruction, created: e.created, at: e.at };
    }
  }
  const d = items.get(DEFAULT_ENTRY);
  return { [FORMAT_KEY]: FORMAT, presets, ...(d?.kind === 'default' ? { default: { id: d.id, at: d.at } } : {}), ...extra };
}

/** At most `MAX_MARKS` removal marks: past it the oldest go first. */
function trim(m: Map<string, ReadyEntry>): Map<string, ReadyEntry> {
  const marks = [...m].filter(([, e]) => e.kind === 'removed').sort((a, b) => a[1].at - b[1].at || (a[0] < b[0] ? -1 : 1));
  if (marks.length <= MAX_MARKS) return m;
  const drop = new Set(marks.slice(0, marks.length - MAX_MARKS).map(([id]) => id));
  return new Map([...m].filter(([id]) => !drop.has(id)));
}

const same = (a: ReadyEntries, b: ReadyEntries) => JSON.stringify(valueOf(a)) === JSON.stringify(valueOf(b));

export const PRESETS: KeyedCodec<ReadyEntry> = {
  key: SETTINGS_KEY,
  tagKey: TAG_KEY,
  read: readValue,
  value: valueOf,
  merge: (local, remote, limit) => mergeByTime(local, remote, limit, trim),
  same,
};

export function createPresetsSync(env: SyncEnv<ReadyEntry>) {
  return createKeyedSync(PRESETS, env);
}
export type PresetsSync = ReturnType<typeof createPresetsSync>;

type KV = Pick<Storage, 'getItem' | 'setItem' | 'removeItem'>;
function storage(): KV | undefined {
  try { return typeof window !== 'undefined' ? window.localStorage : undefined; } catch { return undefined; }
}
// Safe mode (ADR-0114) never syncs.
export const presetsSync: PresetsSync = createPresetsSync({
  store: { snapshot: () => presetEntries(), apply: (items) => applyPresetEntries(items), subscribe: presetStore.subscribe },
  kv: SAFE ? undefined : storage(),
  safe: SAFE,
});

/** Another tab of this browser signing in as someone else stops this window's syncing at once. */
export function initPresetsSync() {
  window.addEventListener('storage', (e) => { if (e.key === null || e.key === TAG_KEY) presetsSync.tagChanged(); });
}
