// @vitest-environment jsdom
// ADR-0067 Amendment A, A2: the owner's read-only "Reach from anywhere" card.
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { setLanguage } from '../i18n';
import type { Reach } from '../net/hubReach';
import { ReachSettings } from './ReachSettings';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
const base: Reach = { passwordSet: true, listen: { addr: '0.0.0.0:7443', beyondLoopback: true, public: false }, tailscale: { state: 'ok', name: 'box.tail1234.ts.net' },
  serve: { name: 'box.tail1234.ts.net', port: 8443 }, foreignServe: false, funnel: false, proxy: { state: 'off', hosts: [] }, names: [] };
let root: Root;
let host: HTMLDivElement;
beforeEach(() => { setLanguage('en'); host = document.createElement('div'); document.body.append(host); root = createRoot(host); });
afterEach(() => { act(() => root.unmount()); host.remove(); });
const show = async (load: () => Promise<Reach | undefined>) => { await act(async () => { root.render(<ReachSettings load={load} />); }); };

describe('the reach card', () => {
  it('says each way in as words, and what it cannot check', async () => {
    await show(async () => base);
    const text = host.textContent ?? '';
    expect(text).toContain('Reach from anywhere');
    expect(text).toContain('Set');
    expect(text).toContain('0.0.0.0:7443 · reachable beyond this machine');
    expect(text).toContain('Signed in as box.tail1234.ts.net');
    expect(text).toContain('box.tail1234.ts.net:8443');
    expect(text).toContain('checked when you turn the address on');
    expect(host.querySelector('.text-danger')).toBeNull();
  });
  it('warns, in the danger role, of Funnel and of a rule Agora did not set up, and of a damaged proxy file', async () => {
    await show(async () => ({ ...base, funnel: true, foreignServe: true, proxy: { state: 'damaged', hosts: [] } }));
    expect(host.querySelectorAll('.text-danger')).toHaveLength(2);
    expect(host.textContent).toContain('Tailscale Funnel is on');
    expect(host.textContent).toContain('settings file is damaged');
  });
  it('lists public names and shows the words for a machine with no Tailscale and no password', async () => {
    await show(async () => ({ ...base, passwordSet: false, listen: undefined, serve: undefined, tailscale: { state: 'not_installed', name: '' },
      proxy: { state: 'on', hosts: ['agora.example.com'] } }));
    const text = host.textContent ?? '';
    expect(text).toContain('Not set. Set one');
    expect(text).toContain('Not running here');
    expect(text).toContain('Not installed');
    expect(text).toContain('agora.example.com');
  });
  it('says it could not read, never a half card', async () => {
    await show(async () => undefined);
    expect(host.querySelector('[role="alert"]')?.textContent).toContain('could not be read');
    expect(host.querySelector('[data-reach]')).toBeNull();
  });
});
