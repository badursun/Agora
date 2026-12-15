# ADR-0187: An agent asks the person, and the answer comes back to it

Status: Accepted (by this fork's owner, 2026-12-16)
Date: 2026-12-16

## Context

The owner (badursun/Agora fork) leaves long work running for hours. Agents ask questions in their own terminal or chat; the owner
does not see them on returning, and an agent whose context was compacted forgets what it asked, when and why. Today an agent can
reach a person only through an approval (yes/no) or a channel post; a person's Team chat message already reaches an agent as an
unread inbox item that wakes it (t-3741, `deliver_person_post`), but it answers nothing.

## Decision

0. **A question belongs to a board card** (the owner: an agent that asked eight hours and three compactions ago must still know what
   it asked, why and for which work). `ask_person` takes the `task_id` of the card it is about (the agent's claimed task when it
   names none). The question is not written as the card's checkpoint: a checkpoint replaces the last one, and would overwrite the
   agent's own handoff record. Instead the card shows its waiting questions on the board (a chip that opens the inbox), and the agent
   finds them again with `my_questions`, each with its card.
1. Two node tools, answered on the node like `preview_suggest`: `ask_person { question, reason, task_id?, refs? }` returns `q-<n>` at once
   (it never blocks; the agent goes on with other work) and `my_questions { state? }` lists the agent's own questions: id, question,
   reason, asked at, state (`open`, `answered`, `withdrawn`), the answer and when it came. The list lives on the node, so it
   survives context compaction and a node restart.
2. The node keeps them in `<data>/person-questions.json` (owner-only, written whole and durably; at most 20 open per agent and 500 in
   all; answered ones kept 7 days).
3. Schema (append-only): a node event `PersonQuestionChanged { question_id, agent_id, project_id, question, reason, asked_at_ms,
   state, answered_at_ms }` and a command `PersonQuestionAnswer { question_id, agent_id, body }` the hub routes to the agent's node
   with the person stamped as for `TeamChatPost`; capability `person.question.v1`. Older peers see nothing new.
4. The answer reaches the agent with `deliver_person_post`, its body led by the question id, so it is an unread message that wakes the
   agent (every message wakes, fork 2026-12-15) and `my_questions` shows it answered.
5. The window shows them as an **inbox**: a small notice in the bottom corner (as sites show a message badge) with the number of open
   questions, always noticeable; a click opens the inbox: one row per question with project, agent, card, when asked (and how long
   ago) and why; the person opens one, answers it, and it closes. Across every machine. An open question also counts on its agent's
   row.

## Consequences and checks

A question is untrusted agent text shown to a person: rendered as plain text, bounded (question 2000 bytes, reason 500), control and
hidden characters dropped (as `preview_suggest`); an answer is the person's text and grants nothing (threat-model row). Rate: 10
questions per agent per hour. Tests: the tools' arguments and limits, the file's caps and retention, an answer that wakes the agent,
`my_questions` after a node restart, the window's list in both themes.

Without the schema step (if refused), the fallback is a `[question q-N]` post to the project's channel and an answer by Team chat
that starts with `q-N`; there is then no real waiting list.
