// @vitest-environment jsdom
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { PairingUi } from '../components/Pairing';
import { thisDevice, type Device, type KeyStore } from './approval';
import { endorseMessage, fromHex } from './devices';
import type { Live, LinkState } from './live';
import type { PairCard } from './pairing';
import { usePairing } from './usePairing';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

// ADR-0067 Amendment A, A5.2: "Also trust it" signs, with this window's own device, an endorsement of exactly the device on the card,
// and sends it with the approval; without a signer, or unticked, nothing but the approval goes.
function memoryStore(): KeyStore {
  let saved: Awaited<ReturnType<KeyStore['load']>>;
  return { load: async () => saved, save: async (d) => { saved = d; } };
}

let host: HTMLElement;
let root: Root;
let ui: PairingUi | undefined;
const sent: { pairApprove?: { pairId: Uint8Array; replace?: boolean; endorsement?: Record<string, unknown> }; pairDeny?: unknown }[] = [];

function Probe({ api, signer }: { api: Live; signer?: Device }) {
  ui = usePairing(api, 'live' as LinkState, 'owner', undefined, signer).ui;
  return null;
}

const key = new Uint8Array(65).fill(9); key[0] = 4;
const card: PairCard = { id: 'aa', pairId: new Uint8Array([1, 2]), kind: 'browser', name: 'Chrome · macOS', address: '203.0.113.7', number: '731004', expiresMs: 9, device: { deviceId: 'web-3fa9c1', name: 'Chrome · macOS', publicKey: key } };

const api = (fail?: string): Live => ({ command: vi.fn(async (_node: string, c: (typeof sent)[number]) => { sent.push(c); if (fail && c.pairApprove?.endorsement) throw Object.assign(new Error('x'), { code: fail }); return {}; }) }) as unknown as Live;
const mount = async (a: Live, signer?: Device) => { await act(async () => { root.render(<Probe api={a} {...(signer ? { signer } : {})} />); }); };

beforeEach(() => { sent.length = 0; ui = undefined; host = document.createElement('div'); document.body.append(host); root = createRoot(host); });
afterEach(() => { act(() => root.unmount()); host.remove(); });

describe('trusting the device on the card in the same press (A5.2)', () => {
  it('signs an endorsement of exactly the card\'s device for every machine, and sends it with the approval', async () => {
    const me = await thisDevice(memoryStore());
    await mount(api(), me);
    expect(ui?.canTrust).toBe(true);
    expect(await ui!.onAnswer(card, true, false, true)).toBe('ok');
    const e = sent.find((c) => c.pairApprove)?.pairApprove?.endorsement as { deviceId: string; publicKey: Uint8Array; name: string; nodes: string[]; issuedAtMs: number; expiresAtMs: number; endorserDeviceId: string; signature: Uint8Array };
    expect(e).toMatchObject({ deviceId: 'web-3fa9c1', name: 'Chrome · macOS', nodes: [], endorserDeviceId: me.id });
    expect([...e.publicKey]).toEqual([...key]);
    const ok = await crypto.subtle.verify({ name: 'ECDSA', hash: 'SHA-256' }, me.keys.publicKey, e.signature as BufferSource, endorseMessage(e) as BufferSource);
    expect(ok).toBe(true);
  });

  it('sends the approval alone when unticked, when the card has no device, and when this window cannot sign', async () => {
    const me = await thisDevice(memoryStore());
    await mount(api(), me);
    await ui!.onAnswer(card, true, false, false);
    await ui!.onAnswer({ ...card, device: undefined }, true, false, true);
    await mount(api());
    expect(ui?.canTrust).toBe(false);
    await ui!.onAnswer(card, true, false, true);
    const approvals = sent.filter((c) => c.pairApprove);
    expect(approvals).toHaveLength(3);
    for (const a of approvals) expect(a.pairApprove).not.toHaveProperty('endorsement');
  });

  it('says the trust failed (the card stays, the sign-in alone can still be allowed) when the hub refuses with the trust attached', async () => {
    const me = await thisDevice(memoryStore());
    await mount(api('protocol.invalid_message'), me);
    expect(await ui!.onAnswer(card, true, false, true)).toBe('trust-failed');
    expect(await ui!.onAnswer(card, true, false, false)).toBe('ok');
  });
});
