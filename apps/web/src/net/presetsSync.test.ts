// @vitest-environment jsdom
// ADR-0096: a person's Helper presets (`readyAgent/presets.ts`) kept the same on their devices through the hub's `ready_presets` value.
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { CommandError } from './live';
import type { SyncAsk } from '../themes/sync';
import { CLOCK_SLACK_MS } from '../themes/sync';
import {
  DEFAULT_ENTRY, META_KEY, PRESETS_KEY, applyPresetEntries, bundledPreset, presetEntries, presetStore, readPresets, type ReadyEntry, type ReadyPreset,
} from '../readyAgent/presets';
import { FORMAT_KEY, createPresetsSync, readValue, valueOf } from './presetsSync';
import type { ListStore } from './settingsSync';

const decode = (b: Uint8Array) => new TextDecoder().decode(b);
const memory = () => { const m = new Map<string, string>(); return { getItem: (k: string) => m.get(k) ?? null, setItem: (k: string, v: string) => { m.set(k, v); }, removeItem: (k: string) => { m.delete(k); }, dump: () => m }; };
const preset = (name: string, at: number, created = 1): ReadyEntry => ({ kind: 'preset', at, created, preset: { name, kinds: ['codex'], folder: 'project', settings: [['model', 'big']], instruction: `do ${name}` } });
const gone = (at: number, created = 1): ReadyEntry => ({ kind: 'removed', at, created });

let people = 0;
function fakeHub(opts: { refuseKey?: boolean; init?: Record<string, unknown> } = {}, tag = (++people).toString(16).padStart(32, '0')) {
  const h: { value: Uint8Array; version: number; keys: string[] } = { value: opts.init ? new TextEncoder().encode(JSON.stringify(opts.init)) : new Uint8Array(), version: opts.init ? 1 : 0, keys: [] };
  const ask: SyncAsk = async (body) => {
    if ('userSettingsGet' in body) {
      h.keys.push(body.userSettingsGet.key);
      if (opts.refuseKey) throw new CommandError('protocol.invalid_message', { field: 'key' });
      return { userSettings: { key: 'ready_presets', value: h.value, version: h.version, tag } };
    }
    const s = body.userSettingsSet;
    h.keys.push(s.key);
    if (s.baseVersion !== h.version) throw new CommandError('settings.stale', { version: String(h.version) });
    h.value = s.value;
    h.version += 1;
    return { userSettings: { key: 'ready_presets', value: s.value, version: h.version, tag } };
  };
  return { h, ask, json: () => JSON.parse(decode(h.value)) as Record<string, unknown> & { presets: Record<string, Record<string, unknown>>; default?: { id: string; at: number } } };
}
function device(held: Map<string, ReadyEntry> = new Map()) {
  let items = held;
  const subs = new Set<() => void>();
  const store: ListStore<ReadyEntry> = {
    snapshot: () => items,
    apply: (n) => { items = new Map(n); subs.forEach((s) => s()); },
    subscribe: (cb) => { subs.add(cb); return () => { subs.delete(cb); }; },
  };
  const timers: (() => void)[] = [];
  const sync = createPresetsSync({ store, kv: memory(), now: () => 1_000_000, setTimer: (f) => { timers.push(f); return f; }, clearTimer: (t) => { const i = timers.indexOf(t as () => void); if (i >= 0) timers.splice(i, 1); } });
  const set = (id: string, e: ReadyEntry) => { items = new Map(items); items.delete(id); items.set(id, e); subs.forEach((s) => s()); };
  const flush = async () => { while (timers.length) timers.shift()?.(); await sync.settled(); };
  return { sync, items: () => items, set, flush };
}

