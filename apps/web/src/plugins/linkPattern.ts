// ADR-0114 D2. The package check and terminal provider use the same grammar.
const ESCAPABLE = '\\.[]{}?#$^*+()|';
const RESERVED = '\\.[]{}?$^*+()|';
const REPEAT = /^\{([0-9]+)(?:,([0-9]+))?\}/;
const MAX_MATCH = 200;
export const MAX_LINK_LINE = 2_000;
export const MAX_LINK_PATTERNS = 32;
const MAX_LINE_STEPS = 20_000;

interface Atom {
  readonly characters: number | Uint8Array;
  readonly min: number;
  readonly max: number;
}

export interface CompiledLinkPattern {
  readonly atoms: readonly Atom[];
  readonly prefix: string;
}

export interface LinkMatch {
  readonly start: number;
  readonly end: number;
  readonly pattern: number;
}

function readClass(pattern: string, start: number): { end: number; characters: Uint8Array } | undefined {
  const members: number[] = [];
  let i = start + 1;
  if (pattern[i] === '^') return undefined;
  while (i < pattern.length && pattern[i] !== ']') {
    const ch = pattern.charAt(i++);
    if (ch === '[') return undefined;
    if (ch === '\\') {
      const escaped = pattern.charAt(i++);
      if (!escaped || !ESCAPABLE.includes(escaped)) return undefined;
      members.push(escaped.charCodeAt(0));
    } else {
      members.push(ch.charCodeAt(0));
    }
  }
  if (pattern[i] !== ']' || members.length === 0) return undefined;
  const characters = new Uint8Array(128);
  for (let member = 0; member < members.length; member++) {
    const from = members[member]!;
    if (member + 2 < members.length && members[member + 1] === 45) {
      const through = members[member + 2]!;
      if (from > through) return undefined;
      characters.fill(1, from, through + 1);
      member += 2;
    } else {
      characters[from] = 1;
    }
  }
  return { end: i + 1, characters };
}

export function compileLinkPattern(pattern: string): CompiledLinkPattern | undefined {
  if (!pattern || pattern.length > MAX_MATCH || /[^!-~]/.test(pattern)) return undefined;
  const atoms: Atom[] = [];
  let prefix = '';
  let inPrefix = true;
  let i = 0;
  while (i < pattern.length) {
    const ch = pattern.charAt(i);
    let characters: Atom['characters'];
    if (ch === '[') {
      const cls = readClass(pattern, i);
      if (!cls) return undefined;
      characters = cls.characters;
      i = cls.end;
    } else if (ch === '\\') {
      const escaped = pattern.charAt(i + 1);
      if (!escaped || !ESCAPABLE.includes(escaped)) return undefined;
      characters = escaped.charCodeAt(0);
      i += 2;
    } else {
      if (RESERVED.includes(ch)) return undefined;
      characters = ch.charCodeAt(0);
      i++;
    }

    let min = 1;
    let max = 1;
    if (pattern[i] === '?') {
      min = 0;
      i++;
    } else if (pattern[i] === '{') {
      const repeat = REPEAT.exec(pattern.slice(i));
      if (!repeat) return undefined;
      min = Number(repeat[1]);
      max = Number(repeat[2] ?? repeat[1]);
      if (min > max || max > 128) return undefined;
      i += repeat[0].length;
    }
    const literal = typeof characters === 'number';
    if (inPrefix && typeof characters === 'number' && prefix.length < 2) {
      prefix += String.fromCharCode(characters).repeat(Math.min(2 - prefix.length, min));
    }
    inPrefix &&= literal && min === max;
    atoms.push({ characters, min, max });
  }
  return prefix.length === 2 ? { atoms, prefix } : undefined;
}

export function validLinkPattern(pattern: string): boolean {
  return compileLinkPattern(pattern) !== undefined;
}

interface MatchWork {
  remaining: number;
  front: Uint8Array;
  next: Uint8Array;
}

// Advance each atom over its reachable offsets in one forward scan. The latest reachable start in the atom's repetition window
// is enough to decide whether an end offset is reachable. Keep every reachable end for the following atom, without backtracking.
function longestEnd(line: string, start: number, pattern: CompiledLinkPattern, work: MatchWork): number {
  const limit = Math.min(MAX_MATCH, line.length - start);
  let { front, next } = work;
  front[0] = 1;
  let first = 0;
  let last = 0;
  for (const { characters, min, max } of pattern.atoms) {
    const lower = first + min;
    const upper = Math.min(limit, last + max);
    if (lower > upper) return 0;
    work.remaining -= (upper - first) + (upper - lower + 1);
    if (work.remaining < 0) return 0;
    let firstNext = -1;
    let lastNext = -1;
    let afterMismatch = first;
    let latestStart = -1;
    let read = first;
    for (let end = lower; end <= upper; end++) {
      while (read < end) {
        const c = line.charCodeAt(start + read);
        read++;
        if (typeof characters === 'number' ? c !== characters : characters[c] !== 1) afterMismatch = read;
      }
      const possibleStart = end - min;
      if (possibleStart <= last && front[possibleStart]) latestStart = possibleStart;
      const reachable = latestStart >= Math.max(afterMismatch, end - max);
      next[end] = reachable ? 1 : 0;
      if (reachable) {
        if (firstNext < 0) firstNext = end;
        lastNext = end;
      }
    }
    if (firstNext < 0) return 0;
    first = firstNext;
    last = lastNext;
    const used = front;
    front = next;
    next = used;
  }
  return last;
}

/** One physical terminal line. Offsets are half-open, and results sort by leftmost then longest for the provider's overlap checks. */
export function matchLinkPatterns(line: string, patterns: readonly CompiledLinkPattern[]): LinkMatch[] {
  if (line.length < 2 || line.length > MAX_LINK_LINE || patterns.length === 0) return [];
  let work: MatchWork | undefined;
  const matches: LinkMatch[] = [];
  for (let i = 0; i < Math.min(patterns.length, MAX_LINK_PATTERNS); i++) {
    const pattern = patterns[i]!;
    for (let start = line.indexOf(pattern.prefix); start >= 0; start = line.indexOf(pattern.prefix, start + 1)) {
      work ??= {
        remaining: MAX_LINE_STEPS, front: new Uint8Array(MAX_MATCH + 1), next: new Uint8Array(MAX_MATCH + 1),
      };
      const length = longestEnd(line, start, pattern, work);
      if (work.remaining < 0) return [];
      if (length > 0) matches.push({ start, end: start + length, pattern: i });
    }
  }
  return matches.sort((a, b) => a.start - b.start || b.end - a.end || a.pattern - b.pattern);
}
