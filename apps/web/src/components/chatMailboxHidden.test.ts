// Evidence audit M1.5, web round 3 (2026-12-13): a Team chat channel's name is drawn as a row of the chat place's list. It comes from the
// message's `[#name]` prefix (read from the escaped body) or from its `to`, which the mesh takes as any `#...` string an agent sends.
import { describe, expect, it } from 'vitest';
import type { MessageModel } from '../net/view';
import { parseMailboxMessage } from './chatMailboxParse';

const msg = (to: string, body: string): MessageModel => ({ from: 'a', to, atMs: 1, crossMachine: false, body });

describe('a channel name an agent chose', () => {
  it('has no hidden or direction-changing character, from its `to` or from its body prefix', () => {
    const viaTo = parseMailboxMessage(msg('#ro‮om​\u{E0069}', 'hello')).channel ?? '';
    const viaBody = parseMailboxMessage(msg('#x', '[#ro‮om] hello')).channel ?? '';
    for (const channel of [viaTo, viaBody]) {
      expect(channel).toContain('#ro');
      expect(channel).not.toMatch(/[‪-‮⁦-⁩​-‏]|[\u{E0000}-\u{E007F}]/u);
      expect(channel).toContain('\\u{202e}');
    }
  });
});
