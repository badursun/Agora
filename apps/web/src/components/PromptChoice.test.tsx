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
