// Replay of the shared-folder pile: a mailbox subject or preview cut to a length never ends in half an emoji (a lone surrogate).
import { expect, it } from 'vitest';
import type { MessageModel } from '../net/view';
import { parseMailboxMessage } from './chatMailboxParse';

const msg = (body: string): MessageModel => ({ from: 'a', to: 'b', atMs: 1, crossMachine: false, body });
const LONE = /[\ud800-\udbff](?![\udc00-\udfff])|(?<![\ud800-\udbff])[\udc00-\udfff]/;

it('cuts a long subject and a long preview on a whole character', () => {
  const subject = `${'a'.repeat(94)}\u{1F600}${'b'.repeat(40)}`;
  const preview = `${'c'.repeat(118)}\u{1F600}${'d'.repeat(40)}`;
  const p = parseMailboxMessage(msg(`${subject}\n${preview}`));
  expect(p.subject).not.toMatch(LONE);
  expect(p.preview).not.toMatch(LONE);
  const q = parseMailboxMessage(msg(`short subject\n${preview}`));
  expect(q.preview).not.toMatch(LONE);
});
