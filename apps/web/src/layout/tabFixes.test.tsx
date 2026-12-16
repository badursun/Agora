// @vitest-environment jsdom
// t-1797364488373052 (fork, 2026-12-16): the tab bugs the owner met. The tab in front is brought into view by scrolling the strip alone
// (scrollIntoView also slid the panes' own boxes, and the tab area stayed shifted); an agent's tab is one mark (its state ring with the
// number on its corner) and "Project - Agent", nothing else beside Close.
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { setLanguage } from '../i18n';
import type { AgentTileModel } from '../model';
import { AgentGlyph, shortNumber } from '../components/AgentGlyph';
import { reveal, settleStep } from './TabStrip';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLElement;
let root: Root;
beforeEach(() => { setLanguage('en'); host = document.createElement('div'); document.body.append(host); root = createRoot(host); });
afterEach(() => { act(() => root.unmount()); host.remove(); });

const rect = (left: number, right: number) => ({ left, right, top: 0, bottom: 30, width: right - left, height: 30, x: left, y: 0, toJSON: () => ({}) }) as DOMRect;

describe('the tab fixes', () => {
  // The owner's report (2026-12-16): a strip scrolled by hand stopped with its first tab cut, which is not drawn: a gap. Once the scroll
  // stops it moves to a whole tab's start, back or on as the person scrolled, and back near the row's end.
  it('settles a hand scroll at a whole tab, in the direction it went', () => {
    const strip = document.createElement('div');
    const tabs = [0, 1, 2, 3].map(() => document.createElement('div'));
    strip.append(...tabs);
    host.append(strip);
    // Tabs 200 px wide; the strip shows 300 px from x = 100 and is scrolled 250 px: tab 1 is cut (from x = 50 to 250).
    tabs.forEach((t, i) => { t.getBoundingClientRect = () => rect(100 - 250 + i * 200, 100 - 250 + (i + 1) * 200); });
    strip.getBoundingClientRect = () => rect(100, 400);
    Object.defineProperty(strip, 'scrollWidth', { value: 800 });
    Object.defineProperty(strip, 'clientWidth', { value: 300 });
    strip.scrollLeft = 250;
    expect(settleStep(strip, true)).toBe(-50);
    expect(settleStep(strip, false)).toBe(150);
    // Near the end there is no room for a whole step on (250 + 150 > 500): back to the cut tab's start.
    strip.scrollLeft = 450;
    tabs.forEach((t, i) => { t.getBoundingClientRect = () => rect(100 - 450 + i * 200, 100 - 450 + (i + 1) * 200); });
    expect(settleStep(strip, false)).toBe(-50);
    // A row that starts at a whole tab stays.
    tabs.forEach((t, i) => { t.getBoundingClientRect = () => rect(100 + i * 200, 100 + (i + 1) * 200); });
    expect(settleStep(strip, false)).toBe(0);
  });

  it('scrolls only the strip to show the tab in front, never what holds it', () => {
    const outer = document.createElement('div');
    const strip = document.createElement('div');
    const tab = document.createElement('div');
    tab.id = 'tab-p7';
    strip.append(tab);
    outer.append(strip);
    host.append(outer);
    let outerMoved = false;
    tab.scrollIntoView = () => { outerMoved = true; };
    strip.getBoundingClientRect = () => rect(100, 300);
    tab.getBoundingClientRect = () => rect(320, 420);
    reveal(strip, 'p7');
    expect(strip.scrollLeft).toBe(120);
    tab.getBoundingClientRect = () => rect(40, 140);
    strip.scrollLeft = 200;
    reveal(strip, 'p7');
    expect(strip.scrollLeft).toBe(140);
    expect(outerMoved).toBe(false);
    expect(outer.scrollLeft).toBe(0);
  });

  it('draws an agent as one mark: its state ring, its number on the corner, the state in words', () => {
    const agent = { id: 'mini/agent-40', name: 'claude · mint', accent: 'var(--agent-mint)', state: 'working', provider: 'anthropic' } as AgentTileModel;
    act(() => root.render(<AgentGlyph agent={agent} number={{ text: 'mac #40', full: 'mini/agent-40' }} />));
    expect(host.querySelector('[data-agent-glyph]')?.getAttribute('data-agent-glyph')).toBe('working');
    expect(host.querySelector('.state-ring')?.getAttribute('data-ring')).toBe('working');
    expect(host.querySelector('.agent-glyph__no')?.textContent).toBe('40');
    expect(host.querySelector('.sr-only')?.textContent).toContain('mini/agent-40');
    expect(shortNumber({ text: '#7', full: 'x/agent-7' })).toBe('7');
  });
});
