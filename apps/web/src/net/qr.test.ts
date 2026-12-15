import { describe, expect, it } from 'vitest';
import { qrModules, qrPath } from './qr';

const hash = (m: boolean[][]) => { let h = 0; for (const c of m.map((r) => r.map((b) => (b ? '1' : '0')).join('')).join('')) h = (h * 31 + c.charCodeAt(0)) >>> 0; return h; };

// ADR-0067 Amendment A, A5.4: the window's own QR encoder. The goldens below were decoded back to their text by an independent decoder
// (jsQR, outside the repo) for every length from 1 to 134 bytes when the encoder was written; these tests keep that matrix from changing.
describe('qrModules', () => {
  it('makes a version 1 code (21 modules) for a short address and version 2 (25) for a longer one', () => {
    expect(qrModules('https://a.ts.net')).toHaveLength(21);
    expect(qrModules('http://192.168.1.5:7443')).toHaveLength(25);
  });
  it('keeps the matrix it was verified with', () => {
    expect(hash(qrModules('https://a.ts.net')!)).toBe(2803923310);
    expect(hash(qrModules('http://192.168.1.5:7443')!)).toBe(3005014902);
  });
  it('draws the three finder patterns, the timing lines and the always-dark module', () => {
    const m = qrModules('https://a.ts.net')!;
    for (const [x, y] of [[0, 0], [14, 0], [0, 14]] as const) {
      expect(m[y]![x]).toBe(true);
      expect(m[y + 1]![x + 1]).toBe(false);
      expect(m[y + 3]![x + 3]).toBe(true);
    }
    expect(m[6]!.slice(8, 13)).toEqual([true, false, true, false, true]);
    expect(m[13]![8]).toBe(true);
  });
  it('holds 134 bytes at most, and says nothing for more', () => {
    expect(qrModules('a'.repeat(134))).toHaveLength(41);
    expect(qrModules('a'.repeat(135))).toBeUndefined();
  });
  it('is the same every time', () => {
    expect(qrModules('https://a.ts.net')).toEqual(qrModules('https://a.ts.net'));
  });
});

describe('qrPath', () => {
  it('adds a four-module quiet zone and draws only dark runs', () => {
    const p = qrPath('https://a.ts.net')!;
    expect(p.size).toBe(29);
    expect(p.d.startsWith('M4 4h7v1h-7z')).toBe(true);
    expect(qrPath('a'.repeat(135))).toBeUndefined();
  });
});
