// @vitest-environment jsdom
import { act } from 'react';
import { createRoot } from 'react-dom/client';
import { expect, it, vi } from 'vitest';
import { WIRE_ROLE } from '../net/team';
import type { CommandBody } from '../net/live';
import { RoleBrief } from './RoleBrief';
import Specialists from './Specialists';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
const definition = { name: 'Design', icon: 'palette', instructions: 'Check keyboard access', base: WIRE_ROLE.developer,
  role: { id: 2, revision: 2 } };
const data = { projectId: 'p', teamVersion: 3, definitions: [definition] };
const identity = { agent: 'a', node: 'n', firstRun: '01'.repeat(16) };

it('assigns only a running member of the base role at the displayed version', async () => {
  const host = document.createElement('div');
  const root = createRoot(host);
  const send = vi.fn(async (_: { node: string; body: CommandBody }) => ({ specialistCatalogue: data }));
  await act(async () => root.render(<Specialists project="p" node="n" version="3" send={send}
    rows={[{ state: 'live', member: { identity, role: 'developer', boundRun: '02'.repeat(16) } },
      { state: 'live', member: { identity: { ...identity, agent: 'b' }, role: 'reviewer', boundRun: '03'.repeat(16) } }]} />));
  const select = host.querySelector('select')!;
  expect(select.options.length).toBe(2);
  await act(async () => {
    select.value = '0';
    select.dispatchEvent(new Event('change', { bubbles: true }));
  });
  expect(send.mock.calls[1]?.[0]).toMatchObject({ node: 'n', body: { specialistRequest: {
    expectedTeamVersion: { low: 3, high: 0 }, assign: { role: definition.role,
      runId: new Uint8Array(16).fill(2), agent: { nodeId: 'n', agentId: 'a', firstRunId: new Uint8Array(16).fill(1) } },
  } } });
  act(() => root.unmount());
});

it('loads a saved brief on demand and only inserts it when chosen', async () => {
  const host = document.createElement('div');
  const root = createRoot(host);
  const change = vi.fn();
  const send = vi.fn(async () => ({ specialistCatalogue: data }));
  act(() => root.render(<RoleBrief role="developer" source={{ project: 'p', node: '', version: '3', send }} value="" change={change} />));
  expect(send).not.toHaveBeenCalled();
  await act(async () => { host.querySelector('button')!.click(); });
  expect(change).not.toHaveBeenCalled();
  act(() => host.querySelector('button')!.click());
  expect(change).toHaveBeenCalledWith('Design\nCheck keyboard access');
  act(() => root.unmount());
});

it('hides the editor if the hub reports an older local writer', async () => {
  const host = document.createElement('div');
  const root = createRoot(host);
  const send = vi.fn(async () => { throw Object.assign(new Error(), { code: 'protocol.capability_missing' }); });
  await act(async () => root.render(<Specialists project="p" node="old" version="3" send={send} rows={[]} />));
  expect(send).toHaveBeenCalledOnce();
  expect(host.childElementCount).toBe(0);
  act(() => root.unmount());
});

// ADR-0188 (fork): the owner writes a project's own text for a built-in role, the leader's too, and can remove it.
it('saves and removes a role text for this project', async () => {
  const host = document.createElement('div');
  const root = createRoot(host);
  const withText = { ...data, roleTexts: [{ role: WIRE_ROLE.reviewer, text: 'Check both themes.' }] };
  const send = vi.fn(async (_: { node: string; body: CommandBody }) => ({ specialistCatalogue: withText }));
  vi.spyOn(window, 'confirm').mockReturnValue(true);
  await act(async () => root.render(<Specialists project="p" node="n" version="3" send={send} rows={[]} />));
  const card = (role: string) => host.querySelector(`[data-role-text="${role}"]`)!;
  expect(card('reviewer').textContent).toContain('Check both themes.');
  const write = [...card('leader').querySelectorAll('button')].find(b => b.textContent === 'Write')!;
  await act(async () => write.click());
  const box = card('leader').querySelector('textarea')!;
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value')!.set!.call(box, 'Plan the week.');
    box.dispatchEvent(new Event('input', { bubbles: true }));
  });
  await act(async () => card('leader').querySelector('form')!.requestSubmit());
  expect(send.mock.calls.at(-2)?.[0].body).toMatchObject({ specialistRequest: {
    roleTextSet: { role: WIRE_ROLE.leader, text: 'Plan the week.' } } });
  const remove = [...card('reviewer').querySelectorAll('button')].find(b => b.textContent === 'Delete')!;
  await act(async () => remove.click());
  expect(send.mock.calls.at(-2)?.[0].body).toMatchObject({ specialistRequest: { roleTextClear: WIRE_ROLE.reviewer } });
  act(() => root.unmount());
});
