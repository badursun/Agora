import { expect, it } from 'vitest';
import { assignmentLabels } from '../components/Specialists';
import { WIRE_ROLE, type TeamV } from '../net/team';

it('shows a specialty beside only the exact named agent, run and team version', async () => {
  const identity = { node: 'n', agent: 'a', firstRun: '01'.repeat(16) };
  const team: TeamV = { projectId: 'p', writer: 'n', version: '4', members: [
    { identity, role: 'developer', boundRun: '02'.repeat(16) },
  ] };
  const role = { id: 2, revision: 3 };
  const catalogue = { projectId: 'p', teamVersion: 4, definitions: [
    { name: 'Design', role, base: WIRE_ROLE.developer },
  ], assignments: [
    { agent: { nodeId: 'n', agentId: 'a', firstRunId: new Uint8Array(16).fill(1) }, runId: new Uint8Array(16).fill(2), role },
  ] };
  const send = async () => ({ specialistCatalogue: catalogue });
  expect((await assignmentLabels(send, team)).get(JSON.stringify(['n', 'a', identity.firstRun]))).toBe('Design');
  expect((await assignmentLabels(send, { ...team, version: '5' })).size).toBe(0);
  catalogue.assignments[0]!.runId.fill(3);
  expect((await assignmentLabels(send, team)).size).toBe(0);
  catalogue.assignments[0]!.runId.fill(2);
  catalogue.definitions[0]!.role = { ...role, revision: 4 };
  expect((await assignmentLabels(send, team)).size).toBe(0);
});
