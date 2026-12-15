import { describe, expect, it } from 'vitest';
import { compileLinkPattern, matchLinkPatterns } from './linkPattern';

function read(...patterns: string[]) {
  return patterns.map((pattern) => {
    const compiled = compileLinkPattern(pattern);
    if (!compiled) throw new Error(`Invalid test pattern: ${pattern}`);
    return compiled;
  });
}

describe('terminal link patterns', () => {
  it('finds the longest match at each start, retaining its pattern and offsets', () => {
    expect(matchLinkPatterns('ID-1 ID-235!', read('ID-[0-9]{1,3}', 'ID-[0-9]'))).toEqual([
      { start: 0, end: 4, pattern: 0 },
      { start: 0, end: 4, pattern: 1 },
      { start: 5, end: 11, pattern: 0 },
      { start: 5, end: 9, pattern: 1 },
    ]);
  });

  it('keeps possible endpoints for bounded repeats before later atoms', () => {
    expect(matchLinkPatterns('ABaaa! AB!', read('ABa{0,3}a!'))).toEqual([
      { start: 0, end: 6, pattern: 0 },
    ]);
  });

  it('supports escaped literals, ASCII ranges and zero-length repeats', () => {
    expect(matchLinkPatterns('ab.+aF ab.+Z0', read('X{0}ab\\.\\+[a-f][A-F]'))).toEqual([
      { start: 0, end: 6, pattern: 0 },
    ]);
  });

  it('cannot cross spaces, controls or multibyte characters', () => {
    expect(matchLinkPatterns('ID-1 2 ID-٣ ID-\u200b1 ID-\n2 ID-12', read('ID-[0-9]{2}'))).toEqual([
      { start: 24, end: 29, pattern: 0 },
    ]);
  });

  it('caps the line and match lengths', () => {
    expect(matchLinkPatterns('AB' + 'x'.repeat(1_999), read('AB'))).toEqual([]);
    expect(matchLinkPatterns('AB' + 'x'.repeat(256), read('ABx{0,128}x{0,128}'))).toEqual([
      { start: 0, end: 200, pattern: 0 },
    ]);
  });

  it('drops all matches when the line exhausts its shared step budget', () => {
    expect(matchLinkPatterns('ID-1 ' + 'aa'.repeat(995), read('ID-1', 'aaa{1,128}a{1,128}a{1,128}Z'))).toEqual([]);
  });
});
