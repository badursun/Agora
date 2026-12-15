// ADR-0067 Amendment A, A5.4: a QR code of an address, drawn by the window itself (no dependency). Byte mode, error correction L,
// versions 1 to 6 (up to 134 bytes): an address is shorter. Returns the dark modules as rows, or undefined when the text is too long.
const EC: readonly (readonly [number, number])[] = [[7, 1], [10, 1], [15, 1], [20, 1], [26, 1], [18, 2]]; // [EC words per block, blocks]
const ALIGN = [0, 0, 18, 22, 26, 30, 34];

const EXP = new Uint8Array(512);
const LOG = new Uint8Array(256);
for (let i = 0, x = 1; i < 255; i++) { EXP[i] = EXP[i + 255] = x; LOG[x] = i; x = (x << 1) ^ (x & 128 ? 0x11d : 0); }
const mul = (a: number, b: number) => (a && b ? EXP[LOG[a]! + LOG[b]!]! : 0);

function remainder(data: number[], degree: number): number[] {
  let gen = [1];
  for (let i = 0; i < degree; i++) {
    const next = new Array<number>(gen.length + 1).fill(0);
    gen.forEach((c, j) => { next[j] = next[j]! ^ mul(c, EXP[i]!); next[j + 1] = next[j + 1]! ^ c; });
    gen = next;
  }
  // `gen` is lowest degree first here; the division wants the highest first without the leading 1.
  const g = gen.slice().reverse().slice(1);
  const rem = new Array<number>(degree).fill(0);
  for (const d of data) {
    const f = d ^ rem.shift()!;
    rem.push(0);
    g.forEach((c, i) => { rem[i] = rem[i]! ^ mul(c, f); });
  }
  return rem;
}

function codewords(text: Uint8Array, version: number): number[] | undefined {
  const raw = (16 * version + 128) * version + 64 - (version >= 2 ? 25 : 0);
  const total = Math.floor(raw / 8);
  const [ecLen, blocks] = EC[version - 1]!;
  const dataLen = total - ecLen * blocks;
  if (4 + 8 + text.length * 8 > dataLen * 8) return undefined;
  const bits: number[] = [];
  const put = (v: number, n: number) => { for (let i = n - 1; i >= 0; i--) bits.push((v >>> i) & 1); };
  put(4, 4); put(text.length, 8); text.forEach((b) => put(b, 8));
  put(0, Math.min(4, dataLen * 8 - bits.length));
  while (bits.length % 8) bits.push(0);
  const bytes: number[] = [];
  for (let i = 0; i < bits.length; i += 8) bytes.push(parseInt(bits.slice(i, i + 8).join(''), 2));
  for (let pad = 0xec; bytes.length < dataLen; pad ^= 0xec ^ 0x11) bytes.push(pad);
  const short = blocks - (dataLen % blocks), size = Math.floor(dataLen / blocks);
  const data: number[][] = [];
  const ecs: number[][] = [];
  for (let b = 0, at = 0; b < blocks; b++) {
    const part = bytes.slice(at, at += size + (b < short ? 0 : 1));
    data.push(part); ecs.push(remainder(part, ecLen));
  }
  const out: number[] = [];
  for (let i = 0; i <= size; i++) data.forEach((d) => { if (i < d.length) out.push(d[i]!); });
  for (let i = 0; i < ecLen; i++) ecs.forEach((e) => out.push(e[i]!));
  return out;
}

const MASKS: ((x: number, y: number) => boolean)[] = [
  (x, y) => (x + y) % 2 === 0, (_x, y) => y % 2 === 0, (x) => x % 3 === 0, (x, y) => (x + y) % 3 === 0,
  (x, y) => (Math.floor(x / 3) + Math.floor(y / 2)) % 2 === 0, (x, y) => ((x * y) % 2) + ((x * y) % 3) === 0,
  (x, y) => (((x * y) % 2) + ((x * y) % 3)) % 2 === 0, (x, y) => (((x + y) % 2) + ((x * y) % 3)) % 2 === 0,
];

function penalty(m: boolean[][]): number {
  const n = m.length;
  let p = 0, dark = 0;
  for (let t = 0; t < 2; t++) {
    const at = (i: number, j: number) => (t ? m[j]![i]! : m[i]![j]!);
    for (let i = 0; i < n; i++) {
      let run = 1;
      for (let j = 0; j < n; j++) {
        if (j > 0 && at(i, j) === at(i, j - 1)) { run++; if (run === 5) p += 3; else if (run > 5) p++; } else run = 1;
        if (j + 10 < n) {
          const s = Array.from({ length: 11 }, (_, k) => at(i, j + k));
          const a = [1, 0, 1, 1, 1, 0, 1, 0, 0, 0, 0], b = [0, 0, 0, 0, 1, 0, 1, 1, 1, 0, 1];
          if (s.every((v, k) => v === !!a[k]) || s.every((v, k) => v === !!b[k])) p += 40;
        }
      }
    }
  }
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
    if (m[y]![x]) dark++;
    if (x < n - 1 && y < n - 1 && m[y]![x] === m[y]![x + 1] && m[y]![x] === m[y + 1]![x] && m[y]![x] === m[y + 1]![x + 1]) p += 3;
  }
  return p + Math.floor(Math.abs(dark * 20 - n * n * 10) / (n * n)) * 10;
}

