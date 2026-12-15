// The window sends few message types: `encode` of the generated protobuf code is kept only for those and what they carry; the
// other messages are only read (decode). Tree shaking cannot do it: each `encode` is assigned onto its class. A message sent
// by a new call in the app is found by the scan below (the build fails if a call names a class this pruned), so none is lost silently.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';

const DEF = /^([ ]*)(\$?[A-Za-z0-9_]+)\.encode = function \(message, writer, _depth\) \{\n/gm;

function sources(dir: string, out: string[] = []): string[] {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) { if (name !== 'gen') sources(path, out); continue; }
    if (/\.(ts|tsx)$/.test(name) && !/\.test\.(ts|tsx)$/.test(name) && !name.endsWith('.d.ts')) out.push(path);
  }
  return out;
}

/** `code` without the `encode` of every class the app's own code never calls and no kept `encode` calls; `appDir` is `src`. */
export function pruneEncode(code: string, appDir: string): string {
  const defs = new Map<string, [number, number]>();
  for (const m of code.matchAll(DEF)) {
    const name = m[2]!;
    const end = code.indexOf(`\n${m[1]}};\n`, m.index! + m[0].length) + `\n${m[1]}};\n`.length;
    if (defs.has(name)) throw new Error(`pruneEncode: two classes named ${name}`);
    defs.set(name, [m.index!, end]);
  }
  if (defs.size < 100) throw new Error('pruneEncode: the generated code has no encode functions to read; update the pattern');
  const wanted = new Set<string>();
  for (const file of sources(appDir)) {
    // `agora.v1.Name.encode(` (a bare `v1.Name.encode(` too). `enc.encode(` and `TextEncoder().encode(` name no class.
    for (const m of readFileSync(file, 'utf8').matchAll(/\bv1\.([A-Z][A-Za-z0-9_]*)\.encode\(/g)) wanted.add(m[1]!);
    for (const m of readFileSync(file, 'utf8').matchAll(/(?<![.\w])([A-Z][A-Za-z0-9_]*)\.encode\(/g)) if (defs.has(m[1]!)) wanted.add(m[1]!);
  }
  if (wanted.size === 0) throw new Error('pruneEncode: the app calls no message encode; update the scan');
  const keep = new Set<string>();
  const todo = [...wanted];
  while (todo.length) {
    const name = todo.pop()!;
    if (keep.has(name)) continue;
    const at = defs.get(name);
    if (!at) throw new Error(`pruneEncode: ${name}.encode is called but the generated code has no such class`);
    keep.add(name);
    for (const m of code.slice(at[0], at[1]).matchAll(/\$root\.[A-Za-z0-9_.]*?\.([A-Za-z0-9_]+)\.encode\(/g)) todo.push(m[1]!);
  }
  let out = '';
  let pos = 0;
  for (const [name, [start, end]] of [...defs].sort((a, b) => a[1][0] - b[1][0])) {
    if (keep.has(name)) continue;
    out += code.slice(pos, start);
    pos = end;
  }
  return out + code.slice(pos);
}
