// @vitest-environment jsdom
import { act, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { expect, it } from 'vitest';
import type { PromptSelection, SharedSource } from '../net/share';
import { PromptChoice } from './PromptChoice';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

it('filters by project and kind and edits only the selected copy', async () => {
  const item = { name: 'review', kind: 'system_prompt', hash: '0123456789ab',
    scope: { projectId: 'p', kinds: ['cli'] }, systemPrompt: { description: 'Review', text: 'Read the diff' } };
  const source = { list: async () => [item,
    { ...item, name: 'other', scope: { projectId: 'q', kinds: [] } },
    { ...item, name: 'tool', scope: { projectId: '', kinds: ['other'] } },
    { ...item, name: 'global', scope: { projectId: '', kinds: [] } },
  ] } as unknown as SharedSource;
  function Form() {
    const [value, change] = useState<PromptSelection>();
    return <PromptChoice source={source} project="p" kind="cli" value={value} change={change} disabled={false} />;
  }
  const host = document.createElement('div');
  const root = createRoot(host);
  await act(async () => root.render(<Form />));
  const select = host.querySelector('select')!;
  expect(Array.from(select.options, o => o.value)).toEqual(['', 'review', 'global']);
  const choose = (name: string) => act(() => {
    select.value = name;
    select.dispatchEvent(new Event('change', { bubbles: true }));
  });
  await choose('review');
  expect(host.querySelector('pre')?.textContent).toBe('Read the diff');
  await act(() => host.querySelector('input')!.click());
  expect(host.querySelector('textarea')?.value).toBe('Read the diff');
  await choose('global');
  expect(host.querySelector('textarea')).toBeNull();
  await choose('');
  expect(host.querySelector('pre')).toBeNull();
  await act(() => root.unmount());
});

it('suggests only a chosen public role revision and never selects it automatically', async () => {
  const item = { name: 'review', kind: 'system_prompt', hash: '0123456789ab', signer: 'device', issuedMs: 1,
    scope: { projectId: '', kinds: [] }, systemPrompt: { description: 'Review', text: 'Read the diff' } };
  const host = document.createElement('div');
  const root = createRoot(host);
  const show = async (project = 'p', role = 'leader', issuedMs = 1) => {
    const source = { list: async () => [{ ...item, issuedMs }] } as unknown as SharedSource;
    function Form() {
      const [value, change] = useState<PromptSelection>();
      return <PromptChoice source={source} role={role} project={project} kind="cli" value={value} change={change} disabled={false} />;
    }
    await act(async () => root.render(<Form />));
    const select = host.querySelector('select')!;
    expect(select.value).toBe('');
    return select;
  };
  const select = await show();
  await act(() => {
    select.value = 'review';
    select.dispatchEvent(new Event('change', { bubbles: true }));
  });
  await act(() => host.querySelectorAll('input')[1]!.click());
  await act(() => host.querySelector('input')!.click());
  expect(host.querySelectorAll('input')).toHaveLength(1);
  expect((await show()).options[1]!.text).toContain('review · ');
  expect((await show('q')).options[1]!.text).toBe('review');
  expect((await show('p', 'developer')).options[1]!.text).toBe('review');
  expect((await show('p', 'leader', 2)).options[1]!.text).toBe('review');
  await act(() => root.unmount());
  localStorage.removeItem('role-prompt-v1.' + JSON.stringify(['p', 'cli', 'leader']));
});
