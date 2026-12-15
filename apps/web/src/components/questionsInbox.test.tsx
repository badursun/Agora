// @vitest-environment jsdom
// ADR-0187 (fork, 2026-12-16): the agents' questions to the person as an inbox in the corner. A question asked is kept in the view
// from the snapshot and the live event, an answered one leaves it; the corner notice counts them, opens the list, and an answer goes
// to that agent as a Team chat message that starts with the question's id.
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { setLanguage } from '../i18n';
import type { AgentTileModel } from '../model';
import { applyEvent, fromSnapshot, type PersonQuestion } from '../net/view';
import { setTeamChatPostAccess } from '../net/teamChatPost';
import { answerBody, QuestionsInbox, setOpenQuestions, useQuestionsOfTask } from './QuestionsInbox';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLElement;
let root: Root;
beforeEach(() => { setLanguage('en'); host = document.createElement('div'); document.body.append(host); root = createRoot(host); });
afterEach(() => { act(() => root.unmount()); host.remove(); setTeamChatPostAccess(undefined); setOpenQuestions([]); });

const asked = { questionId: 'q-3', agentId: 'agent-2', projectId: 'p', taskId: 't-9', question: 'Which port?', reason: 'the preview', askedAtMs: 1_000, state: 'open' };

describe('the questions inbox', () => {
  it('keeps open questions from the snapshot and the live events', () => {
    const v = fromSnapshot({ pos: 5, personQuestions: [{ ...asked, nodeId: 'mini' }] });
    expect([...(v.questions?.keys() ?? [])]).toEqual(['mini/q-3']);
    expect(v.questions?.get('mini/q-3')?.agentId).toBe('mini/agent-2');
    applyEvent(v, 6, { producerId: 'mac', body: 'personQuestionChanged', personQuestionChanged: { ...asked, questionId: 'q-1' } } as never);
    expect(v.questions?.has('mac/q-1')).toBe(true);
    applyEvent(v, 7, { producerId: 'mini', body: 'personQuestionChanged', personQuestionChanged: { ...asked, state: 'answered' } } as never);
    expect(v.questions?.has('mini/q-3')).toBe(false);
  });

  it('shows a corner notice, opens the list and sends an answer led by the question id', async () => {
    const sent: [string, string, string][] = [];
    setTeamChatPostAccess({ post: async (projectId, to, body) => { sent.push([projectId, to, body]); return { messageId: 'p-1', delivered: 1 }; } });
    const q: PersonQuestion = { key: 'mini/q-3', nodeId: 'mini', questionId: 'q-3', agentId: 'mini/agent-2', projectId: 'p', taskId: 't-9', question: 'Which port?', reason: 'the preview', askedAtMs: 1_000 };
    const agent = { id: 'mini/agent-2', name: 'claude · mint', project: 'Agora', projectId: 'proj-1' } as AgentTileModel;
    act(() => root.render(<QuestionsInbox questions={[q]} fleet={[agent]} now={3_600_000} />));
    const badge = host.querySelector<HTMLButtonElement>('[data-questions-badge]')!;
    expect(badge.textContent).toContain('1 question for you');
    expect(host.querySelector('[role="dialog"]')).toBeNull();
    act(() => badge.click());
    const row = host.querySelector('[data-question="mini/q-3"]')!;
    expect(row.textContent).toContain('claude · mint');
    expect(row.textContent).toContain('Agora');
    expect(row.textContent).toContain('t-9');
    expect(row.textContent).toContain('Which port?');
    expect(row.textContent).toContain('the preview');
    const box = row.querySelector('textarea')!;
    const setter = Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value')!.set!;
    act(() => { setter.call(box, ' 53100 '); box.dispatchEvent(new Event('input', { bubbles: true })); });
    const send = [...row.querySelectorAll('button')].find((b) => b.textContent === 'Answer')!;
    await act(async () => { send.click(); });
    expect(sent).toEqual([['proj-1', 'mini/agent-2', 'q-3: 53100']]);
    expect(answerBody('q-7', ' yes ')).toBe('q-7: yes');
  });

  it('tells a board card how many of its questions wait', () => {
    function Chip({ id }: { id: string }) { return <span>{useQuestionsOfTask(id)}</span>; }
    act(() => root.render(<><Chip id="t-9" /><Chip id="t-1" /></>));
    expect(host.textContent).toBe('00');
    const q: PersonQuestion = { key: 'mini/q-3', nodeId: 'mini', questionId: 'q-3', agentId: 'mini/agent-2', projectId: 'p', taskId: 't-9', question: 'x', reason: '', askedAtMs: 1 };
    act(() => setOpenQuestions([q, { ...q, key: 'mini/q-4', questionId: 'q-4' }]));
    expect(host.textContent).toBe('20');
    act(() => setOpenQuestions([]));
  });

  it('shows nothing while no question is open', () => {
    act(() => root.render(<QuestionsInbox questions={[]} fleet={[]} now={0} />));
    expect(host.querySelector('[data-questions-inbox]')).toBeNull();
  });
});
