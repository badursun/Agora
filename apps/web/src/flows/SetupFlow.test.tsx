// @vitest-environment jsdom
import { act } from 'react';
import { createRoot } from 'react-dom/client';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { setLanguage } from '../i18n';
import { SetupFlowDialog } from './SetupFlow';
import { DEMO_TEAM, fixedFlowSource } from './flowDemo';
import { LEAD_DEV_REVIEW_TOML } from './flowTemplate';
import type { FlowEnableRequest, FlowSource } from './flowSource';

const AT = new Date(2026, 11, 11, 14, 0).getTime();
let host: HTMLDivElement;
const mount = (source: FlowSource, current = source.flow('p')) => {
  host = document.createElement('div'); document.body.append(host);
  act(() => createRoot(host).render(<SetupFlowDialog source={source} flowKey="p" current={current} onClose={() => {}} />));
};
const q = <E extends Element = HTMLElement>(s: string) => document.querySelector<E>(s);
const setText = (el: HTMLTextAreaElement, value: string) => {
  const set = Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value')!.set!;
  act(() => { set.call(el, value); el.dispatchEvent(new Event('input', { bubbles: true })); });
};
afterEach(() => { setLanguage('en'); host?.remove(); document.body.innerHTML = ''; });

describe('Set up a flow (t-6005)', () => {
  it('draws the template, warns it replaces the flow in force, and keeps Start off while a part runs nobody', () => {
    mount(fixedFlowSource('p', AT));
    expect(q('[data-flow-replace]')?.textContent).toContain('lead-dev-review');
    expect(document.querySelectorAll('[data-flow-step]')).toHaveLength(9);
    expect(document.querySelectorAll('[data-flow-part]')).toHaveLength(2);
    // The reviewer's agent is stopped in the demo team: Start / Choose another, and the reason beside Start flow.
    const reviewer = q('[data-flow-part="reviewer"]')!;
    expect(reviewer.textContent).toContain('not running');
    expect(reviewer.querySelector('[data-flow-part-other]')).not.toBeNull();
    expect(q('[data-flow-setup-reason]')?.textContent).toBe('Reviewer has no running agent');
    expect(q<HTMLButtonElement>('[data-flow-start]')!.disabled).toBe(true);
    expect(document.querySelectorAll('[data-flow-machine]')).toHaveLength(3);
  });

  it('sends the exact text drawn, the parts, the limits and the time', async () => {
    const enable = vi.fn(async (_p: string, _r: FlowEnableRequest) => {});
    const team = { ...DEMO_TEAM, roles: DEMO_TEAM.roles.map((r) => (r.agent ? { ...r, agent: { ...r.agent, running: true } } : r)) };
    mount({ ...fixedFlowSource('p', AT), team: () => team, enable });
    const start = q<HTMLButtonElement>('[data-flow-start]')!;
    expect(start.disabled).toBe(false);
    await act(async () => start.click());
    const [projectId, request] = enable.mock.calls[0]!;
    expect(projectId).toBe('p');
    expect(new TextDecoder().decode(request.text)).toBe(LEAD_DEV_REVIEW_TOML);
    expect(request.bindings).toEqual([{ slot: 'developer', role: 'developer' }, { slot: 'reviewer', role: 'reviewer' }]);
    expect(request).toMatchObject({ name: 'lead-dev-review', hours: 4, limits: { tasks: 10, stepsPerTask: 50, checksPerHour: 20 } });
  });

  it('keeps Start off, saying why, while a flow that waits for a Review decision is set up on a board without Review (t-6476)', () => {
    const team = { ...DEMO_TEAM, roles: DEMO_TEAM.roles.map((r) => (r.agent ? { ...r, agent: { ...r.agent, running: true } } : r)) };
    mount({ ...fixedFlowSource('p', AT), team: () => team, review: () => false });
    expect(q('[data-flow-setup-reason]')?.textContent).toBe('Review is off for this project, and this flow waits for your Review decision');
    // A setting, not something waiting on the person: neutral, never amber.
    expect(q('[data-flow-setup-reason]')!.className).toContain('text-muted');
    expect(q('[data-flow-setup-reason]')!.className).not.toContain('text-needs-you');
    expect(q<HTMLButtonElement>('[data-flow-start]')!.disabled).toBe(true);
    expect(q('[data-flow-review-on]')).toBeNull();
    // With Review on, nothing holds it back.
    host.remove(); document.body.innerHTML = '';
    mount({ ...fixedFlowSource('p', AT), team: () => team, review: () => true });
    expect(q('[data-flow-setup-reason]')).toBeNull();
    expect(q<HTMLButtonElement>('[data-flow-start]')!.disabled).toBe(false);
  });

  it('offers to turn a shared board’s Review on from the reason, after the confirm (t-6479)', async () => {
    const team = { ...DEMO_TEAM, roles: DEMO_TEAM.roles.map((r) => (r.agent ? { ...r, agent: { ...r.agent, running: true } } : r)) };
    const turn = vi.fn(async () => {});
    mount({ ...fixedFlowSource('p', AT), team: () => team, review: () => false, reviewSwitch: () => turn });
    act(() => q<HTMLButtonElement>('[data-flow-review-on]')!.click());
    expect(document.querySelector('[data-review-confirm]')?.getAttribute('data-review-confirm')).toBe('on');
    expect(turn).not.toHaveBeenCalled();
    await act(async () => q<HTMLButtonElement>('[data-review-confirm-go]')!.click());
    expect(turn).toHaveBeenCalledWith(true);
  });

  it('says a refused text in words, with the reading’s code, and keeps Start off', () => {
    mount(fixedFlowSource('p', AT));
    act(() => q<HTMLButtonElement>('[data-flow-edit-text]')!.click());
    setText(q<HTMLTextAreaElement>('[data-flow-text]')!, LEAD_DEV_REVIEW_TOML.replace('next = "tests-passed"', 'next = "give-reviewer"'));
    expect(q('[data-flow-refused]')?.getAttribute('data-flow-refused')).toBe('branch');
    expect(q('[data-flow-refused]')?.textContent).toMatch(/^Step tests: /);
    expect(q('[data-flow-setup-reason]')?.textContent).toBe('The text is not a flow yet');
    expect(q<HTMLButtonElement>('[data-flow-start]')!.disabled).toBe(true);
  });

  it('finds a running member of a role even when a stopped member precedes it (F2725)', () => {
    const team = {
      ...DEMO_TEAM,
      roles: [
        { role: 'developer' as const, agent: { name: 'old-dev', machine: 'Server', running: false } },
        { role: 'developer' as const, agent: { name: 'live-dev', machine: 'Laptop', running: true } },
        { role: 'reviewer' as const, agent: { name: 'rev', machine: 'Laptop', running: true } },
      ],
    };
    mount({ ...fixedFlowSource('p', AT), team: () => team });
    expect(q('[data-flow-part="developer"]')?.textContent).toContain('live-dev');
    expect(q('[data-flow-part="developer"]')?.textContent).not.toContain('not running');
    expect(q('[data-flow-setup-reason]')).toBeNull();
    expect(q<HTMLButtonElement>('[data-flow-start]')!.disabled).toBe(false);
  });

  it('names the machine policy file instead of UI settings (t-6971)', () => {
    mount(fixedFlowSource('p', AT));
    const dialogText = q('[data-flow-setup]')!.textContent ?? '';
    expect(dialogText).toContain('policy file');
    expect(dialogText).toContain('flow = give');
    expect(dialogText).not.toContain('in its own settings');
  });

  it('keeps the text editor and Who does each part visible, and disables Show the steps while text is invalid (t-6971)', () => {
    mount(fixedFlowSource('p', AT));
    act(() => q<HTMLButtonElement>('[data-flow-edit-text]')!.click());
    setText(q<HTMLTextAreaElement>('[data-flow-text]')!, LEAD_DEV_REVIEW_TOML.replace('argv = ["cargo", "test"]', 'argv = []'));
    const toggle = q<HTMLButtonElement>('[data-flow-edit-text]')!;
    expect(toggle.disabled).toBe(true);
    act(() => toggle.click());
    expect(q<HTMLTextAreaElement>('[data-flow-text]')).not.toBeNull();
    expect(document.querySelectorAll('[data-flow-part]')).toHaveLength(2);
    expect(q<HTMLSelectElement>('[data-flow-part="developer"] select')!.disabled).toBe(true);
  });

  it('asks before overwriting edited flow text when switching back to the template (t-6971)', () => {
    mount(fixedFlowSource('p', AT));
    act(() => q<HTMLButtonElement>('[data-flow-edit-text]')!.click());
    const edited = LEAD_DEV_REVIEW_TOML.replace('cargo', 'pytest');
    setText(q<HTMLTextAreaElement>('[data-flow-text]')!, edited);
    const radios = [...document.querySelectorAll<HTMLButtonElement>('[data-flow-setup] [role="radio"]')];
    const templateBtn = radios[0]!;
    const pasteBtn = radios[1]!;
    act(() => pasteBtn.click());
    expect(q<HTMLTextAreaElement>('[data-flow-text]')!.value).toBe(edited);
    act(() => templateBtn.click());
    expect(q('[data-flow-reset-confirm]')).not.toBeNull();
    expect(q<HTMLTextAreaElement>('[data-flow-text]')!.value).toBe(edited);
    act(() => q<HTMLButtonElement>('[data-flow-reset-keep]')!.click());
    expect(q('[data-flow-reset-confirm]')).toBeNull();
    expect(q<HTMLTextAreaElement>('[data-flow-text]')!.value).toBe(edited);
    act(() => templateBtn.click());
    act(() => q<HTMLButtonElement>('[data-flow-reset-go]')!.click());
    expect(q('[data-flow-reset-confirm]')).toBeNull();
    expect(document.querySelectorAll('[data-flow-step]')).toHaveLength(9);
  });

  it('shows both blocking reasons together, keeps footer actions grouped, and drops file wording (t-6972)', () => {
    mount({ ...fixedFlowSource('p', AT), review: () => false });
    const reason = q('[data-flow-setup-reason]')?.textContent ?? '';
    expect(reason).toContain('Review is off for this project');
    expect(reason).toContain('Reviewer has no running agent');
    expect(reason).toContain(' · ');
    expect(q('.flow-setup__actions [data-flow-start]')).not.toBeNull();
    expect(document.querySelectorAll('.flow-limit')).toHaveLength(4);
    expect(q('[data-flow-setup]')!.textContent).not.toContain('flow’s file');
  });

  it('localizes standard role slot labels in Turkish setup dialog (t-6972)', () => {
    setLanguage('tr');
    mount(fixedFlowSource('p', AT));
    expect(q('[data-flow-part="developer"]')!.textContent).toContain('Geliştirici');
    expect(q('[data-flow-part="reviewer"]')!.textContent).toContain('İnceleyen');
    expect(q('[data-flow-part="developer"]')!.textContent).not.toContain('Developer');
    expect(q('[data-flow-part="reviewer"]')!.textContent).not.toContain('Reviewer');
  });
});
