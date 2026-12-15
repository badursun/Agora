import { describe, expect, it, vi } from 'vitest';
import { loadReach } from './hubReach';

const good = {
  passwordSet: true, listen: { addr: '0.0.0.0:7443', beyondLoopback: true, lan: true, tailnet: false, public: false },
  tailscale: { state: 'ok', name: 'box.tail1234.ts.net' }, serve: { name: 'box.tail1234.ts.net', port: 8443 }, foreignServe: false,
  funnel: false, proxy: { state: 'off', hosts: [], header: '' }, names: ['box.tail1234.ts.net'], publicUrlHost: '',
};
const answer = (body: unknown, status = 200) => vi.fn(async () => new Response(JSON.stringify(body), { status }));

// ADR-0067 Amendment A, A2: the window takes only the shape it expects; anything else is "could not be read", never half a place.
describe('loadReach', () => {
  it('reads the owner\'s answer with the session token and keeps only what the place shows', async () => {
    const f = answer(good);
    const r = await loadReach('tok', f as unknown as typeof fetch);
    expect(f).toHaveBeenCalledWith('/api/reach', { headers: { accept: 'application/json', authorization: 'Bearer tok' } });
    expect(r).toEqual({
      passwordSet: true, listen: { addr: '0.0.0.0:7443', beyondLoopback: true, public: false }, tailscale: { state: 'ok', name: 'box.tail1234.ts.net' },
      serve: { name: 'box.tail1234.ts.net', port: 8443 }, foreignServe: false, funnel: false, proxy: { state: 'off', hosts: [] }, names: ['box.tail1234.ts.net'],
    });
  });
  it('accepts a hub with no listener and no rule', async () => {
    const r = await loadReach('t', answer({ ...good, listen: null, serve: null }) as unknown as typeof fetch);
    expect(r?.listen).toBeUndefined();
    expect(r?.serve).toBeUndefined();
  });
  it('says nothing for a refusal, a failed read or an answer of another shape', async () => {
    expect(await loadReach('t', answer({}, 403) as unknown as typeof fetch)).toBeUndefined();
    expect(await loadReach('t', (async () => { throw new Error('down'); }) as unknown as typeof fetch)).toBeUndefined();
    for (const bad of [{ ...good, passwordSet: 'yes' }, { ...good, tailscale: { state: 'wide-open', name: '' } }, { ...good, proxy: { state: 'on', hosts: [1] } },
      { ...good, names: 'x' }, { ...good, serve: { name: 'a', port: '8443' } }, { ...good, tailscale: undefined }]) {
      expect(await loadReach('t', answer(bad) as unknown as typeof fetch), JSON.stringify(bad)).toBeUndefined();
    }
  });
});
