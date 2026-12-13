import { describe, expect, it } from 'vitest';
import { certEnded, certEnding, ENDING_FRESH_MS, ENDING_WITHIN_MS, lapseDue, lapseKey } from './certLapse';
import { emptyView, machines, type NodeV, type View } from './view';

const DAY = 86_400_000;
const END = 100 * DAY;
const node = (over: Partial<NodeV> = {}): NodeV => ({ hostname: 'm', os: 'linux', online: false, lastEventMs: END - 5 * DAY, agentsRunning: 0, certEndsMs: END, ...over });
const viewOf = (n: NodeV, snapshotAtMs?: number): View => {
  const v = emptyView();
  v.nodes.set('m', n);
  if (snapshotAtMs !== undefined) v.snapshotAtMs = snapshotAtMs;
  return v;
};

describe('a machine whose certificate ended (t-6183)', () => {
  it('needs to join again only offline, last heard from before its end, and with that end the hub said after it', () => {
    expect(certEnded(node(), END + 1)).toBe(END);
    expect(certEnded(node(), END)).toBe(END);
    expect(certEnded(node(), END - 1), 'the end came after the snapshot: it may have renewed since').toBeUndefined();
    expect(certEnded(node({ online: true }), END + 1)).toBeUndefined();
    expect(certEnded(node({ certEndsMs: undefined }), END + 1), 'not known').toBeUndefined();
    expect(certEnded(node({ lastEventMs: END + 1 }), END + 2), 'heard from after it: it renewed').toBeUndefined();
    expect(certEnded(node({ forgotten: true }), END + 1)).toBeUndefined();
    expect(certEnded(node(), undefined), 'no snapshot yet').toBeUndefined();
  });

  it('the machine list says it with the end', () => {
    expect(machines(viewOf(node(), END + 1))[0]?.certEndedMs).toBe(END);
    expect(machines(viewOf(node(), END - 1))[0]?.certEndedMs).toBeUndefined();
  });

  it('a fresh snapshot is due once an end held from an older snapshot has passed, and not again for that end', () => {
    const v = viewOf(node(), END - DAY);
    expect(lapseDue(v, END - 1, new Set())).toEqual({ due: [], nextAt: END });
    expect(lapseDue(v, END, new Set())).toEqual({ due: [lapseKey('m', END)] });
    expect(lapseDue(v, END + 1, new Set([lapseKey('m', END)]))).toEqual({ due: [] });
    // Its end is already the hub's word after it, an online machine, and one heard from since: nothing to ask.
    expect(lapseDue(viewOf(node(), END + 1), END + 2, new Set())).toEqual({ due: [] });
    expect(lapseDue(viewOf(node({ online: true }), END - DAY), END + 1, new Set())).toEqual({ due: [] });
    expect(lapseDue(viewOf(node({ lastEventMs: END + 1 }), END - DAY), END + 2, new Set())).toEqual({ due: [] });
  });
});

describe('a machine whose certificate is about to end and has not renewed (t-6766)', () => {
  const at = END - 10 * DAY;
  it('is shown only when the hub\'s snapshot has the end still to come and within 28 days', () => {
    expect(certEnding(node({ online: true }), at)).toBe(END);
    expect(certEnding(node({ online: false }), at), 'offline cannot renew either').toBe(END);
    expect(certEnding(node({ online: true }), END - ENDING_WITHIN_MS), 'exactly 28 days').toBe(END);
    expect(certEnding(node({ online: true }), END - ENDING_WITHIN_MS - 1), '29 days: it has had under two days to renew').toBeUndefined();
    expect(certEnding(node({ online: true }), END), 'at the end: that is the ended card').toBeUndefined();
    expect(certEnding(node({ online: true }), END + 1)).toBeUndefined();
    expect(certEnding(node({ online: true }), undefined), 'no snapshot yet').toBeUndefined();
    expect(certEnding(node({ online: true, certEndsMs: undefined }), at), 'not known').toBeUndefined();
    expect(certEnding(node({ online: true, forgotten: true }), at)).toBeUndefined();
  });

  it('the machine list says it with the end, and not for an ended one', () => {
    expect(machines(viewOf(node({ online: true }), at))[0]?.certEndingMs).toBe(END);
    expect(machines(viewOf(node({ online: true, certEndsMs: END + 80 * DAY }), at))[0]?.certEndingMs, 'renewed: far off').toBeUndefined();
    expect(machines(viewOf(node(), END + 1))[0]?.certEndingMs).toBeUndefined();
  });

  it('a snapshot older than a day is asked again, once a day for that end, and a fresh one only waits', () => {
    const v = viewOf(node({ online: true }), at);
    const key = (day: number) => `${lapseKey('m', END)}@${day}`;
    expect(lapseDue(v, at + ENDING_FRESH_MS - 1, new Set())).toEqual({ due: [], nextAt: at + ENDING_FRESH_MS });
    const due = at + ENDING_FRESH_MS;
    expect(lapseDue(v, due, new Set())).toEqual({ due: [key(Math.floor(due / DAY))] });
    // Asked for today and the snapshot still old (the connection did not come): the next day's key is the next time.
    expect(lapseDue(v, due, new Set([key(Math.floor(due / DAY))]))).toEqual({ due: [], nextAt: (Math.floor(due / DAY) + 1) * DAY });
    // After its end the ended card and the other check take over.
    expect(lapseDue(v, END + 1, new Set())).toEqual({ due: [] });
  });
});
