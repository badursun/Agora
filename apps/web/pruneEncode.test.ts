import { describe, expect, it } from 'vitest';
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pruneEncode } from './pruneEncode';

const cls = (name: string, calls: string[] = []) => `            ${name}.encode = function (message, writer, _depth) {\n` +
  calls.map((c) => `                $root.agora.v1.${c}.encode(message.x, writer.uint32(10).fork()).ldelim();\n`).join('') +
  `                return writer;\n            };\n`;
// The function finder wants a real generated file's size: enough classes that a wrong pattern is noticed.
const filler = Array.from({ length: 120 }, (_, i) => cls(`Filler${i}`)).join('');
const app = (text: string) => {
  const dir = mkdtempSync(join(tmpdir(), 'prune-'));
  mkdirSync(join(dir, 'net'));
  writeFileSync(join(dir, 'net', 'live.ts'), text);
  return dir;
};

describe('pruneEncode', () => {
  const code = `A\n${cls('Sent', ['Inner'])}${cls('Inner')}${cls('Unsent')}${filler}Z\n`;
  it('keeps what the app encodes and what that carries, and drops the rest', () => {
    const out = pruneEncode(code, app('const p = agora.v1.Sent.encode({}).finish();'));
    expect(out).toContain('Sent.encode');
    expect(out).toContain('Inner.encode');
    expect(out).not.toContain('Unsent.encode');
    expect(out).not.toContain('Filler7.encode');
    expect(out.startsWith('A\n')).toBe(true);
    expect(out.trimEnd().endsWith('Z')).toBe(true);
  });
  it('is not fooled by TextEncoder calls', () => {
    const out = pruneEncode(code, app('const a = enc.encode("x"); const b = agora.v1.Sent.encode({}); new TextEncoder().encode("y");'));
    expect(out).not.toContain('Unsent.encode');
  });
  it('fails when the app calls encode on a class the code does not have', () => {
    expect(() => pruneEncode(code, app('agora.v1.Gone.encode({});'))).toThrow(/Gone/);
  });
  it('fails when the app calls no message encode (a pattern that stopped matching)', () => {
    expect(() => pruneEncode(code, app('const a = 1;'))).toThrow(/no message encode/);
  });
  it('fails when the generated code has no encode functions to read', () => {
    expect(() => pruneEncode('nothing here', app('agora.v1.Sent.encode({});'))).toThrow(/no encode functions/);
  });
});
