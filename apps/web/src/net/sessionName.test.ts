// ADR-0190 (fork): the window keeps the name its machine read of an agent's conversation (`AgentSessionNamed`, the snapshot's
// `session_name`) and shows it on the agent's tile; an empty name clears it.
import { describe, expect, it } from 'vitest';
import { applyEvent, emptyView, fromSnapshot, tiles } from './view';
import { sessionNameOk } from './sessionRename';

describe("an agent's conversation name", () => {
  it('comes from its machine, is shown on its tile and cleared by an empty name', () => {
    const v = emptyView();
    applyEvent(v, 1, { producerId: 'n', body: 'agentStarted', agentStarted: { agentId: 'a', nodeId: 'n', kind: 'codex' } });
    expect(tiles(v)[0]?.sessionName).toBeUndefined();
    applyEvent(v, 2, { producerId: 'n', body: 'agentSessionNamed', agentSessionNamed: { agentId: 'a', name: 'Billing work' } });
    expect(tiles(v)[0]?.sessionName).toBe('Billing work');
    applyEvent(v, 3, { producerId: 'n', body: 'agentSessionNamed', agentSessionNamed: { agentId: 'a', name: '' } });
    expect(tiles(v)[0]?.sessionName).toBeUndefined();
    const s = fromSnapshot({ agents: [{ agentId: 'n/b', nodeId: 'n', kind: 'claude-code', running: true, sessionName: 'Login fix' }] });
    expect(tiles(s)[0]?.sessionName).toBe('Login fix');
  });

  it('is checked before it is sent', () => {
    expect(sessionNameOk('Login fix')).toBe(true);
    for (const bad of ['', ' padded', 'x'.repeat(81), 'a\u0007b']) expect(sessionNameOk(bad), bad).toBe(false);
  });
});
