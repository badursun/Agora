import { FluentResource } from '@fluent/bundle';
import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { runtimeLocale } from '../localeBuild';

it.each(['en', 'tr'])('preserves every parsed %s message in the production bundle', (lang) => {
  const source = readFileSync(new URL(`../../../locales/${lang}/web.ftl`, import.meta.url), 'utf8');
  const built = runtimeLocale(source);
  expect(built.length).toBeLessThan(source.length);
  expect(new FluentResource(built).body).toEqual(new FluentResource(source).body);
});

it('keeps the locale header and literal hashes in multiline messages', () => {
  expect(runtimeLocale('# header\r\n## note\r\nid = #value\r\n    #more')).toBe('# header\r\n\r\nid = #value\r\n    #more');
});
