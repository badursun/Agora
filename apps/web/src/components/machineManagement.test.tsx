import { renderToStaticMarkup } from 'react-dom/server';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { setLanguage } from '../i18n';
import { NODE_RESTART_CAPABILITY } from '../net/nodeRestart';
import { FLOW_CHECK_CAPABILITY } from '../net/flowEnable';
import type { MachineModel } from '../net/view';
import { NetworkView } from './NetworkView';

const now = 2 * 86_400_000;
const desk: MachineModel = { id: 'win/desk', name: 'Desk PC', os: 'windows', online: true, agentsRunning: 0, lastSeenMs: now,
  capabilities: [NODE_RESTART_CAPABILITY, FLOW_CHECK_CAPABILITY] };
const laptop: MachineModel = { id: 'laptop', name: 'Laptop', os: 'macos', online: false, agentsRunning: 0, lastSeenMs: 1 };

const draw = (focus?: string, owner = true) => renderToStaticMarkup(<NetworkView machines={[desk, laptop]} agents={[]} hubName="hub"
  now={now} focus={focus} owner={owner} restart={vi.fn()} rename={vi.fn()} onForget={vi.fn()} />);

describe('machine management', () => {
  beforeEach(() => setLanguage('en'));

  it('links each overview entry to its own page, including old machines', () => {
    const html = draw();
    expect(html).toContain('href="#/machines/win%2Fdesk"');
    expect(html).toContain('href="#/machines/laptop"');
    expect(html).not.toContain('aria-label="Flow permission"');
  });

  it('opens only the selected machine with its permissions and actions in view', () => {
    const html = draw(desk.id);
    expect(html).toContain('id="machine-win/desk"');
    expect(html).not.toContain('href="#/machines/laptop"');
    expect(html).not.toContain('aria-haspopup="menu"');
    expect(html).toContain('aria-label="Maintenance"');
    expect(html).toContain('Restart Agora on this machine');
    expect(html).toContain('aria-label="Machine settings"');
    expect(html).toContain('Rename…');
    expect(html).toContain('aria-label="Flow permission"');
    expect(html).toContain('Receive tasks and run checks');
    expect(html).toContain('agora node flow give_and_check');
    expect(html).toContain('%USERPROFILE%\\.agora\\data\\policy');
  });

  it('still opens an old offline machine and labels its flow status as unavailable', () => {
    const html = draw(laptop.id);
    expect(html).toContain('id="machine-laptop"');
    expect(html).toContain('Status unavailable');
    expect(html).toContain('~/.agora/data/policy');
    expect(html).toContain('Forget…');
    expect(html).not.toContain('Restart Agora on this machine');
  });

  it('hides the policy editing instructions and add control from non-owners', () => {
    const html = draw(desk.id, false);
    expect(html).toContain('aria-label="Flow permission"');
    expect(html).not.toContain('flow =');
    expect(html).not.toContain('agora node flow');
    expect(draw(undefined, false)).not.toContain('Add a machine');
  });
});
