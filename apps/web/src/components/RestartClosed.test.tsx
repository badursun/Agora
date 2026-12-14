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
