// ADR-0114 D2. Validate the grammar without compiling a plugin's string as a JavaScript regular expression.
const ESCAPABLE = '\\.[]{}?#$^*+()|';
const RESERVED = '\\.[]{}?$^*+()|';
const REPEAT = /^\{([0-9]+)(?:,([0-9]+))?\}/;

function classEnd(pattern: string, start: number): number | undefined {
  const members: string[] = [];
  let i = start + 1;
  if (pattern[i] === '^') return undefined;
  while (i < pattern.length && pattern[i] !== ']') {
    const ch = pattern.charAt(i++);
    if (ch === '[') return undefined;
    if (ch === '\\') {
      const escaped = pattern[i++];
      if (!escaped || !ESCAPABLE.includes(escaped)) return undefined;
      members.push(escaped);
    } else {
      members.push(ch);
    }
  }
  if (pattern[i] !== ']' || members.length === 0) return undefined;
  for (let member = 0; member + 2 < members.length; member++) {
    if (members[member + 1] !== '-') continue;
    if ((members[member] ?? "") > (members[member + 2] ?? "")) return undefined;
    member += 2;
  }
  return i + 1;
}

export function validLinkPattern(pattern: string): boolean {
  if (!pattern || pattern.length > 200 || /[^!-~]/.test(pattern)) return false;
  let prefix = 0;
  let inPrefix = true;
  let i = 0;
  while (i < pattern.length) {
    const ch = pattern.charAt(i);
    const literal = ch !== '[';
    if (ch === '[') {
      const end = classEnd(pattern, i);
      if (end === undefined) return false;
      i = end;
    } else if (ch === '\\') {
      const escaped = pattern[i + 1];
      if (!escaped || !ESCAPABLE.includes(escaped)) return false;
      i += 2;
    } else {
      if (RESERVED.includes(ch)) return false;
      i++;
    }

    let min = 1;
    let max = 1;
    if (pattern[i] === '?') {
      min = 0;
      i++;
    } else if (pattern[i] === '{') {
      const repeat = REPEAT.exec(pattern.slice(i));
      if (!repeat) return false;
      min = Number(repeat[1]);
      max = Number(repeat[2] ?? repeat[1]);
      if (min > max || max > 128) return false;
      i += repeat[0].length;
    }
    if (inPrefix && literal) prefix += min;
    inPrefix &&= literal && min === max;
  }
  return prefix >= 2;
}
