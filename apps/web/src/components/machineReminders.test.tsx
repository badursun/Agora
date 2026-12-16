// @vitest-environment jsdom
import { act } from 'react';
import { createRoot } from 'react-dom/client';
import { expect, it, vi } from 'vitest';
import { setLanguage } from '../i18n';
import { MachineReminders, canSetReminders, REMINDERS_CAPABILITY, type ReminderActions } from './MachineReminders';
import type { MachineModel } from '../net/view';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const machine = { id: 'minipc', name: 'minipc', online: true, capabilities: [REMINDERS_CAPABILITY] } as unknown as MachineModel;
const flush = () => act(async () => { await new Promise((r) => setTimeout(r, 0)); });

it('is offered only by a machine that keeps reminder intervals', () => {
  expect(canSetReminders(machine)).toBe(true);
  expect(canSetReminders({ ...machine, capabilities: [] } as MachineModel)).toBe(false);
});

it('sets the idle reminder to 30 minutes and turns the check-in off', async () => {
  setLanguage('en');
  const actions: ReminderActions = { load: vi.fn(async () => ({ idleMinutes: 5, leaderMinutes: 10 })), save: vi.fn(async (_, r) => r) };
  const host = document.createElement('div');
  document.body.append(host);
  const root = createRoot(host);
  await act(async () => root.render(<MachineReminders machine={machine} actions={actions} />));
  await flush();
  const [idle, leader] = [...host.querySelectorAll('select')] as [HTMLSelectElement, HTMLSelectElement];
  expect(idle.value).toBe('5');
  const pick = (s: HTMLSelectElement, v: string) => { s.value = v; s.dispatchEvent(new Event('change', { bubbles: true })); };
  await act(async () => { pick(idle, '30'); pick(leader, '0'); });
  expect([...idle.options].find((o) => o.value === '30')?.textContent).toBe('30 minutes');
  await act(async () => (host.querySelector('button') as HTMLButtonElement).click());
  await flush();
  expect(actions.save).toHaveBeenCalledWith('minipc', { idleMinutes: 30, leaderMinutes: 0 });
  expect(host.textContent).toContain('Saved');
  act(() => root.unmount());
  host.remove();
});