export function qrModules(text: string): boolean[][] | undefined {
  const bytes = new TextEncoder().encode(text);
  let version = 1, words: number[] | undefined;
  for (; version <= 6 && !(words = codewords(bytes, version)); version++);
  if (!words) return undefined;
  const n = 17 + 4 * version;
  const grid = Array.from({ length: n }, () => new Array<boolean>(n).fill(false));
  const fn = Array.from({ length: n }, () => new Array<boolean>(n).fill(false));
  const set = (x: number, y: number, v: boolean) => { if (x >= 0 && y >= 0 && x < n && y < n) { grid[y]![x] = v; fn[y]![x] = true; } };
  for (let i = 0; i < n; i++) { set(6, i, i % 2 === 0); set(i, 6, i % 2 === 0); }
  const finder = (cx: number, cy: number) => {
    for (let dy = -4; dy <= 4; dy++) for (let dx = -4; dx <= 4; dx++) {
      const d = Math.max(Math.abs(dx), Math.abs(dy));
      set(cx + dx, cy + dy, d !== 2 && d !== 4);
    }
  };
  finder(3, 3); finder(n - 4, 3); finder(3, n - 4);
  const a = ALIGN[version]!;
  if (a) for (let dy = -2; dy <= 2; dy++) for (let dx = -2; dx <= 2; dx++) set(a + dx, a + dy, Math.max(Math.abs(dx), Math.abs(dy)) !== 1);
  for (let i = 0; i < 9; i++) { fn[8]![i] = fn[i]![8] = true; }
  for (let i = 0; i < 8; i++) { fn[8]![n - 1 - i] = fn[n - 1 - i]![8] = true; }
  set(8, n - 8, true);
  // The data bits, in the zigzag of two-column strips from the right, skipping column 6.
  const bits = words.flatMap((w) => Array.from({ length: 8 }, (_, i) => ((w >>> (7 - i)) & 1) === 1));
  const slots: [number, number][] = [];
  for (let right = n - 1, up = true; right >= 1; right -= 2, up = !up) {
    if (right === 6) right = 5;
    for (let v = 0; v < n; v++) for (let j = 0; j < 2; j++) {
      const x = right - j, y = up ? n - 1 - v : v;
      if (!fn[y]![x]) slots.push([x, y]);
    }
  }
  let best: boolean[][] | undefined, bestScore = Infinity;
  for (let mask = 0; mask < 8; mask++) {
    const m = grid.map((r) => r.slice());
    slots.forEach(([x, y], i) => { m[y]![x] = (bits[i] ?? false) !== MASKS[mask]!(x, y); });
    // Format bits: error correction L (01), the mask, BCH(15,5), xor 0x5412.
    let f = (1 << 3 | mask) << 10, r = f;
    for (let i = 0; i < 5; i++) if ((r >>> (14 - i)) & 1) r ^= 0x537 << (4 - i);
    f = ((1 << 3 | mask) << 10 | r) ^ 0x5412;
    const bit = (i: number) => ((f >>> i) & 1) === 1;
    for (let i = 0; i <= 5; i++) m[i]![8] = bit(i);
    m[7]![8] = bit(6); m[8]![8] = bit(7); m[8]![7] = bit(8);
    for (let i = 9; i < 15; i++) m[8]![14 - i] = bit(i);
    for (let i = 0; i < 8; i++) m[8]![n - 1 - i] = bit(i);
    for (let i = 8; i < 15; i++) m[n - 15 + i]![8] = bit(i);
    m[n - 8]![8] = true;
    const s = penalty(m);
    if (s < bestScore) { bestScore = s; best = m; }
  }
  return best;
}

/** The SVG path of the dark modules (one run per row), with a four-module quiet zone around: `size` is the viewBox's side. */
export function qrPath(text: string): { d: string; size: number } | undefined {
  const m = qrModules(text);
  if (!m) return undefined;
  let d = '';
  m.forEach((row, y) => {
    for (let x = 0; x < row.length; x++) {
      if (!row[x]) continue;
      let end = x;
      while (end + 1 < row.length && row[end + 1]) end++;
      d += `M${x + 4} ${y + 4}h${end - x + 1}v1h-${end - x + 1}z`;
      x = end;
    }
  });
  return { d, size: m.length + 8 };
}
