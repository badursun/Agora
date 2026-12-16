# 0189. One board for a project on every machine, also while the hub is away (fork)

Status: Accepted
Accepted: 2026-12-16 (the owner: "uygundur")
Date: 2026-12-16

## Context

The owner wants agents on different machines, and later behind different hubs, to work on one project with one board that every
machine reaches the same way (t-1797364488373204). ADR-0039 and its amendments already give a shared project one board on the hub:
the hub is its single writer, local work moves there when a second machine joins (Amendment B), and the window shows it. What is
still in the way:

1. While the hub is unreachable a shared project's board calls fail with `board.unavailable`; an agent cannot even note new work.
2. A machine's own board (one machine, no hub board) and the shared board look like two places in the window.
3. The node's own nudges (an idle agent that holds a task, the leader's check-in, t-1797364488373127) count only the node's board.
4. A project behind two hubs has two boards; nothing joins them.

## Decision (proposed)

1. **The hub board stays the one source of truth** for a shared project (ADR-0039). No machine-by-machine merge of two writers.
2. **Write while away, in order, on return.** A node keeps an outbox of the board calls its agents make while the hub is
   unreachable: only `task_create`, `task_create_subtask`, `task_update` and `task_complete`, at most 64 per project, each with a
   node-local id. The agent gets `{ queued: true, local_id }`. On reconnect the node replays them in order through `BoardCall`;
   the hub assigns real ids and the node tells the agent the mapping by an `agora` notice. A refused replay (the task changed
   meanwhile) is reported the same way and dropped. `task_claim` and leases still fail closed: they decide between machines.
3. **One board in the window.** The board place shows the project's board, shared or not, with each task's machine and agent;
   the words "local" and "shared" leave the UI (the machine column says where).
4. **Nudges read the board the agent uses.** The leader's check-in and the held-task nudge take their counts from the hub's
   board answer for a shared project (the node already receives `TaskChanged` for its projects), and from the broker otherwise.
5. **Two hubs** are left for later: a project is shared within one hub. Joining hubs needs its own ADR (identity, trust, which
   hub writes).

## Consequences

Item 2 needs a new reply shape for queued calls (`queued`, `local_id`), a node-side outbox file and a notice; schema only if the
mapping should reach the window as an event. Items 3 and 4 are code and UI only. Tests: calls queued while away and replayed in
order; a refused replay; a full outbox; a claim refused while away; counts for a shared project in the check-in.

## Built (2026-12-16)

- Decision 4: the leader's check-in takes its counts from the hub's `task_list` for a shared project, asked at most once a minute
  and never waited for (the broker's counts until it answers).
- Decision 3: a project shows one board: the hub's empty copy beside a single machine board (Review on or off) is left out, and that
  machine board is the project's board (`projectBoard`). The window's words already named neither "local" nor "shared".
- Decision 2: the outbox, as decided, kept in `<data_dir>/sessions/board-outbox.json`. A call is kept only when it surely never
  reached the hub (no link, or the link's own `node.offline`); one that timed out is not, so a replay never makes a task twice. The
  replay runs from the mail-resume round on a thread of its own, and the mapping reaches the agent as an Agora message; nothing new
  goes to the window, so no schema change.
