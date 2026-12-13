// @vitest-environment jsdom
// Evidence audit M1.5, web round 2 (2026-12-13): a flow's words (a check's command, its folder, a message, an edge's note) come from a
// TOML the owner opens, pastes or imports, and the window shows them as the sentence the owner then signs. `agora_core::flow::parse` and
// the window's `readFlow` refuse NUL and (for a Take's label) control characters, but accept format characters (Cf: U+202E, U+2066, U+200B),
// so a check's command could read as one thing and run as another. docs/ux/review.md: hidden and direction-changing characters are drawn as
// escapes wherever a person decides on text.
import { act } from 'react';
import { createRoot } from 'react-dom/client';
import { describe, expect, it } from 'vitest';
import { FlowSteps } from './FlowSteps';
import { readFlow } from './flowRead';
import { LEAD_DEV_REVIEW_TOML } from './flowTemplate';

const HIDDEN = /[‪-‮⁦-⁩​-‏⁠﻿]/;

describe('a flow with hidden characters in its words', () => {
  const toml = LEAD_DEV_REVIEW_TOML
    .replace('argv = ["cargo", "test"]', 'argv = ["cargo", "te\\u202Est", "\\u2066--release"]\ndir = "sub\\u200Bdir"')
    .replace('A task passed its review.', 'A task passed\\u202E its review.');
  const bytes = new TextEncoder().encode(toml);

  it('is read as a flow (the reader refuses only NUL and Take labels\' control characters)', () => {
    const r = readFlow(bytes);
    expect(r.ok).toBe(true);
  });

  it('is drawn without a hidden or direction-changing character in the steps', () => {
    const r = readFlow(bytes);
    if (!r.ok) throw new Error('not read');
    const host = document.createElement('div');
    act(() => createRoot(host).render(<FlowSteps flow={r.flow} bindings={[]} />));
    expect(host.textContent ?? '').toContain('cargo');
    expect(host.textContent ?? '').not.toMatch(HIDDEN);
    expect(host.textContent ?? '').toContain('\\u{202e}');
  });
});
