# 0177. The board's limits say which limit was hit, and finished cards do not crowd out new ones

Status: Accepted 2026-12-13 for (a) and (c), both built: (a) in 8b6fe423a, (c) in 651c3daaa (the maintainer, 2026-12-13: "hepsi önerdiğin gibi"; agent-224 took it as the explicit OK for (c)'s additive schema step). (b) the windowed board is not decided now (not needed at today's numbers); the multi-board question below is a separate, later decision.
Date: 2026-12-13

Proposed by agent-227 for blackview/agent-224, after the maintainer's question: "why must every window see all of them", and that the limits are confusing.
It is a schema change (error parameters), so nothing is built until the maintainer's OK. This is the audit behind it: what a window receives, what a card
costs, every limit that can refuse a card, what is confusing, and four options with a recommendation. Builds on
[ADR-0039](0039-shared-project-board.md) (the shared board), [ADR-0125](0125-review-a-task-before-accepting-it.md) (Review and the node's own boards),
[ADR-0148](0148-people-shape-the-board-and-agents-can-give-a-task-back.md) (archive) and [ADR-0022](0022-performance-budgets.md) (budgets).

## Context

### What a window receives about boards

- **One list of cards.** `Snapshot.tasks` (`schema/agora/v1/client.proto`, `TaskSnapshot`) carries every card of every board the window is scoped to:
  shared boards and node-local Review boards alike (`local_board_node_id`, empty for a shared one). `local_review_boards` only says which boards are in
  Review mode; it carries no cards (`LocalReviewBoardSnapshot`: a state per board).
- **What is not in it:** the card's detail, its summary and its history (read on demand with `TaskRead`), and **archived cards**: "out of every snapshot and
  `task_list`" (`events.proto`, `TaskFields.archived`). A card in the snapshot is its ids, its title (at most 512 bytes), its holder, its fields (labels at most
  8 of 32 bytes, priority, rank, stage, created-by, release reason of at most 512 bytes), and, when set, the assignment anchor, the review, the checkpoint and the
  flow place.
- **Live changes** are one event per change (`TaskChanged`, `TaskFieldsChanged`, ...), after the snapshot. A window that cannot keep up is dropped and comes back
  with a snapshot ([performance.md](../design/performance.md), t-5189).
- **The window shows a lane 50 cards at a time** (`COLUMN_PAGE`, `apps/web/src/components/boardColumns.ts:25`, "Show more"), so the person never sees all of
  them at once, but the window **holds** all of them: the transport has no way to ask for fewer.
- **A scoped window** (a member, or an owner limited to projects) gets the snapshot cut to its projects (`Scope::filter_view`), so the cost below is per
  window's own projects.

### What a card costs

Measured on the real messages with a test that builds them (`crates/agora-protocol/tests/board_card_sizes.rs`, run with `--ignored --nocapture`; the cards are
invented but shaped as the hub builds them; protobuf bytes with each card's tag and length):

| One card | Bytes |
| --- | ---: |
| open, a 50-character title, two labels | 106 |
| claimed, with the assignment anchor (workspace, branch, head, run) | 328 |
| the heaviest the limits allow: 512-byte title, 8 labels, release reason, anchor, review, checkpoint | 3,325 |
| one live `TaskChanged` event body | 98 |

| Cards | Snapshot, typical (one in three claimed) | Snapshot, if every card were the heaviest |
| ---: | ---: | ---: |
| 100 | 18 KB (17.7 KiB) | 332 KB |
| 1,000 | 180 KB (176 KiB) | 3.3 MB |
| 4,000 | 720 KB (703 KiB) | 13.3 MB |

The frame cap is 1 MiB (`DEFAULT_MAX_PAYLOAD`, `crates/agora-protocol/src/frame.rs:30`): a typical snapshot of 4,000 cards fits one frame; an all-heavy one does
not, and then "what did not fit follows at the snapshot's position" (G020, `fitted_window_snapshot`). A typical board of 1,000 cards costs a window about
176 KiB at each (re)connect.

Existing measurements still apply ([performance.md](../design/performance.md), t-803 and t-4538/t-5189/t-5298): at 4,095 cards the hub holds about
0.7 MiB per modern window (1.2 MiB per legacy window), the refresh snapshot is encoded once for all windows, 50 windows at 5,200 board events a second were
served with no drop, and a slow window is let go by the queue rule. The window's own work on the cards, measured now in plain code (a throwaway vitest on
blackview under load): building the lanes 0.05 / 0.46 / 1.17 ms and a text filter 0.20 / 1.89 / 5.48 ms for 100 / 1,000 / 4,000 cards; the page itself draws 50
cards a lane. **So performance is not what hurts: the limits are.**

