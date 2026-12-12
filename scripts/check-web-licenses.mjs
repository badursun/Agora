#!/usr/bin/env node
// ADR-0036: every package the web window's build can include (the lock file's entries that are not dev-only) is under a licence this
// project allows, so THIRD_PARTY.md's table stays true. Exits 1 and names each package whose licence is not in the list.
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const ALLOWED = new Set(['MIT', 'ISC', 'BSD-2-Clause', 'BSD-3-Clause', 'Apache-2.0', '0BSD']);
const root = join(dirname(fileURLToPath(import.meta.url)), '..', 'apps', 'web');
const lock = JSON.parse(readFileSync(join(root, 'package-lock.json'), 'utf8'));
const bad = [];
let seen = 0;
for (const [path, pkg] of Object.entries(lock.packages ?? {})) {
  if (path === '' || pkg.dev) continue;
  seen += 1;
  if (!ALLOWED.has(pkg.license)) bad.push(`${path}: ${pkg.license ?? 'no license field'}`);
}
if (bad.length > 0) {
  console.error(`check-web-licenses: ${bad.length} runtime package(s) with a licence outside the allow list:\n  ${bad.join('\n  ')}`);
  process.exit(1);
}
console.log(`check-web-licenses: ${seen} runtime packages, all under ${[...ALLOWED].join(', ')}`);