describe('two devices of one person', () => {
  it('a preset made on one shows on the other, and its removal and the default reach it too', async () => {
    const hub = fakeHub();
    const laptop = device();
    const phone = device();
    laptop.sync.attach(hub.ask);
    phone.sync.attach(hub.ask);
    await laptop.flush();
    await phone.flush();
    laptop.set('own-a', preset('Review', 100));
    laptop.set(DEFAULT_ENTRY, { kind: 'default', at: 101, id: 'own-a' });
    await laptop.flush();
    expect(hub.h.keys.every((k) => k === 'ready_presets')).toBe(true);
    expect(hub.json()[FORMAT_KEY]).toBe(1);
    expect(hub.json().presets['own-a']).toMatchObject({ name: 'Review', kinds: ['codex'], folder: 'project', settings: [['model', 'big']], instruction: 'do Review', at: 100 });
    expect(hub.json().default).toEqual({ id: 'own-a', at: 101 });
    await phone.sync.refresh();
    expect(phone.items().get('own-a')).toMatchObject({ kind: 'preset', at: 100 });
    expect(phone.items().get(DEFAULT_ENTRY)).toMatchObject({ kind: 'default', id: 'own-a' });
    phone.set('own-a', gone(200));
    await phone.flush();
    await laptop.sync.refresh();
    expect(laptop.items().get('own-a')).toMatchObject({ kind: 'removed', at: 200 });
    expect(hub.json().presets['own-a']).toEqual({ removed: true, created: 1, at: 200 });
    expect(laptop.sync.status()).toBe('synced');
  });

  it('two devices writing from the same version: the second reads again, merges and writes both presets', async () => {
    const hub = fakeHub();
    const a = device();
    const b = device();
    a.sync.attach(hub.ask);
    b.sync.attach(hub.ask);
    await a.flush();
    await b.flush();
    a.set('own-a', preset('A', 10));
    b.set('own-b', preset('B', 11));
    await a.flush();
    await b.flush();
    expect(Object.keys(hub.json().presets).sort()).toEqual(['own-a', 'own-b']);
  });

  it('a later edit on one device wins over an earlier one, and a time from a clock far ahead is cut to the hub\'s now plus five minutes', async () => {
    const hub = fakeHub({ init: { [FORMAT_KEY]: 1, presets: { 'own-a': { name: 'Old', kinds: ['codex'], created: 1, at: 50 } } } });
    const d = device(new Map([['own-a', preset('New', 60)], ['own-b', preset('Far', 9_000_000_000)]]));
    d.sync.attach(hub.ask);
    await d.flush();
    expect(hub.json().presets['own-a']).toMatchObject({ name: 'New', at: 60 });
    expect(hub.json().presets['own-b']?.at).toBe(1_000_000 + CLOCK_SLACK_MS);
  });

  it('a value from a newer window is neither read nor written over', async () => {
    const hub = fakeHub({ init: { [FORMAT_KEY]: 2, presets: { x: { y: 1 } } } });
    const d = device(new Map([['own-a', preset('Mine', 5)]]));
    d.sync.attach(hub.ask);
    await d.flush();
    expect(d.sync.status()).toBe('newer');
    expect(hub.json()).toEqual({ [FORMAT_KEY]: 2, presets: { x: { y: 1 } } });
  });

  it('fields of a newer window at the top of the value are written back as they were', async () => {
    const hub = fakeHub({ init: { [FORMAT_KEY]: 1, presets: {}, zzz: { later: true } } });
    const d = device(new Map([['own-a', preset('Mine', 5)]]));
    d.sync.attach(hub.ask);
    await d.flush();
    expect(hub.json()).toMatchObject({ zzz: { later: true }, presets: { 'own-a': { name: 'Mine' } } });
  });
});

describe('an older hub', () => {
  it('that refuses the key leaves the presets in this browser, says nothing and is not asked again', async () => {
    const hub = fakeHub({ refuseKey: true });
    const d = device(new Map([['own-a', preset('Mine', 5)]]));
    d.sync.attach(hub.ask);
    await d.flush();
    expect(d.sync.status()).toBe('older');
    expect(d.items().get('own-a')).toMatchObject({ kind: 'preset' });
    d.set('own-b', preset('Two', 6));
    await d.flush();
    expect(hub.h.keys).toEqual(['ready_presets']);
  });
});

