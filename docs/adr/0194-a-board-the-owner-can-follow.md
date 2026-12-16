# 0194. A board the owner can follow: waiting on you, a closing checklist, decisions on Telegram (fork)

Status: Accepted (the owner, 2026-12-16: "tamam hangi sırayla istiyorsan başla, bitir")
Date: 2026-12-16

## Context

The board (ADR-0039, ADR-0125, ADR-0163) is where agents take and report work. The owner (2026-12-16) finds it hard to follow:

- Reading cards, seeing which card comes next, and grasping the priorities is hard.
- The approval process is hard. A finished card that waits for the owner's word stays in Doing, and its holder gets
  "you hold a claimed task and are idle" reminders every few minutes (ADR-0147), which is noise for the agent and hides the
  card's real state from the owner.
- Nothing says what "done" means for a card. A report is free text, so the owner checks it alone.
- Nothing says how long a card has been worked on.

The owner asked for (their words in brackets):

1. a place for what waits on them ("seni bekliyor");
2. a card's move to be sent to them on Telegram with its details, answered with approve or reject ("kart geçişinde telegramdan
   bana detay gelmeli, onay veya red vermeliyim");
3. a conversation on the card, and editing a card an agent holds;
4. a closing checklist: a card is done only when its requirements are met, checked by the reviewer and the leader ("denetçi +
   yönetici bunu yapmalı");
5. the time spent on a card since it was taken ("kartta ne kadar zaman geçmiş");
6. a limit on how many cards an agent holds at once;
7. the next card and the priorities readable at a glance.

Not wanted: release targets or epics, card templates or recurring cards.

## Decision

The board's writer (the hub for a shared board, the machine for its own board, ADR-0189) keeps everything below. Each part is
its own capability, so an older window or node keeps today's board.

1. **Waiting on you.** A task is *waiting on the owner* when:
   - it is in Review (its report waits for a decision), or
   - its holder has an open question for the person (`ask_person`, ADR-0187) naming the task, or
   - its holder marked it so with a new mesh tool `task_wait_person { task_id, reason }` (for "show me, I wait for your
     'bitti'"). The holder keeps the claim; its next `task_checkpoint` or any edit by the owner ends the wait.

   A waiting task is never the subject of an idle reminder. The window shows a **Waiting on you** view above the columns: one
   line per task, oldest first, with why it waits and its one action (Read report, Answer, Look). Its count is in the Board's
   tab and in the Needs-you count.
2. **Decisions on Telegram.** When a task starts waiting on the owner, the board writer's machine sends it to the owner on
   that machine's Telegram bot (ADR-0193): the title, what was done (the report or reason, cut to 1500 characters), the
   checklist with each item's state, the time on the card, and a link to the card. The owner answers in the chat:
   - **Approve** (a button, or a reply "onay") accepts the report, which then follows point 4;
   - **Reject** (a button, or a reply that starts with "red") asks for a reason and returns the task to its holder with it;
   - any other reply is posted to the card's conversation (point 3) and reaches the holder.

   A shared board's tasks go through the bot of the hub's own machine, when it has one. Only the owner's Telegram user id is
   heard, as in ADR-0193, and the bot's token stays on its machine.
3. **The card's conversation and live edits.** A task gets a bounded conversation (at most 200 entries, each at most 4 KiB of
   untrusted text, oldest dropped first): the owner's notes, the holder's answers, Telegram replies, and a line for each
   decision. A note from the owner reaches the holder as a mesh message naming the task. The owner may change the title,
   detail, priority, labels and checklist of a claimed task too; the holder gets a message with what changed.
4. **The closing checklist.** A task may carry a checklist of at most 30 items (each at most 200 characters), written when it is
   made or later by the owner or the leader. Each item has three marks:
   - *done*, set by the holder with a short proof (a commit, a path, a screenshot path);
   - *checked by the reviewer*, set by an agent with the Reviewer role that did not hold the task (ADR-0155 provenance);
   - *checked by the leader*, set by the project's leader.

   A task with a checklist reaches Done only when every item has all three marks, then the owner's approval (point 2, or Accept
   in the window). Without a Reviewer in the team the leader's mark is enough, and the card says so. The owner can still Mark
   done by hand (ADR-0163 Amendment A); the card then says the checklist was skipped.
5. **Time on the card.** The writer records when the current claim started and how long the task was in each state (open,
   claimed, waiting on the owner, Review). The card shows the time since it was taken, live; its details show the time per state,
   how many times it came back from Review, and the tokens its holders' runs used while they held it (from the usage the machines
   already report).
6. **At most N cards per agent.** A project setting, owner only, default 2 (1 to 10 or off): `task_claim` refuses a claim
   beyond it with `task.claim_limit`, naming the tasks the agent holds. A task waiting on the owner does not count.
7. **Next and priority at a glance.** The Board opens on a **Next** view for the owner: Waiting on you first, then To do in its
   order, then Doing with each card's holder and time, then the Backlog's first five by priority. Each line has a priority mark
   in words (Urgent, High), not a colour alone. The columns stay one click away.

## Consequences

- Schema additions (maintainer's OK needed): the wait mark and its reason, the conversation, the checklist and its marks, the
  per-state times, the claim limit, and the Telegram decision. All are new fields or messages; nothing published changes shape.
- New mesh tools: `task_wait_person`, `task_check_item`, `task_note`. Existing tools keep their meaning; `task_complete` on a
  task with an unfinished checklist is refused with `task.checklist_open`.
- The Telegram bridge gains buttons (inline keyboard callbacks), still answered only from the owner's user id.
- Idle reminders become quieter: a waiting task no longer counts as idle work.
- Order of work: 1 and 5 (they remove the noise and need no Telegram), then 4, then 2, then 3, 6 and 7.

## Implementation (slice 1, 2026-12-16)

Built for a machine's own board (the boards this fork uses, ADR-0189), as capability `node.task_desk.v1`:

- The machine keeps a desk beside each card in `<data>/task-desk.json` (`crates/agora-node/src/task_desk.rs`): the wait, the
  checklist with its three marks, the conversation (200 notes kept, 30 shown), the time per state, the returns, and whether the
  owner approved. It rides on each card's row as `LocalTaskBoardRow.desk`.
- Mesh tools `task_wait_person`, `task_note` and `task_checklist` (one tool for add, remove and the three marks, in place of
  `task_check_item`). `task_complete` on a card whose checklist is not complete is refused with `task.checklist_open` and the open
  items; with a checklist, or with "every finished card waits for my approval" on, it puts the card in the owner's wait instead
  and answers `waiting_for_approval`. After the owner approves, the holder calls `task_complete` again and the card closes.
- The owner acts with `TaskDeskAct` (approve, reject with a reason, note, add or remove an item), signed by their device over
  `directory-action-v1` with the operation `desk` and the act's digest as kind; the hub forwards it from the unscoped owner only.
- Telegram: a waiting card goes to the machine's bot with Approve and Reject buttons; Reject asks for the reason; a reply
  "onay"/"red …" decides, any other reply is a note on the card.
- The window: the card shows its wait, the time since it was taken, its checklist count and its returns; the details show the
  desk with Approve and Reject, the checklist, and the conversation; the board's top line lists what waits on you and the next
  three cards (To do first, then priority).
- The claim limit and "every finished card waits for my approval" are machine settings beside the reminders (the machine page's
  Reminders tab), the limit off by default rather than 2, so a machine's other projects keep their pace until the owner sets it.

Not yet: the shared board (the hub as writer), tokens per card, the owner's live edit of a held card's title and detail, and
the full Next view (the top line stands in for it). They are in `docs/backlog/follow-ups.md`.
