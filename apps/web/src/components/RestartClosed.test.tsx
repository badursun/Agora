// @vitest-environment jsdom
import { act } from 'react';
import { createRoot } from 'react-dom/client';
import { expect, it, vi } from 'vitest';
import { setLanguage, t } from '../i18n';
import type { AgentTileModel } from '../model';
import { RestartAgentContext } from './CloseAgent';
import { RestartClosed } from './RestartClosed';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

it.each([true, false])('confirms the exact saved options before starting, new conversation %s', async fresh => {
  setLanguage('en');
  const host = document.createElement('div');
  document.body.append(host);
  const root = createRoot(host);
  const agent: AgentTileModel = { id: 'm/a', name: 'Parser', accent: '#fff', machineId: 'm', machine: 'Laptop',
    closed: true, workspace: '/a', state: 'idle', terminal: true, preview: '' };
  const plan = { agentId: 'a', runId: 'abc', path: '/a', projectId: 'p', kind: 'probe', accountId: 'none',
    settings: [{id: 'effort', value: 'high'}], launchOptions: ['skip'], skipsPermissions: true, sessionId: 'last' };
  const closed = { available: () => true, inspect: vi.fn(async () => plan), start: vi.fn(async () => {}) };
  try {
    act(() => root.render(<RestartAgentContext.Provider value={{ closed, plan: vi.fn(), open: vi.fn() }}>
      <RestartClosed agent={agent} />
    </RestartAgentContext.Provider>));
    await act(async () => host.querySelector('button')!.click());
    expect(closed.inspect).toHaveBeenCalledWith('m', 'a');
    expect(closed.start).not.toHaveBeenCalled();
    expect(document.body.textContent).toContain(t('restart-skip'));
    expect(document.body.textContent).toContain('high');
    const label = t(fresh ? 'start-session-new' : 'restart-last');
    await act(async () => Array.from(document.querySelectorAll('button')).find(b => b.textContent === label)!.click());
    expect(closed.start).toHaveBeenCalledWith('m', plan, fresh);
  } finally { act(() => root.unmount()); host.remove(); }
});

it.each([true, false])('only offers a replacement for the inspected revision, matching %s', async matching => {
  setLanguage('en');
  const host = document.createElement('div');
  document.body.append(host);
  const root = createRoot(host);
  const agent: AgentTileModel = { id: 'm/a', name: 'Parser', accent: '#fff', machineId: 'm', machine: 'Laptop',
    closed: true, workspace: '/a', state: 'idle', terminal: true, preview: '' };
  const plan = { agentId: 'a', runId: 'abc', path: '/a', projectId: 'p', kind: 'probe', accountId: 'none',
    settings: [], launchOptions: [], skipsPermissions: false, sessionId: 'last', promptRevision: 'old' };
  const closed = { available: () => true, inspect: vi.fn(async () => plan), start: vi.fn(async () => {}) };
  const prompts = { available: () => true, read: vi.fn(async () => ({
    name: 'review', text: 'Old instructions', revision: matching ? 'old' : 'different',
    replacementRevision: 'next', replacementText: 'New instructions',
  })), upgrade: vi.fn(async () => {}) };
  try {
    act(() => root.render(<RestartAgentContext.Provider value={{ closed, prompts, plan: vi.fn(), open: vi.fn() }}>
      <RestartClosed agent={agent} />
    </RestartAgentContext.Provider>));
    expect(prompts.read).not.toHaveBeenCalled();
    await act(async () => host.querySelector('button')!.click());
    const upgrade = Array.from(document.querySelectorAll('button')).find(b => b.textContent === t('prompt-upgrade'));
    expect(!!upgrade).toBe(matching);
    expect(prompts.upgrade).not.toHaveBeenCalled();
    if (upgrade) {
      expect(document.body.textContent).toContain('Old instructions');
      expect(document.body.textContent).toContain('New instructions');
      await act(async () => upgrade.click());
      expect(prompts.upgrade).toHaveBeenCalledWith('m', plan, 'next');
    }
    expect(closed.start).not.toHaveBeenCalled();
  } finally { act(() => root.unmount()); host.remove(); }
});

// ADR-0192 (fork): on a machine that takes it, the choices can be made again; untouched ones send the kept plan as it was.
const choosingKind = { kind: 'probe', name: 'Probe', installed: true,
  options: [{ id: 'skip', label: 'option-skip-permissions', skipsPermissions: true }, { id: 'fast', label: 'fast', skipsPermissions: false }],
  settings: [{ id: 'effort', name: 'Effort', values: ['low', 'high'], defaultValue: '' }] };

async function openChoosing(plan: object) {
  setLanguage('en');
  const host = document.createElement('div');
  document.body.append(host);
  const root = createRoot(host);
  const agent: AgentTileModel = { id: 'm/a', name: 'Parser', accent: '#fff', machineId: 'm', machine: 'Laptop',
    closed: true, workspace: '/a', state: 'idle', terminal: true, preview: '' };
  const closed = { available: () => true, choose: () => true, kinds: vi.fn(async () => [choosingKind]),
    inspect: vi.fn(async () => plan), start: vi.fn(async () => {}) };
  act(() => root.render(<RestartAgentContext.Provider value={{ closed, plan: vi.fn(), open: vi.fn() } as never}>
    <RestartClosed agent={agent} />
  </RestartAgentContext.Provider>));
  await act(async () => host.querySelector('button')!.click());
  await act(async () => {});
  const press = async (label: string) => act(async () => Array.from(document.querySelectorAll('button')).find(b => b.textContent?.includes(label))!.click());
  return { closed, press, done: () => { act(() => root.unmount()); host.remove(); } };
}

const asking = { agentId: 'a', runId: 'abc', path: '/a', projectId: 'p', kind: 'probe', accountId: 'none',
  settings: [], launchOptions: [], skipsPermissions: false, sessionId: 'last' };

it('lets the person choose to act without asking again, after the confirmation', async () => {
  const { closed, press, done } = await openChoosing(asking);
  try {
    expect(closed.kinds).toHaveBeenCalledWith('m');
    expect(document.querySelector('[data-restart-choices]')).not.toBeNull();
    await press(t('start-permission-skip'));
    // Not chosen until confirmed.
    expect(document.body.textContent).toContain(t('start-permission-skip-yes'));
    await press(t('start-permission-skip-yes'));
    expect(document.body.textContent).toContain(t('restart-skip'));
    await press(t('restart-last'));
    expect(closed.start).toHaveBeenCalledWith('m', { ...asking, launchOptions: ['skip'], skipsPermissions: true }, false);
  } finally { done(); }
});

it('sends the kept plan untouched, and asks again when the person goes back to asking', async () => {
  const skipping = { ...asking, launchOptions: ['skip'], skipsPermissions: true, settings: [{ id: 'effort', value: 'high' }] };
  const first = await openChoosing(skipping);
  try {
    await first.press(t('restart-last'));
    expect(first.closed.start).toHaveBeenCalledWith('m', skipping, false);
  } finally { first.done(); }
  const second = await openChoosing(skipping);
  try {
    await second.press(t('start-permission-ask'));
    await second.press(t('start-session-new'));
    expect(second.closed.start).toHaveBeenCalledWith('m', { ...skipping, launchOptions: [], skipsPermissions: false }, true);
  } finally { second.done(); }
});
