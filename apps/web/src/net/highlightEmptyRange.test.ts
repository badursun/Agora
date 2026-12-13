// Replay of the shared-folder pile: an empty range at the front of a line's mark list (end <= start) must not stop the ranges after it
// from being marked (`markRanges` only advances past a range when the text offset reaches its end).
import { expect, it } from 'vitest';
import { markRanges } from './highlight';

it('still marks the ranges that follow an empty one', () => {
  const html = markRanges('abc', [{ start: 0, end: 0, cls: 'e' }, { start: 1, end: 2, cls: 'b' }]);
  expect(html).toBe('a<mark class="b">b</mark>c');
});
it('skips a range the text offset already passed', () => {
  expect(markRanges('abcd', [{ start: 2, end: 3, cls: 'x' }, { start: 0, end: 1, cls: 'late' }])).toContain('<mark class="x">c</mark>');
});
