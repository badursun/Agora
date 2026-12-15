import { expect, it } from 'vitest';
import { readFlow } from './flowRead';

// Keep the numbers independent of the reader, as in agora-core's flow tests. For byte limits,
// use a multibyte word whose last byte is ASCII when the requested length is odd.
const word = (bytes: number) => 'ü'.repeat(Math.floor(bytes / 2)) + 'x'.repeat(bytes % 2);
const read = (text: string) => readFlow(new TextEncoder().encode(text));
const head = "format=1\nname='f'\n";
const take = head + "[[steps]]\nid='t'\nkind='take'\n";
const check = (fields: string) => head + "[[steps]]\nid='c'\nkind='check'\n" + fields +
  "\nnext='b'\n[[steps]]\nid='b'\nkind='branch'\nif_true='t'\nif_false='t'\n[[steps]]\nid='t'\nkind='take'\nnext='c'\n";

it('accepts a full 64 KiB document and refuses one more byte before parsing', () => {
  const prefix = take + "next='t'\n#";
  for (const n of [65535, 65536]) expect(read(prefix.padEnd(n, 'x')).ok).toBe(true);
  expect(read(prefix.padEnd(65537, 'x'))).toEqual({ ok: false, error: { code: 'too_large', at: '', key: '' } });
});

const limits: [string, number, string, string, (n: number) => string][] = [
  ['steps', 64, '', 'steps', n => head + Array.from({ length: n }, (_, i) =>
    "[[steps]]\nid='s" + i + "'\nkind='take'\nnext='s" + ((i + 1) % n) + "'\n").join('')],
  ['label bytes', 32, 't', 'label', n => take + "next='t'\nlabel='" + word(n) + "'"],
  ['argument count', 64, 'c', 'argv', n => check('argv=[' + Array(n).fill("'x'").join(',') + ']')],
  ['argument bytes', 4096, 'c', 'argv', n => check("argv=['x','" + word(n) + "']")],
  ['directory bytes', 4096, 'c', 'dir', n => check("argv=['x']\ndir='" + word(n) + "'")],
  ['variable count', 32, 'c', 'env', n => check("argv=['x']\nenv={" +
    Array.from({ length: n }, (_, i) => 'N' + i + "='x'").join(',') + '}')],
  ['variable name bytes', 128, 'c', 'env', n => check("argv=['x']\nenv={" + 'X'.repeat(n) + "='x'}")],
  ['variable value bytes', 4096, 'c', 'env', n => check("argv=['x']\nenv={A='" + word(n) + "'}")],
  ['metric prefix bytes', 256, 'c', 'metric', n => check("argv=['x']\nmetric={after='" + word(n) + "',at_most=1}")],
  ['message bytes', 1024, 'm', 'text', n => head + "[[steps]]\nid='m'\nkind='message'\nto='person'\ntext='" + word(n) + "'\nnext='m'"],
  ['note bytes', 1024, 't', 'next', n => take + "next={to='t',note='" + word(n) + "'}"],
];

it.each(limits)('accepts %s up to and including %i, then names the offending field', (_, limit, at, key, make) => {
  for (const n of [limit - 1, limit]) expect(read(make(n)).ok, String(n)).toBe(true);
  expect(read(make(limit + 1))).toEqual({ ok: false, error: { code: 'invalid', at, key } });
});

it('treats a step pointing to itself as a loop with its own limit', () => {
  const r = read(head + "[[steps]]\nid='m'\nkind='message'\nto='person'\ntext='ok'\nnext={to='m',max=2}");
  expect(r).toMatchObject({ ok: true, flow: { steps: [{ id: 'm', next: { to: 0, max: 2 } }] } });
});
