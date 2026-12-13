import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { boardEditError } from './boardEdit';
import { BOARD_FULL_KEYS, boardFullKey } from './refusal';

// ADR-0177 (c): `board.full` names the limit it hit; the window says that limit and what makes room.
describe('board.full says which limit was hit', () => {
  it('picks the sentence of the limit, and the general one for an older sender or an unknown limit', () => {
    expect(boardFullKey({ limit: 'shared_active' })).toBe('board-task-board-full-shared-active');
    expect(boardFullKey({ limit: 'store_bytes', count: '1', max: '2' })).toBe('board-task-board-full-store-bytes');
    expect(boardFullKey({ project_id: 'p' })).toBe('board-task-board-full');
    expect(boardFullKey(undefined)).toBe('board-task-board-full');
    expect(boardFullKey({ limit: 'from_the_future' })).toBe('board-task-board-full');
    expect(boardFullKey({ limit: 'constructor' })).toBe('board-task-board-full');
    expect(boardEditError({ code: 'board.full', params: { limit: 'legacy_join' } })).toBe('board-task-board-full-legacy-join');
    expect(boardEditError({ code: 'board.full' })).toBe('board-task-board-full');
  });
  it('every sentence exists in both languages', () => {
    for (const lang of ['en', 'tr']) {
      const ids = new Set([...readFileSync(`../../locales/${lang}/web.ftl`, 'utf8').matchAll(/^([a-z0-9-]+) =/gm)].map((m) => m[1]));
      for (const k of BOARD_FULL_KEYS) expect(ids.has(k), `${lang} ${k}`).toBe(true);
    }
  });
});
