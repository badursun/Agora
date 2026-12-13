import { expect, it } from 'vitest';
import { isFormerLeader, type TeamV } from './team';

const member = (node: string, agent: string, role: 'leader' | 'developer') => ({ identity: { node, agent, firstRun: '01'.repeat(16) }, role });
const team = (members: TeamV['members'], extra: Partial<TeamV> = {}): TeamV => ({ projectId: 'p', writer: '', version: '3', members, ...extra });

// t-6710: "(former leader)" is only a comparison of the leader a history line names with the team the window holds.
it('is a former leader only when the held team has another leader or none', () => {
  const now = team([member('g', 'lead', 'leader'), member('m', 'dev', 'developer')]);
  expect(isFormerLeader(now, 'g/lead')).toBe(false); // the leader in force
  expect(isFormerLeader(now, 'g/old')).toBe(true); // another agent leads now
  expect(isFormerLeader(now, 'h/lead')).toBe(true); // the same agent id on another machine is another agent
  expect(isFormerLeader(team([member('m', 'dev', 'developer')]), 'g/lead')).toBe(true); // removed altogether: no leader now
  expect(isFormerLeader(team([]), 'g/lead')).toBe(true);
});

it('says nothing when the window holds no team, or one that missed a change', () => {
  expect(isFormerLeader(undefined, 'g/lead')).toBe(false);
  expect(isFormerLeader(team([member('g', 'other', 'leader')], { stale: true }), 'g/lead')).toBe(false);
});