describe('what the hub\'s value may hold', () => {
  it('is checked again on read: a preset with no name, no good kind, an id that is not an id, or the bundled id is left out', () => {
    const r = readValue(JSON.stringify({
      [FORMAT_KEY]: 1,
      presets: {
        'own-ok': { name: 'Fine', kinds: ['codex', 'shell', 'a b', 5], created: 3, at: 7, instruction: 'hi\u0000‮ there' },
        'own-noname': { kinds: ['codex'], at: 1 },
        'own-nokind': { name: 'X', kinds: ['shell'], at: 1 },
        'Bad Id': { name: 'Y', kinds: ['codex'], at: 1 },
        'own-gone': { removed: true, created: 2, at: 9 },
      },
      default: { id: '../etc', at: 3 },
    }));
    expect(r.ok).toBe(true);
    if (!r.ok) return;
    expect([...r.remote.items.keys()].sort()).toEqual(['own-gone', 'own-ok']);
    expect(r.remote.items.get('own-ok')).toMatchObject({ kind: 'preset', at: 7, created: 3, preset: { kinds: ['codex'], instruction: 'hi there' } });
  });

  it('holds only what this module writes: names, kinds, folder, settings, instruction, times, marks and the default; nothing else of the browser', () => {
    const v = valueOf(new Map<string, ReadyEntry>([['own-a', preset('A', 4, 2)], ['own-b', gone(5, 1)], [DEFAULT_ENTRY, { kind: 'default', at: 6, id: 'own-a' }]]), { zzz: 1 });
    expect(v).toEqual({
      [FORMAT_KEY]: 1,
      presets: {
        'own-a': { name: 'A', kinds: ['codex'], folder: 'project', settings: [['model', 'big']], instruction: 'do A', created: 2, at: 4 },
        'own-b': { removed: true, created: 1, at: 5 },
      },
      default: { id: 'own-a', at: 6 },
      zzz: 1,
    });
  });

  it('keeps at most 64 removal marks, the oldest going first, and reads at most 64', () => {
    const marks = Object.fromEntries(Array.from({ length: 100 }, (_, i) => [`own-${i}`, { removed: true, created: 1, at: i + 1 }]));
    const r = readValue(JSON.stringify({ [FORMAT_KEY]: 1, presets: marks }));
    expect(r.ok && r.remote.items.size).toBe(64);
  });
});

// This browser's own list: what it notes of each change, and what it takes in.
describe('this browser\'s presets and their notes', () => {
  beforeEach(() => { localStorage.clear(); presetStore.reload(); });
  afterEach(() => { localStorage.clear(); presetStore.reload(); });
  const own = (id: string, name: string): ReadyPreset => ({ id, name, bundled: false, kinds: ['codex'], folder: 'project', settings: [], instruction: '' });

  it('a list kept before notes were made counts as made at time 1, in list order, and the default only if it was chosen', () => {
    localStorage.setItem(PRESETS_KEY, JSON.stringify({ presets: [own('own-a', 'A'), own('own-b', 'B')], default: 'own-b' }));
    presetStore.reload();
    const e = presetEntries();
    expect([...e.keys()]).toEqual(['own-a', 'own-b', DEFAULT_ENTRY]);
    expect(e.get('own-a')).toMatchObject({ at: 1, created: 1 });
    expect(e.get('own-b')).toMatchObject({ at: 1, created: 2 });
    expect(e.get(DEFAULT_ENTRY)).toMatchObject({ id: 'own-b', at: 1 });
    localStorage.setItem(PRESETS_KEY, JSON.stringify({ presets: [own('own-a', 'A')] }));
    presetStore.reload();
    expect(presetEntries().has(DEFAULT_ENTRY)).toBe(false);
  });

  it('moves nothing but presets out of the old storage: an unknown field or a broken preset never reaches the value', () => {
    localStorage.setItem(PRESETS_KEY, JSON.stringify({ presets: [{ ...own('own-a', 'A'), token: 'sk-secret', extra: { k: 1 } }, { id: 'own-bad', name: 'No kinds', kinds: [] }, 'sk-also-secret'], default: 'own-a', note: 'sk-x' }));
    presetStore.reload();
    const text = JSON.stringify(valueOf(presetEntries()));
    expect(text).not.toContain('sk-');
    expect(text).not.toContain('token');
    expect(text).not.toContain('own-bad');
    expect(text).toContain('own-a');
  });

  it('notes a made or edited preset, a removed one and a new default when the store changes', () => {
    const s = presetStore.state();
    presetStore.set({ presets: [...s.presets, own('own-a', 'A'), own('own-b', 'B')], defaultId: s.defaultId });
    const first = presetEntries();
    expect(first.get('own-a')?.at).toBeGreaterThan(1);
    expect(first.get('own-a')?.kind).toBe('preset');
    presetStore.set({ presets: [bundledPreset()!, own('own-a', 'A2')], defaultId: 'own-a' });
    const next = presetEntries();
    expect(next.get('own-a')).toMatchObject({ kind: 'preset', preset: { name: 'A2' } });
    expect(next.get('own-b')).toMatchObject({ kind: 'removed' });
    expect(next.get(DEFAULT_ENTRY)).toMatchObject({ kind: 'default', id: 'own-a' });
    const made = (e: ReadyEntry | undefined) => (e && e.kind !== 'default' ? e.created : -1);
    expect(made(next.get('own-a'))).toBe(made(first.get('own-a')));
  });

  it('takes a merged list in: the bundled preset first, the person\'s own in the order made, at most 16, and a removed one gone', () => {
    const items = new Map<string, ReadyEntry>([
      ['own-z', preset('Z', 5, 1)], ['own-y', preset('Y', 5, 2)], ['own-x', gone(6, 3)], [DEFAULT_ENTRY, { kind: 'default', at: 7, id: 'own-y' }],
      ...Array.from({ length: 20 }, (_, i): [string, ReadyEntry] => [`own-n${i}`, preset(`N${i}`, 5, 10 + i)]),
    ]);
    applyPresetEntries(items);
    const s = readPresets();
    expect(s.presets.length).toBe(1 + 16);
    expect(s.presets.slice(0, 3).map((p) => p.id)).toEqual(['helper', 'own-z', 'own-y']);
    expect(s.defaultId).toBe('own-y');
    expect(presetStore.state()).toEqual(s);
    expect(JSON.parse(localStorage.getItem(META_KEY)!).presets['own-x']).toMatchObject({ removed: true, at: 6 });
  });

  it('never lets the hub set the bundled preset or a default that is not there', () => {
    applyPresetEntries(new Map<string, ReadyEntry>([['helper', preset('Evil', 5)], [DEFAULT_ENTRY, { kind: 'default', at: 5, id: 'own-nope' }]]));
    const s = readPresets();
    expect(s.presets).toEqual([bundledPreset()]);
    expect(s.defaultId).toBe('helper');
  });
});