### Every limit that can answer `board.full` or refuse a card

| Limit | Number | Where | Who meets it |
| --- | ---: | --- | --- |
| Shared board, active (unarchived) cards, **Done ones included** | 1,000 | `agora-mesh/src/broker/fields.rs:13`, `check_shared_task_capacity` `:749` | an agent's `task_create` and subtask (`hub/board/mod.rs:2077`, `check_board_growth` `:2278`) |
| the same, an **owner's** create | 1,000 | `fields.rs:~473-494` | the owner's create archives the oldest Done cards to make room; `board.full` only when there is no Done card to archive |
| the same, un-archiving a card | 1,000 | `fields.rs:634` | the owner |
| Shared board, archived cards | 5,000 | `fields.rs:14`, `archive_rows` `:294` | **not a refusal**: archiving removes the oldest archived cards beyond it (the ones nothing retained refers to); `board.full` only when every candidate is referenced |
| Legacy join of a node's own tasks | 500 per join, 1,500 total | `board/mod.rs:159-160`, `legacy_join_room` `:2270`; `broker.rs:666` | an agent's create, the owner's create and an un-archive (`:2343-2348`) |
| A node's own board store | 4,096 cards, 16 MiB, for all its projects | `agora-node/src/mesh_server/local_board.rs:54-55`, `check_capacity` `:1105` | any write that adds or grows a row (create, claim, complete ...) on a machine's own board |
| Done cards kept per project on a node's own board | 500; when the store is full: 100, then the other projects' to 100 | `local_board.rs:58-60`, `trim_and_check_or_make_room` `:1080` | the project's cards are trimmed, then `board.full` |
| A team's or a flow's statement does not fit | storage full, 1,024 projects | `team_writer.rs:204-224`, `flow_writer.rs:23,76`, `hub_team.rs:46,505` | a person's team or flow change |
| Not `board.full`: cards one agent may create | 30 a minute | `broker.rs:101`, `may_create_task` `:1855` | an agent: `mesh.rate_limited` |
| Not `board.full`: the answer of `task_list` | 512 KiB | `agora-mesh/src/mcp.rs:59` | an agent reading |

A claim never answers `board.full` on the shared board (it changes a row, never adds one). On a node's own board it can, at the store's byte bound.

### What is confusing, as the maintainer meets it (each checked in code)

