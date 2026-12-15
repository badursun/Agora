import { useEffect, useState, useSyncExternalStore } from 'react';
import { t } from '../i18n';
import type { AgentTileModel } from '../model';
import type { PersonQuestion } from '../net/view';
import { postBytes, TEAM_CHAT_MAX_BYTES, useTeamChatPostAccess } from '../net/teamChatPost';
import { ago } from '../net/time';
import { visible } from '../net/hidden';
import { Icon } from './Icon';

// ADR-0187 (fork, 2026-12-16): the agents' questions to the person as an inbox. A small notice in the bottom corner, always there while
// a question is open (as sites show a message badge); a click opens the list: each question with its project, agent, card, when and
// why, and a box to answer it. The answer goes to that agent as the person's Team chat message starting with the question's id, which
// its node reads as the answer (the question then closes everywhere). The agent's words are shown as plain text only.

// The open questions the window knows, for the board's cards (a card shows how many of its questions wait), and a request to open the
// inbox from elsewhere (a card's chip). The app sets them from its view; the inbox is mounted once.
let known: readonly PersonQuestion[] = [];
let openAsked = 0;
const watchers = new Set<() => void>();
const tell = () => { for (const w of [...watchers]) w(); };
const watch = (w: () => void) => { watchers.add(w); return () => { watchers.delete(w); }; };
export function setOpenQuestions(list: readonly PersonQuestion[]): void { known = list; tell(); }
/** How many open questions are about the board card `taskId`. */
export function useQuestionsOfTask(taskId: string | undefined): number {
  return useSyncExternalStore(watch, () => (taskId ? known.filter((q) => q.taskId === taskId).length : 0), () => 0);
}
export function openQuestionsInbox(): void { openAsked++; tell(); }

/** The body an answer is sent as: the question's id first, so the agent's node knows which question it answers. */
export const answerBody = (questionId: string, answer: string): string => `${questionId}: ${answer.trim()}`;

function Row({ q, agent, now, onDone }: { q: PersonQuestion; agent?: AgentTileModel; now: number; onDone: () => void }) {
  const access = useTeamChatPostAccess();
  const [answer, setAnswer] = useState('');
  const [busy, setBusy] = useState(false);
  const [failed, setFailed] = useState(false);
  const body = answerBody(q.questionId, answer);
  const tooLong = postBytes(body) > TEAM_CHAT_MAX_BYTES;
  const send = async () => {
    if (!access || !answer.trim() || tooLong || busy) return;
    setBusy(true);
    setFailed(false);
    try {
      await access.post(agent?.projectId ?? q.projectId, q.agentId, body, `answer:${q.key}`);
      setAnswer('');
      onDone();
    } catch { setFailed(true); }
    finally { setBusy(false); }
  };
  return <li className="grid gap-1.5 border-b border-line px-3 py-2.5 last:border-b-0" data-question={q.key}>
    <div className="flex min-w-0 flex-wrap items-center gap-x-1.5 text-xs text-muted">
      <span className="truncate font-medium text-ink">{visible(agent?.name ?? q.agentId)}</span>
      <span aria-hidden>·</span><span className="truncate">{visible(agent?.project || q.projectId)}</span>
      {q.taskId && <><span aria-hidden>·</span><code className="truncate">{visible(q.taskId)}</code></>}
      <span className="ms-auto flex-none" title={new Date(q.askedAtMs).toLocaleString()}>{ago(q.askedAtMs, now)}</span>
    </div>
    <p className="m-0 whitespace-pre-wrap break-words">{visible(q.question)}</p>
    {q.reason && <p className="m-0 whitespace-pre-wrap break-words text-xs text-muted"><span className="font-medium">{t('questions-why')}</span> {visible(q.reason)}</p>}
    <textarea rows={2} value={answer} onChange={(e) => setAnswer(e.target.value)} aria-label={t('questions-answer-label', { id: q.questionId })}
      onKeyDown={(e) => { if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) void send(); }}
      className="w-full resize-y rounded-xs border border-line bg-surface-0 px-2 py-1.5 text-[0.8125rem]" placeholder={t('questions-answer-placeholder')} />
    <div className="flex items-center gap-2">
      {failed && <span role="alert" className="text-xs text-danger">{t('questions-send-failed')}</span>}
      {tooLong && <span role="alert" className="text-xs text-danger">{t('team-chat-post-too-long')}</span>}
      <button type="button" className="button button--primary ms-auto" disabled={!access || !answer.trim() || tooLong || busy} onClick={() => void send()}>{t('questions-send')}</button>
    </div>
  </li>;
}

export function QuestionsInbox({ questions, fleet, now }: { questions: readonly PersonQuestion[]; fleet: readonly AgentTileModel[]; now: number }) {
  const [open, setOpen] = useState(false);
  const asked = useSyncExternalStore(watch, () => openAsked, () => 0);
  useEffect(() => { if (asked > 0) setOpen(true); }, [asked]);
  useEffect(() => { setOpenQuestions(questions); }, [questions]);
  if (questions.length === 0) return null;
  const sorted = [...questions].sort((a, b) => a.askedAtMs - b.askedAtMs);
  const byId = new Map(fleet.map((a) => [a.id, a]));
  return <div className="fixed bottom-4 end-4 z-30 flex flex-col items-end gap-2" data-questions-inbox>
    {open && <section role="dialog" aria-label={t('questions-title')} className="flex max-h-[min(70dvh,36rem)] w-[min(28rem,calc(100vw-2rem))] flex-col overflow-hidden rounded-l border border-line bg-surface-raised text-ink shadow-pop">
      <header className="flex flex-none items-center gap-2 border-b border-line px-3 py-2">
        <h2 className="m-0 flex-1 text-sm font-semibold normal-case tracking-normal">{t('questions-title')}</h2>
        <button type="button" className="ide-iconbtn" onClick={() => setOpen(false)} aria-label={t('questions-close')} title={t('questions-close')}><Icon name="close" /></button>
      </header>
      <ul className="m-0 min-h-0 flex-1 list-none overflow-y-auto p-0">
        {sorted.map((q) => <Row key={q.key} q={q} agent={byId.get(q.agentId)} now={now} onDone={() => {}} />)}
      </ul>
    </section>}
    <button type="button" className="relative flex items-center gap-2 rounded-full border border-line bg-surface-raised px-3.5 py-2 text-ink shadow-pop hover:border-accent"
      aria-expanded={open} onClick={() => setOpen(!open)} data-questions-badge>
      <Icon name="chat" className="size-4" />
      <span className="text-[0.8125rem] font-medium">{t('questions-badge', { count: questions.length })}</span>
      <span aria-hidden className="absolute -end-1 -top-1 grid min-w-5 place-items-center rounded-full bg-needs-you px-1 text-xs font-semibold text-surface-0">{questions.length}</span>
    </button>
  </div>;
}