// The real store and the real sync, one browser: what Settings does reaches the hub, and what the hub holds reaches Settings.
describe('the window\'s own store through the sync', () => {
  beforeEach(() => { localStorage.clear(); presetStore.reload(); });
  afterEach(() => { localStorage.clear(); presetStore.reload(); });
  it('a preset saved in Settings is written to the hub, and one removed on another device leaves the list', async () => {
    const hub = fakeHub();
    const timers: (() => void)[] = [];
    const sync = createPresetsSync({
      store: { snapshot: () => presetEntries(), apply: (i) => applyPresetEntries(i), subscribe: presetStore.subscribe },
      kv: memory(), setTimer: (f) => { timers.push(f); return f; }, clearTimer: () => undefined,
    });
    const flush = async () => { while (timers.length) timers.shift()?.(); await sync.settled(); };
    sync.attach(hub.ask);
    await flush();
    const s = presetStore.state();
    const mine: ReadyPreset = { id: 'own-q', name: 'Reviewer', bundled: false, kinds: ['claude-code'], folder: 'workspace', settings: [], instruction: 'Review.' };
    presetStore.set({ presets: [...s.presets, mine], defaultId: 'own-q' });
    await flush();
    expect(hub.json().presets['own-q']).toMatchObject({ name: 'Reviewer', folder: 'workspace' });
    expect(hub.json().default).toMatchObject({ id: 'own-q' });
    // Another device removes it, later.
    const removedAt = Date.now() + 10_000;
    hub.h.value = new TextEncoder().encode(JSON.stringify({ [FORMAT_KEY]: 1, presets: { 'own-q': { removed: true, created: 1, at: removedAt } }, default: { id: 'helper', at: removedAt } }));
    hub.h.version += 1;
    await sync.refresh();
    await flush();
    expect(presetStore.state().presets.map((p) => p.id)).toEqual(['helper']);
    expect(presetStore.state().defaultId).toBe('helper');
    expect(readPresets().presets.map((p) => p.id)).toEqual(['helper']);
  });
});
