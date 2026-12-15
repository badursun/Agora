// @vitest-environment jsdom
// @vitest-environment-options {"url": "https://agora.example.com/"}
// ADR-0067 Amendment A, A6: the new-machine steps never hand a way in's name to a joining machine.
import { renderToStaticMarkup } from 'react-dom/server';
import { beforeEach, describe, expect, it } from 'vitest';
import { setLanguage, t } from '../i18n';
import { PublicNames } from '../net/wayIn';
import { JoinSteps } from './FleetConsole';

beforeEach(() => setLanguage('en'));
const steps = (names: readonly string[]) => renderToStaticMarkup(<PublicNames.Provider value={names}><JoinSteps /></PublicNames.Provider>);

describe('the new-machine steps', () => {
  it('show the page\'s own address when it is the hub\'s', () => {
    const html = steps([]);
    expect(html).toContain('wss://agora.example.com');
    expect(html).not.toContain('data-way-in');
  });
  it('show the hub\'s address to fill in, and say why, when the window is open at a way in', () => {
    const html = steps(['agora.example.com']);
    expect(html).toContain('wss://HUB:7443');
    expect(html).not.toContain('wss://agora.example.com');
    expect(html).toContain('data-way-in');
    expect(html).toContain(t('fleet-empty-way-in', { name: 'agora.example.com' }).replace(/'/g, '&#x27;'));
  });
});
