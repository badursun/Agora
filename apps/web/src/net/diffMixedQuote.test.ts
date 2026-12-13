// Replay of the shared-folder pile: a git header names one path quoted and one not (`a/plain.txt "b/tab\there.txt"`, as git writes a mode
// change of a path that needs quoting on one side); the file's path is the quoted new name, not the whole header line.
import { expect, it } from 'vitest';
import { parseDiff } from './diff';

it('reads the new name of a header whose second path alone is quoted', () => {
  const text = 'diff --git a/plain.txt "b/tab\\there.txt"\nold mode 100644\nnew mode 100755\n';
  expect(parseDiff(text).map((f) => f.path)).toEqual(['tab\there.txt']);
});
