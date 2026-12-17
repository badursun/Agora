import { describe, expect, it } from 'vitest';
import { freeOfEnded, isSessionId, sessionsOf, startable } from './sessions';

describe('earlier conversations from a machine (ADR-0154)', () => {
  const A = '01a2335a-a458-7e32-96fc-14e39da685ba', B = '01a23366-4373-7921-842f-9a81414008d1';

  it('keeps well-formed ids once, maps the states by number or name, and names an agent only for the states that have one', () => {
    const rows = sessionsOf([
      { sessionId: A, title: 'fix\nthe\tlogin', startedAtMs: '1700000000000', updatedAtMs: 1700000090000, openState: 'NATIVE_SESSION_OPEN_STATE_RUNNING', openAgentId: 'agent-7' },
      { sessionId: A, title: 'again' },
      { sessionId: '--dangerously-skip-permissions', title: 'an option' },
      { sessionId: B, openState: 5, openAgentId: 'agent-9' },
      { sessionId: 'x'.repeat(129) },
    ]);
    expect(rows).toEqual([
      { id: A, title: 'fix the login', startedAtMs: 1700000000000, updatedAtMs: 1700000090000, state: 'running', agentId: 'agent-7' },
      { id: B, title: '', startedAtMs: 0, updatedAtMs: 0, state: 'recent', agentId: '' },
    ]);
    expect(rows.map(startable)).toEqual([false, true]);
  });

  it('cuts titles to 80 characters, keeps at most 50 rows, and reads an unknown state as no agent', () => {
    const many = Array.from({ length: 60 }, (_, i) => ({ sessionId: `s-${i}`, title: 'y'.repeat(200), openState: 99 }));
    const rows = sessionsOf(many);
    expect(rows).toHaveLength(50);
    expect([...rows[0]!.title]).toHaveLength(80);
    expect(rows[0]!.state).toBe('none');
    expect(sessionsOf(undefined)).toEqual([]);
  });

  it('accepts only what the machine would put on a command line', () => {
    expect(isSessionId(A)).toBe(true);
    expect(isSessionId('-x')).toBe(false);
    expect(isSessionId('a b')).toBe(false);
    expect(isSessionId('')).toBe(false);
  });
});

// Fork (t-1797364488373636): a conversation the machine names as held by an agent this window knows as closed was shown with "Go to its
// agent", which opened a closed agent that could neither run nor resume it (seen on minipc, 2026-12-16).
describe('a conversation held by an agent the window knows as ended', () => {
  const rows = sessionsOf([
    { sessionId: 's-closed', title: 'Closed', openState: 2, openAgentId: 'agent-7' },
    { sessionId: 's-running', title: 'Running', openState: 2, openAgentId: 'agent-8' },
    { sessionId: 's-restart', title: 'Restart', openState: 3, openAgentId: 'agent-9' },
    { sessionId: 's-free', title: 'Free', openState: 1 },
  ]);

  it('is offered as free, and only that one', () => {
    const out = freeOfEnded(rows, (id) => id === 'agent-7');
    expect(out.map((r) => [r.id, r.state, r.agentId])).toEqual([
      ['s-closed', 'none', ''], ['s-running', 'running', 'agent-8'], ['s-restart', 'interrupted', 'agent-9'], ['s-free', 'none', ''],
    ]);
    expect(startable(out[0]!)).toBe(true);
    expect(out[0]!.title).toBe('Closed');
  });

  it('keeps every row as the machine said when no holder is known as ended', () => {
    expect(freeOfEnded(rows, () => false)).toEqual(rows);
  });
});
