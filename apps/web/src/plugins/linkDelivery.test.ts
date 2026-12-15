import { afterEach, describe, expect, it, vi } from 'vitest';
import { createLinkDelivery, linkFrameStopped, stopFrameLinks } from './linkDelivery';
import { readManifest } from './package';
import { baseManifest, ENTRY } from './testPackage';

function packageWithLinks() {
  const parsed = readManifest(baseManifest({ 'panel.js': ENTRY }, {
    capabilities: ['links.handle'],
    links: [{ id: 'ticket', panel: 'main', label: 'Ticket', pattern: 'AB-[0-9]' }],
  }));
  if (!parsed.ok) throw new Error(parsed.detail);
  return { manifest: parsed.manifest, files: new Map() };
}

describe('terminal link delivery', () => {
  afterEach(() => vi.useRealTimers());

  it('only delivers the latest click to the booted frame for the declared pane and package', () => {
    vi.useFakeTimers();
    const links = createLinkDelivery();
    const plugin = packageWithLinks();
    const target = { plugin, pane: 'p2', panel: 'main' };
    const decoy = vi.fn();
    const deliver = vi.fn();
    links.connect({ ...target, pane: 'p3' }, decoy);
    links.offer(target, { pattern_id: 'ticket', text: 'AB-1' });
    links.offer(target, { pattern_id: 'ticket', text: 'AB-2' });
    links.connect({ ...target, plugin: packageWithLinks() }, decoy);
    expect(decoy).not.toHaveBeenCalled();
    const off = links.connect(target, deliver);
    expect(deliver.mock.calls).toEqual([[{ pattern_id: 'ticket', text: 'AB-2' }]]);
    off();
    links.connect(target, deliver);
    expect(deliver).toHaveBeenCalledTimes(1);
  });

  it('expires a click after five seconds and ignores undeclared patterns and non-ASCII text', () => {
    vi.useFakeTimers();
    const links = createLinkDelivery();
    const target = { plugin: packageWithLinks(), pane: 'p2', panel: 'main' };
    const deliver = vi.fn();
    links.offer(target, { pattern_id: 'ticket', text: 'AB-1' });
    vi.advanceTimersByTime(5_000);
    links.connect(target, deliver);
    links.offer(target, { pattern_id: 'other', text: 'AB-1' });
    links.offer(target, { pattern_id: 'ticket', text: 'AB-\u200b1' });
    expect(deliver).not.toHaveBeenCalled();
  });

  it('keeps link handling stopped until the stopped frames have been restarted or closed', () => {
    const plugin = packageWithLinks();
    const closeOne = stopFrameLinks(plugin, 'p1');
    const closeTwo = stopFrameLinks(plugin, 'p2');
    expect(linkFrameStopped(plugin)).toBe(true);
    closeOne();
    expect(linkFrameStopped(plugin)).toBe(true);
    closeTwo();
    expect(linkFrameStopped(plugin)).toBe(false);
  });
});
