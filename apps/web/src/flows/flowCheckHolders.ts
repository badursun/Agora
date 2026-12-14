import type { Flow } from './flow';
import { edgeAt, edgeKeysOf } from './flowEdit';

/** Each part that can hold the task or its review when a check runs, and the check's one-based step number. */
export function checksByHolder(flow: Flow): Map<string, number[]> {
  const checks = new Map<string, Set<number>>();
  const seen = flow.steps.map(() => new Set<string | undefined>());
  const pending: { index: number; holder?: string }[] = [{ index: 0 }];
  for (const { index, holder } of pending) {
    const step = flow.steps[index]!;
    // At a give, the previous holder makes no difference to the assignment after this step.
    const nextHolder = step.kind === 'give' ? step.slot : holder;
    const visited = seen[index]!;
    if (visited.has(nextHolder)) continue;
    visited.add(nextHolder);

    if (step.kind === 'check' && nextHolder !== undefined) {
      const steps = checks.get(nextHolder) ?? new Set<number>();
      steps.add(index + 1);
      checks.set(nextHolder, steps);
    }

    for (const key of edgeKeysOf(step)) {
      const edge = edgeAt(step, key);
      for (const target of [edge?.to, edge?.exhausted?.to]) {
        // Returning to take ends this run. The next task starts without an assignment.
        if (target !== undefined && flow.steps[target]?.kind !== 'take') {
          pending.push({ index: target, holder: nextHolder });
        }
      }
    }
  }
  return new Map([...checks].map(([holder, steps]) => [holder, [...steps].sort((a, b) => a - b)]));
}
