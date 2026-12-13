// ADR-0164 (threat model, "Cross-device clipboard"): a plugin is given no clipboard capability. What a plugin may ask for is the closed
// list in `capabilities.ts`; a name outside it is refused at install and answered "unknown capability" by the frame's bridge. This test
// keeps the clipboard out of that list, so adding one is a decision a review sees and not a side effect.
import { describe, expect, it } from 'vitest';
import { CAPABILITIES, isCapability } from './capabilities';

describe('plugin capabilities and the private clipboard', () => {
  it('names nothing that reads, writes or lists the clipboard', () => {
    expect(CAPABILITIES.filter((c) => /clip|paste|copy|shelf/i.test(c))).toEqual([]);
  });

  it('refuses a clipboard name as a capability', () => {
    for (const name of ['clipboard', 'clipboard.read', 'clipboard.write', 'clipboard.take', 'paste', 'copy']) {
      expect(isCapability(name), name).toBe(false);
    }
  });
});
