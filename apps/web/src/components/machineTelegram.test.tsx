// @vitest-environment jsdom
import { act } from 'react';
import { createRoot } from 'react-dom/client';
import { expect, it, vi } from 'vitest';
import { setLanguage } from '../i18n';
import { MachineTelegram, canTelegram, tokenShape, TELEGRAM_CAPABILITY, type TelegramActions, type TelegramView } from './MachineTelegram';
import type { MachineModel } from '../net/view';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const machine = { id: 'minipc', name: 'minipc', online: true, capabilities: [TELEGRAM_CAPABILITY] } as unknown as MachineModel;
const off: TelegramView = { enabled: false, tokenSet: false, tokenHint: '', ownerUserId: '0', state: 1, language: '' };
const TOKEN = '123456:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA';
const flush = () => act(async () => { await new Promise((r) => setTimeout(r, 0)); });

it('is offered only by a machine that runs the bridge', () => {
  expect(canTelegram(machine)).toBe(true);
  expect(canTelegram({ ...machine, capabilities: [] } as MachineModel)).toBe(false);
  expect(canTelegram({ ...machine, online: false } as MachineModel)).toBe(false);
  expect(tokenShape(TOKEN)).toBe(true);
  expect(tokenShape('123')).toBe(false);
});

it('saves the token and the user id, and never shows the token again', async () => {
  setLanguage('en');
  const saved: TelegramView = { enabled: true, tokenSet: true, tokenHint: 'AAAA', ownerUserId: '4242', state: 3, language: 'en' };
  const actions: TelegramActions = { load: vi.fn(async () => off), save: vi.fn(async () => saved), test: vi.fn(async () => saved) };
  const host = document.createElement('div');
  document.body.append(host);
  const root = createRoot(host);
  await act(async () => root.render(<MachineTelegram machine={machine} actions={actions} />));
  await flush();
  const type = (el: Element, value: string) => {
    const input = el as HTMLInputElement;
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')?.set?.call(input, value);
    input.dispatchEvent(new Event('input', { bubbles: true }));
  };
  await act(async () => (host.querySelector('input[type=checkbox]') as HTMLInputElement).click());
  const [token, user] = [...host.querySelectorAll("input.kit-input")] as [HTMLInputElement, HTMLInputElement];
  await act(async () => { type(token, TOKEN); type(user, '4242'); });
  await act(async () => (host.querySelectorAll('button')[0] as HTMLButtonElement).click());
  await flush();
  expect(actions.save).toHaveBeenCalledWith('minipc', expect.objectContaining({ enabled: true, botToken: TOKEN, ownerUserId: '4242' }));
  expect((token as HTMLInputElement).value).toBe('');
  expect((token as HTMLInputElement).placeholder).toContain('AAAA');
  expect(host.textContent).toContain('Working');
  expect(host.innerHTML).not.toContain(TOKEN);
  act(() => root.unmount());
  host.remove();
});
