// @vitest-environment jsdom
// t-1797364488373121 (fork, 2026-12-16): the pencil's window edits an agent's name, colour and role together. The name and the colour
// stay on this device; a changed role is sent as the team change for that agent, and nothing is sent for a role left as it was.
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { setLanguage } from '../i18n';
import type { AgentTileModel } from '../model';
import { agentColourOf, parseAgentColours, resetAgentColours, setAgentColour } from '../net/agentColour';
import { agentNameOf } from '../net/agentNames';
import { EditAgentDialog } from './EditAgentDialog';
import { RoleEditContext, type RoleEdit } from './LeaderMenu';
import { SessionRenameContext } from '../net/sessionRename';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLElement;
let root: Root;
beforeEach(() => { setLanguage('en'); localStorage.clear(); resetAgentColours(); host = document.createElement('div'); document.body.append(host); root = createRoot(host); });
afterEach(() => { act(() => root.unmount()); host.remove(); });

const agent = { id: 'mini/agent-7', name: 'claude · mint', accent: 'var(--agent-mint)', state: 'idle', provider: 'anthropic' } as AgentTileModel;
const type = (el: HTMLInputElement, value: string) => {
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')?.set?.call(el, value);
  el.dispatchEvent(new Event('input', { bubbles: true }));
};
const q = <T extends Element>(sel: string) => document.querySelector(sel) as T;

describe('the agent edit window', () => {
  it('saves the name and the colour here, and sends a changed role as one team change', async () => {
    const sent: unknown[] = [];
    const edit: RoleEdit = { current: 'developer', request: (r) => (r === 'developer' ? undefined : { node: 'mini', body: { teamRoleSet: { role: r } } } as never), send: async (x) => { sent.push(x); } };
    let closed = false;
    act(() => root.render(<RoleEditContext.Provider value={new Map([[agent.id, edit]])}><EditAgentDialog agent={agent} onClose={() => { closed = true; }} /></RoleEditContext.Provider>));
    expect(q('[data-edit-agent-role="developer"]').getAttribute('aria-checked')).toBe('true');
    act(() => type(q<HTMLInputElement>('[data-edit-agent-name]'), 'Tester'));
    act(() => q<HTMLButtonElement>('[data-agent-colour-choice="violet"]').click());
    act(() => q<HTMLButtonElement>('[data-edit-agent-role="reviewer"]').click());
    await act(async () => { q<HTMLButtonElement>('[data-edit-agent-save]').click(); });
    expect(sent).toEqual([{ node: 'mini', body: { teamRoleSet: { role: 'reviewer' } } }]);
    expect(agentNameOf(agent.id)).toBe('Tester');
    expect(agentColourOf(agent.id)).toBe('violet');
    expect(closed).toBe(true);
  });

  it('says where the role is set when this window cannot change it, and sends nothing', async () => {
    let closed = false;
    act(() => root.render(<EditAgentDialog agent={agent} onClose={() => { closed = true; }} />));
    expect(q('[data-edit-agent-role-off]')).not.toBeNull();
    await act(async () => { q<HTMLButtonElement>('[data-edit-agent-save]').click(); });
    expect(closed).toBe(true);
    expect(agentColourOf(agent.id)).toBeUndefined();
  });

  it('keeps only colours it knows, and amber is not one', () => {
    expect([...parseAgentColours('{"v":1,"agents":{"a/1":"teal","a/2":"amber","a/3":"nope"}}')]).toEqual([['a/1', 'teal']]);
    setAgentColour('a/1', 'rose');
    expect(agentColourOf('a/1')).toBe('rose');
    setAgentColour('a/1', undefined);
    expect(agentColourOf('a/1')).toBeUndefined();
  });
  // ADR-0190 (fork): the conversation's name, where the agent's machine renames; sent only when it changed, and checked first.
  it('renames the conversation in the agent\'s tool only when the name changed', async () => {
    const renamed: string[] = [];
    const access = { offered: () => true, rename: async (_: AgentTileModel, name: string) => { renamed.push(name); } };
    const named = { ...agent, sessionName: 'Login fix' } as AgentTileModel;
    act(() => root.render(<SessionRenameContext.Provider value={access}><EditAgentDialog agent={named} onClose={() => {}} /></SessionRenameContext.Provider>));
    expect(q<HTMLInputElement>('[data-edit-agent-talk]').value).toBe('Login fix');
    await act(async () => { q<HTMLButtonElement>('[data-edit-agent-save]').click(); });
    expect(renamed).toEqual([]);
    act(() => root.render(<SessionRenameContext.Provider value={access}><EditAgentDialog key="2" agent={named} onClose={() => {}} /></SessionRenameContext.Provider>));
    act(() => type(q<HTMLInputElement>('[data-edit-agent-talk]'), 'Billing work'));
    await act(async () => { q<HTMLButtonElement>('[data-edit-agent-save]').click(); });
    expect(renamed).toEqual(['Billing work']);
  });

  it('shows a name it cannot change, and no field where there is none and no rename', () => {
    act(() => root.render(<EditAgentDialog agent={{ ...agent, sessionName: 'Old talk' } as AgentTileModel} onClose={() => {}} />));
    expect(q<HTMLInputElement>('[data-edit-agent-talk]').disabled).toBe(true);
    act(() => root.render(<EditAgentDialog key="b" agent={agent} onClose={() => {}} />));
    expect(q('[data-edit-agent-talk]')).toBeNull();
  });
});
