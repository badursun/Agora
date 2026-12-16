// @vitest-environment jsdom
// Fork (#1283, t-1797364488373031): the left list keeps its order unless the person chose to sort it by what needs them.
import { expect, it, vi } from 'vitest';

it('keeps a fixed order by default, and sorts only when the person turned it off', async () => {
  localStorage.clear();
  vi.resetModules();
  expect((await import('./fleetPrefs')).fixedOrderNow()).toBe(true);
  localStorage.setItem('fleet.fixedOrder', 'false');
  vi.resetModules();
  expect((await import('./fleetPrefs')).fixedOrderNow()).toBe(false);
});