1. **One code, at least six meanings.** `board.full` carries only `project_id` (`error.rs` parameter list, `docs/specs/error-codes.md:113`). It is said for the
   shared board's 1,000, the legacy join, the node's store (cards or bytes), a full team or flow store, and an id that cannot be allocated. The spec line says
   it is for "a local Review board", the window words say "The board is full. Archive a task to make room." (`web.ftl:4684`, shown for **every** cause, a
   team action's too), and the agent words say "The local board for X is full." (`errors.ftl:163`, also said for the shared board). Archiving makes room only
   for the shared board's 1,000.
2. **An agent cannot make room, and an owner can.** `docs/specs/mesh-tools.md:509-511` says so: "An owner's create can archive the oldest Done cards to make
   room"; verified in code (the table above, rows 1-2), and by the existing test
   `caps_keep_referenced_archive_and_make_room_for_an_owner_create` (`fields.rs:1651`): with 1,000 unarchived cards, one of them Done, `check_shared_task_capacity`
   answers `board.full` (what an agent's create meets) and the owner's create succeeds. So a board of 1,000 cards in which most are Done refuses the agents
   (and the flows that create cards for them) until a person archives something.
3. **`task_list` does page, but not when it is asked for everything.** An unfiltered `task_list` that does not fit says "Not every task fit in one answer. Ask
   one status (status) ... and pass next_before as before" (`mcp.rs:902`); only an answer for one status carries `next_before` (`mcp.rs:~910-913`). The hint says
   what to do; the answer to the unfiltered call has no cursor.
4. **Shared and node-local boards differ**: 1,000 active plus 5,000 archived with archiving, against 4,096 cards for the whole node, 500 Done kept per project and
   no archive; the numbers, the remedy and the words differ, and the same code is used.
5. **Done cards count as active** until archived, so "the board is full" often means "the board is full of finished work".

## Options

- **(a) Finished cards stop counting as active and are archived automatically, for any creator.** The create path (agent or owner) archives the oldest Done
  cards when the active count would pass 1,000, as the owner's create already does (`fields.rs:~473`); the agent path (`check_board_growth`) calls the same.
  No schema. Cost: an agent's create now changes other cards (their archive, a `TaskFieldsChanged` each, as for the owner), the history of an archived card
  leaves the snapshot sooner, and archiving feeds the 5,000 cap, whose oldest archived cards are purged: finished work disappears from the board's history
  earlier on a busy board. **Performance:** none added; it removes cards from every snapshot (176 KiB per 1,000 typical cards).
- **(b) The window gets the unfinished cards and per-state counts, and loads Done and archived cards in pages on demand.** A new append-only request/response
  (`BoardPage`), a capability so an old window keeps getting all cards, the counts in the snapshot. Schema. Cost: protocol, hub, node and window work and a second
  load path to keep consistent with live events; the saving is the Done cards' share of each snapshot (a typical 1,000-card board, 176 KiB) and the hub's
  per-window memory (0.7 MiB at 4,095 cards). **Performance (ADR-0022):** reduces snapshot bytes and hub memory per window; adds a request on opening a Done
  lane. Not needed for the budgets today (the numbers above), needed if boards grow past one frame (an all-heavy board, or beyond about 5,000 typical cards).
- **(c) `board.full` carries which limit, the count and the maximum as parameters**, and the words live in the locales: `limit` (`shared_active`,
  `legacy_join`, `store_cards`, `store_bytes`, `team_storage`, `id`), `count`, `max`. The window and the agent say the right sentence and only offer the
  remedy that works ("Archive a Done card" only for `shared_active`). Additive error parameters; a schema step with no new message; an older window
  shows its general sentence. No new cost.
- **(d) Leave the numbers, change nothing.** The numbers are not a performance problem; the confusion and the agent-create refusal stay.

## Recommendation (accepted: (c) and (a); (b) not now; (d) not chosen)

**(c) first, and (a) with it; not (b) now; (d) only if the maintainer wants no change.**

- (c) is small, additive and answers the confusion directly: the person learns which limit, how many, and what to do. It also fixes the spec line and the words
  that name the wrong board.
- (a) removes the one behaviour that blocks work for no reason of cost: agents refused on a board that holds finished cards. It reuses the owner's rule, so
  nothing new is invented. It must come with (c), because it makes the 5,000 archived cap the next limit (finished work is dropped from the history beyond it),
  and with the window's "archived" count so people see it coming (open question 2).
- (b) is the right answer to "why must every window see all of them" only if boards get big: measured, a typical board of 1,000 cards costs a window 176 KiB at
  connect and the window's own work is under 6 ms at 4,000 cards; the cost that is real is the hub's 0.7 MiB per window and the one-frame limit for very heavy
  cards. Decide it when a board or a window passes a number written here (a snapshot over one frame for typical cards, or hub memory per window over
  1 MiB), with a measurement then.

## Next option, not decided: may a project have more than one board, and may a board have an audience?

The maintainer's question: "per machine its own kanban? one board for one agent? which machines and agents see a board? must it be exactly one board per project?"
Read from the code (all as of 2026-12-13):

**Where "one board per project" is baked in.** The board's key is the project id everywhere: `Snapshot.tasks` and `TaskSnapshot` carry `project_id` and a
`local_board_node_id` (`schema/agora/v1/client.proto:237,247`); `BoardEdit` is `project_id` plus one edit (`commands.proto:2358`); every task event names
`project_id` and `task_id`; the broker keeps one `tasks: BTreeMap<TaskId, TaskRec>` with ids `t-N` from one counter (`agora-mesh/src/broker.rs:733`, `next_id` `:845`),
so a task id is unique in the broker, not per board; `depends_on` names other ids in the same broker (`fields.rs:85`); a flow is "a small declarative graph per
project" (ADR-0169 decision 1); the team and leader are per project (ADR-0155 decision 2); leases, handoffs and transfers address projects and agents. A second board per
project would therefore touch the key of every one of these.

**What already behaves like a second board.** (1) The node-local Review board, one per (machine, project) (ADR-0125 Amendment A): its cards ride the same
`Snapshot.tasks` with `local_board_node_id` set, its own limits (4,096 cards, 16 MiB, `local_board.rs:54-55`), its own ids on that node. (2) The scoping of a
person's view: a window gets only the projects its grant names (`Scope`, `agora-hub/src/scope.rs:161`, `filter_view` `:603`), by role (owner, member, viewer) and
for a scoped owner by `projects`. **So a board's audience today is "the people granted its project"; there is no audience per board, per machine or per agent.**
An agent sees the board of the project it runs in; a machine's own board is visible to everyone who may see that machine's project.

**Option (e): the board as its own concept.** A project holds boards (default `main`); each board has an audience (persons or roles, machines, agents), its own card
limits (which also answers the 1,000 cap per board), its own ids (`main/t-12`), and windows receive only the boards they may see (answers "why must every window see
all"). Open points: cross-board `depends_on` and transfers (proposal: refused at first, one error code, since a hidden board's card would leak through the
dependency); migration (today's project board becomes `main`, no data moves); flows and team stay per project (a flow acts on `main`, named in its statement);
what stays append-only (a new `board_id` field next to `project_id`, empty meaning `main`, behind a capability; old windows see `main` only); the window (a board
switcher beside the project name, one paragraph of design, not built here). **Cost: large.** The key of ~10 structures, ids, limits, scoping, flows, the window,
migration and a new authorization surface. **Risk: high.** Who may read a board is an authorization surface (a card's title and holder are private work): a
threat-model entry (T-number) and a hub-side test per path that today filters by project (snapshot, events, `task_list`, handoffs, transfers, previews) come first.

**Cheaper steps that need no full concept.**
1. *A private scratch board per agent* = the node-local board with an agent audience: the machinery exists (ADR-0125 Amendment A: stored on the node, own limits, own ids);
   missing is the audience (today its cards reach every window that sees the project). Cost: medium (one audience field on a local board, the filter in `Scope`/the
   hub's local-board relay, window words); risk: medium (the same new read surface, but one bit wide: "owner agent and owner only").
2. *Window filter only* (no hub change): a person narrows the Board to one machine or agent (the filters exist: `boardChores.ts`); answers "show me only mine", not
   "others may not see".
3. *Nothing*: keep one board per project; the card limits and archive now explain themselves (this ADR's (a) and (c)).

**Recommendation (not decided):** do not build (e) now. If the need is "an agent's own notes that do not crowd the shared board", build step 1 later as its own ADR
with its threat-model entry; if the need is "my own view", step 2 is already there.

## Open questions (the proposed answer stands until the maintainer says otherwise)

1. Which Done cards does (a) archive first: the oldest by completion (the owner's rule, by task number) or those done for more than a number of days?
   Proposed: the owner's rule (oldest first), at the active limit only, never sooner.
2. Does the window show the archived count and the retention limit (5,000) on a board? Proposed: yes, one line in the board's header, in the words of (c).
3. The node's own board has no archive (500 Done kept, then trimmed). Should it get the shared board's rule? Proposed: no, its trim already does what (a) does there.

## Verification (when built)

- (c): a test per cause that `board.full` carries `limit`, `count` and `max` (mesh broker: shared; hub: legacy join; node: store cards and bytes; team and flow
  writers), the window's and the agent's words per `limit` in en and tr, `error-codes.md` and the locale lint; an older window still shows its general sentence.
- (a): the owner's test `caps_keep_referenced_archive_and_make_room_for_an_owner_create` plus the same for an agent's create (red on main: the agent is refused),
  a Done card that another card depends on is kept, and the 5,000 retention is unchanged.
- Both: `agora-protocol` golden fixtures if a parameter is a schema word, the web gate, the Docker visual regression for the board's refusal text.

## Consequences

- Nothing changes until the maintainer decides; this note is the audit. The measurement test is kept ignored in the tree
  (`crates/agora-protocol/tests/board_card_sizes.rs`) so the numbers can be repeated.
- If (c) and (a) are accepted: one schema step (additive parameters on an existing error), a hub change (the agent path archives like the owner's), words in both
  locales, and the spec lines corrected.
