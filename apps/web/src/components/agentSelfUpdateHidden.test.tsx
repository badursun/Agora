// @vitest-environment jsdom
// Evidence audit M1.5, T129 (t-6657 table, web side round 2, 2026-12-13): the updater's output lines come from a program on another machine
// (npm, a vendor script, whatever the manifest runs, quoting a package name or a registry's message). The node removes control characters
// (`char::is_control`: Cc) but not format characters (Cf: U+202E, U+2066, U+200B), so they reach the window; docs/ux/review.md says hidden
// and direction-changing characters are drawn as escapes, as the clone progress line already is (`visible()`).
import { readFileSync } from 'node:fs';
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { setLanguage } from '../i18n';
import { actionBytes, type SelfUpdateAction, type SelfUpdateFinished, type SelfUpdateLine, type SelfUpdatePlan } from '../net/agentSelfUpdate';
import { SelfUpdateDialog, SelfUpdateList, type SelfUpdateActions } from './AgentSelfUpdate';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const unhex = (s: string) => new Uint8Array((s.match(/../g) ?? []).map((x) => parseInt(x, 16)));
const fixture = JSON.parse(readFileSync('../../schema/fixtures/signing/agent-self-update-v1.json', 'utf8')) as { cases: { action: Record<string, unknown>; action_hash: string }[] };
const c = fixture.cases[0]!;
const a = c.action;
// The first vector: `claude update` on machine `laptop`, with the hash the node computed.
const PLAN: SelfUpdatePlan = {
  action: {
    nodeId: a.node_id, kind: a.kind, check: a.check, executable: a.executable, argv: a.argv, fromVersion: a.from_version,
    allowWhileRunning: a.allow_while_running,
  } as SelfUpdateAction,
  running: [],
  hash: unhex(c.action_hash),
};
const MACHINE = { id: 'laptop', name: 'laptop' };
const KIND = { kind: 'claude-code', name: 'Claude Code' };
const hashOf = async (action: SelfUpdateAction) => new Uint8Array(await crypto.subtle.digest('SHA-256', actionBytes(action) as BufferSource));

let host: HTMLDivElement;
let root: Root;
beforeEach(() => { setLanguage('en'); host = document.createElement('div'); document.body.append(host); root = createRoot(host); });
afterEach(() => { act(() => root.unmount()); host.remove(); document.body.innerHTML = ''; });
const until = async (shown: string) => { for (let i = 0; i < 100 && !text().includes(shown); i++) await act(async () => { await new Promise((r) => setTimeout(r, 10)); }); };
const text = () => document.body.textContent?.replace(/[⁨⁩]/g, '') ?? '';
const button = (name: RegExp) => [...document.querySelectorAll('button')].find((b) => name.test(b.textContent ?? '')) as HTMLButtonElement | undefined;


const HOSTILE = 'Installing \u202Eclaude\u202C pack\u200Bage \u2066x\u2069 done';

describe('the updater\'s output lines (T129)', () => {
  it('draws no hidden or direction-changing character from a machine\'s output line', async () => {
    const lines: SelfUpdateLine[] = [{ seq: 1, stderr: false, text: HOSTILE, cut: false }, { seq: 2, stderr: true, text: 'warn \u202E reversed', cut: false }];
    act(() => root.render(
      <SelfUpdateDialog machine={MACHINE} kind={KIND} check={false} actions={{ plan: async () => PLAN, start: async () => 'su-1-0' }} log={new Map([['su-1-0', lines]])} finished={[]} onClose={() => {}} />,
    ));
    await until('/home/a/.local/bin/claude');
    await act(async () => { button(/^Update$/)!.click(); });
    await until('Installing');
    const shown = document.querySelector('.self-update-log')?.textContent ?? '';
    expect(shown).toContain('Installing');
    expect(shown).not.toMatch(/[\u202A-\u202E\u2066-\u2069\u200B-\u200F]/);
    // The escape is shown instead, as the window's other lines of foreign text do.
    expect(shown).toContain('\\u{202e}');
  });
});
