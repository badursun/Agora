// Replay of the shared-folder pile (agent-224's plan: the test first, red on main, then the fix): a machine the owner named keeps its name when it
// announces itself again (a reconnect), as it keeps its resources and its update state (`view.ts` nodeOnline).
import { expect, it } from 'vitest';
import { applyEvent, emptyView, machines } from './view';

it('keeps the owner\'s name for a machine when it comes online again', () => {
  const v = emptyView();
  let pos = 0;
  const ev = (producerId: string, body: string, value: object) => applyEvent(v, ++pos, { producerId, body, [body]: value } as Parameters<typeof applyEvent>[2]);
  ev('n1', 'nodeOnline', { nodeId: 'n1', hostname: 'workstation' });
  ev('hub', 'nodeRenamed', { nodeId: 'n1', displayName: 'Build server' });
  ev('n1', 'nodeOnline', { nodeId: 'n1', hostname: 'workstation' });
  const m = machines(v).find((x) => x.id === 'n1');
  expect([m?.name, m?.displayName]).toEqual(['Build server', 'Build server']);
});
