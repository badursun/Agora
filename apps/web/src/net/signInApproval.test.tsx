// @vitest-environment jsdom
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { SignInPage } from '../pages/SignIn';
import { setLanguage, t } from '../i18n';
import { useSignInFlow } from './useSignInFlow';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

// ADR-0067 Amendment A, A5.1: the sign-in screen asks the owner to approve this browser, shows the number, and signs in with the session
// the hub hands to the one poll that finds it approved.
const created = { pairId: '0123456789abcdef0123456789abcdef', number: '731004', pollToken: 'b'.repeat(64), expiresMs: 9 };
let host: HTMLElement;
let root: Root;
let signedIn = 0;
let calls: { url: string; method: string; poll: string | undefined }[] = [];
let answers: Response[] = [];

function Screen() {
  const f = useSignInFlow(undefined, () => { signedIn += 1; });
  return <SignInPage onSubmit={() => {}} notice={f.notice ? t(f.notice) : undefined} approval={f.approval} onAsk={() => { void f.askOwner(); }} onAskAgain={() => { void f.askOwner(); }} />;
}

beforeEach(() => {
  setLanguage('en');
  vi.useFakeTimers();
  signedIn = 0; calls = []; answers = [];
  window.localStorage.clear();
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    calls.push({ url, method: init?.method ?? 'GET', poll: (init?.headers as Record<string, string> | undefined)?.['x-agora-poll'] });
    if (url === '/api/session') return new Response(JSON.stringify({ passwordRequired: false, passwordSet: false }));
    if (url === '/api/pair/browser') return answers.shift() ?? new Response(JSON.stringify(created));
    return answers.shift() ?? new Response(JSON.stringify({ pending: true, expiresMs: 1 }));
  });
  host = document.createElement('div'); document.body.append(host); root = createRoot(host);
});
afterEach(() => { act(() => root.unmount()); host.remove(); vi.useRealTimers(); vi.unstubAllGlobals(); });

const flush = () => act(async () => { for (let i = 0; i < 8; i += 1) await Promise.resolve(); });
const press = async (label: string) => {
  const b = Array.from(host.querySelectorAll('button')).find((x) => x.textContent?.includes(label));
  expect(b, label).toBeTruthy();
  await act(async () => { b!.click(); });
  await flush();
};
const wait = async (ms: number) => { await act(async () => { await vi.advanceTimersByTimeAsync(ms); }); await flush(); };

describe('the sign-in screen asks the owner', () => {
  it('offers it beside the code, shows the number while it waits and signs in with the session of the approving poll', async () => {
    await act(async () => { root.render(<Screen />); });
    await flush();
    await press('Ask the owner to approve this browser');
    expect(host.textContent).toContain('731 004');
    expect(host.textContent).toContain('Waiting for the owner to approve this browser…');
    expect(host.textContent).not.toContain(created.pollToken);
    answers.push(new Response(JSON.stringify({ pending: true, expiresMs: 1 })), new Response(JSON.stringify({ pending: false, outcome: 'approved' }), { headers: { 'x-agora-session': 'SESSIONTOKEN' } }));
    await wait(2_600);
    expect(signedIn).toBe(0);
    expect(window.localStorage.getItem('agora.hubToken')).toBeNull();
    await wait(2_600);
    expect(signedIn).toBe(1);
    expect(window.localStorage.getItem('agora.hubToken')).toBe('SESSIONTOKEN');
    // The token went in the header, never in an address.
    const polls = calls.filter((c) => c.url.startsWith('/api/pair/browser/'));
    expect(polls.length).toBeGreaterThanOrEqual(2);
    for (const c of polls) { expect(c.poll).toBe(created.pollToken); expect(c.url).not.toContain(created.pollToken); }
    // Nothing more is asked once it signed in.
    const before = calls.length;
    await wait(10_000);
    expect(calls.length).toBe(before);
  });

  it('says so when the owner says no, and a second ask is a new request', async () => {
    await act(async () => { root.render(<Screen />); });
    await flush();
    await press('Ask the owner to approve this browser');
    answers.push(new Response(JSON.stringify({ pending: false, outcome: 'denied' })));
    await wait(2_600);
    expect(host.textContent).toContain('The owner did not approve this browser.');
    expect(signedIn).toBe(0);
    await press('Ask again');
    expect(host.textContent).toContain('731 004');
    expect(calls.filter((c) => c.url === '/api/pair/browser' && c.method === 'POST')).toHaveLength(2);
  });

  it('says too many when the hub is full and gives the request up when the screen goes away', async () => {
    answers.push(new Response('', { status: 429 }));
    await act(async () => { root.render(<Screen />); });
    await flush();
    await press('Ask the owner to approve this browser');
    expect(host.textContent).toContain('Too many requests are waiting.');
    expect(host.textContent).not.toContain('Waiting for the owner');
    await press('Ask the owner to approve this browser');
    expect(host.textContent).toContain('731 004');
    act(() => root.unmount());
    const del = calls.find((c) => c.method === 'DELETE');
    expect(del?.poll).toBe(created.pollToken);
    root = createRoot(host);
  });

  it('offers nothing on a screen that was not given the way to ask', async () => {
    await act(async () => { root.render(<SignInPage onSubmit={() => {}} />); });
    expect(host.textContent).not.toContain('Ask the owner');
  });
});
