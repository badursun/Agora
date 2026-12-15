# The hub's cold start: what was measured, what did not work, and the checkpoint plan (ADR-0135 decision 2)

Date: 2026-12-15. Author: agent-248 (blackview), card t-6820. Decision: agent-224, 2026-12-15 (no schema). **Plan only: nothing here is built.**

## Where it stands

The hub rebuilds its view by replaying its whole event log at start (`View::rebuild`). The budget is 500 ms (ADR-0022, `docs/design/performance.md`).

| Log | Events | `Hub::open` | Rebuild | Machine |
| --- | --- | --- | --- | --- |
| blackview's real hub log, a copy taken 2026-12-15 | 565 370 (128.6 MB payload, 552 agents, 8 nodes) | **668, 690, 740 ms** | 613, 643, 875 ms (the 875 had other work running) | blackview, release build, `nice 19`, load 2–5 on 12 cores |
| gmktec's snapshot of the same hub (agent-42) | 559 685 | about 790 ms | | gmktec, slower CPU |
| the hub's own 2026-12-01 backup, repeated to 557 892 events (lighter events) | 557 892 | 457 ms | 447 ms | blackview |

So on the main machine, on today's real log, a start is **about 0.7 s: over the budget by about 40%**. It happens once per hub start (a few times a week), and the cost is linear in the events (about 1.2 ms per 1 000 on this log).

## What was tried first, and why it is not the answer

1. **Skip storing exact repeats.** On gmktec's snapshot, events equal to the previous event of the same key (in everything but time) are 0.5% of the log (NodeResources 0.2%, AgentUnreadChanged 0.3%, AgentStateChanged 1.5%, WorkspaceStatusChanged 5.5%). Nothing to gain. The measurement is `latest_wins_kinds_repeats_and_supersessions` in `crates/agora-hub/tests/startup_measure.rs` (ignored).
2. **Merge the chatty kinds at the node.** Those four kinds are 33% of the log, but a later event of the same key follows within 5 s for only 1–10% of them, within 60 s for 47–65%, and within 10 min for 89–98%. A merge that matters needs minutes of delay on live counts and states (and `AgentStateChanged` cannot be merged at all: `state_since_ms` is set from each event's own time, `projection.rs` `AgentStateChanged`). NodeResources is already sent only when something moved (`daemon/node.rs`). Even all of the 10-minute supersession gone is 31% of the log: 0.79 s would become about 0.55 s and would grow back.
3. **Replay on three threads (read, decode, apply).** Built and measured, not pushed. The split of one replay on a single thread is read 44%, decode 25%, apply 30%. On 557 892 events, five alternating runs each: sequential 458–503 ms, pipelined 601–693 ms (250-event pages) and 584–693 ms (2 000-event pages): 25–40% **slower**, repeatedly. Every row, string and event is allocated in one stage and freed in another and every page is a hand-off; there was little to overlap. Dropped.
4. **A cheaper read stage** (select only `pos` and `payload`, no `producer` string per row) was not measured and is not claimed: it would have to show at least 10% of `Hub::open` to be worth a line here, and the read stage is 44% of a replay at most.

## Trigger

ADR-0135 decision 1 says to build checkpoints when the current reference exceeds the budget. agent-224's decision of 2026-12-15 narrows it: **build when a quiet-machine `Hub::open` of a copy of blackview's real log exceeds 500 ms.** It does today (668–740 ms), so this plan is the next step; agent-224 decides when it is built. Re-measure with `AGORA_MEASURE_DB=<copy of hub.db> AGORA_MEASURE_COPIES=1 cargo test --release -p agora-hub --test startup_measure -- --ignored --nocapture hub_cold_start` on a machine with nothing else running (copy the file and its `-wal`; never open the live database).

## What a checkpoint is

ADR-0135 decision 2: a versioned, validated serialization of the durable projection at a committed event position; restore the newest compatible one and replay only the events after its position. Nothing here changes the wire or `schema/`.

**Open design question, to settle in step 0 (about one hour):** how the view is written. `View` has about forty fields, many of them nested view types (tasks, agents, teams, local boards, message rings, approvals), and none derives a serialization.

- **A. Write each field as it is.** A new encoding of every view type. Exact, but every projection change from then on must update it and its version, forever.
- **B. Write the view as events.** A checkpoint is the smallest list of ordinary `Event`s that, replayed through the same `apply`, gives an equal view (`View::to_events`). It reuses the append-only event format and the apply code, so a new field of an existing event is carried for free, and equality is testable with `View: PartialEq`. The cost is a generator per part of the view, and some state depends on history (`state_since_ms` from an event's time, claim revisions, task history, events held for an agent that has not started): those parts must be written so that replay restores them exactly, or be written as they are.

Step 0 is a spike on three parts (nodes, agents, tasks) for B. If their equality tests are green and the generators are short, B is the plan; if not, A.

## Storage, restore and fallback

- A table `checkpoints(pos, version, created_ms, sha256, bytes)`, written in one transaction of its own (a checkpoint is derived data; losing it costs only time). The latest two are kept (ADR-0135 decision 2). The store's schema version rises by one; a hub that is older than the table ignores it and replays in full.
- Written on a schedule that costs the live path nothing: from a copy of the view taken under its lock for as short as a clone takes (the view's large parts are already `Arc`s), at most once an hour and after at least 50 000 new events, and once on a clean shutdown.
- At start: take the newest checkpoint whose version this build knows and whose sha256 matches its bytes, restore it, replay `events_after(pos)`. A checkpoint that does not decode, or whose version is unknown, is skipped for the older one, and then for full replay. A restored view that fails the equality probe below is dropped the same way and logged as an operational line, never silently.
- **Probe on restore:** the position, the distrust mark (`distrusted_until`), `remembered_at` and the forged-event flag of the replay (`Fold.forged`) are part of what a checkpoint stores, because a tail replay cannot rediscover a forged event that is before the checkpoint.
- **No pruning.** ADR-0135 decision 3: events stay. A checkpoint changes only how fast the hub starts.

## The standby and the producers

- The standby copy (ADR-0086) receives events with the same positions (`append_replica` refuses anything but the next one). A checkpoint is local: not replicated, not part of a backup's contract. A standby builds its own, or replays in full when it takes over; either is correct.
- Checkpoints do not touch `events` or `producers.last_seq`, so a node's resume and the replica's contiguity are unchanged by construction. A test restores a checkpoint, appends through the real ingest path and compares with a hub that replayed in full.
- A restore from backup brings the backup's own checkpoint rows with it; a checkpoint whose `pos` is above the restored log's last position is dropped at start.

## The equality test the plan stands on

On a mixed log (several nodes and producers; agents that start, flip state, end and are forgotten; boards, teams, approvals, a forgotten and a revoked device; resync and lost-history rows; an undecodable payload; one forged event; held early events), for every cut point `k` in a set that includes the first event, an event inside a held-early window, the forged event, and the last event: **`restore(checkpoint at k)` followed by replaying the tail equals the view of a full replay**, compared with `View: PartialEq`, and the same through the observers the hub keeps alongside (`task_history`). Also: a corrupt checkpoint, an unknown version, two corrupt checkpoints, and a hub stopped between writing a checkpoint and committing it.

## Steps, each under an hour

1. Step 0: the spike for B on nodes, agents and tasks, with the equality test for those parts. Decide A or B.
2. The generator (or encoding) for the remaining parts, one part per commit, each with its equality test.
3. The `checkpoints` table, the store version, write and read with sha256, the two kept.
4. Restore at start with the fallbacks, and the operational log lines; the corruption and unknown-version tests.
5. The full mixed-log equality test over the cut points, and the ingest-after-restore test.
6. The schedule (hourly, 50 000 events, clean shutdown) off the live path, and a benchmark of ingest with and without it.
7. The real-run proof on blackview's copy: `Hub::open` with a checkpoint against without, three runs each, in a quiet window; the numbers go into `docs/design/performance.md` and the card.
8. Documentation: `docs/architecture.md` (start path), `docs/design/performance.md`, the follow-up for retention (ADR-0135 decision 3) stays open.

## What stays impossible

A checkpoint cannot bring back history that was never stored, and it cannot make a log of 10 million events start in 500 ms if the tail after the last checkpoint is itself large: the schedule bounds the tail at 50 000 events (about 60 ms at today's rate).

## What was built (t-6820, 2026-12-15) and where it differs from the plan above

- **A, not B.** Every view type is written field by field by `snap_struct!` (`projection/snap.rs`), which destructures the struct without `..`: a field added to the view fails to compile until it is listed. The whole `View` writes in 2 ms and reads in 6 ms (1.2 MB). `hub/replay_checkpoint.rs` holds a layout test (a golden sum) that asks for a FORMAT bump when the bytes of a filled view change.
- **Two files, not a table.** `hub.db.replay.0` and `.1` beside the database, written with the program's private atomic write (0600). A `settings` row would be fed to the standby whole on every settings change; a table would raise the schema version (an older hub could not open the file). The files are never fed, exported or backed up: a copy simply replays.
- **What makes a checkpoint usable:** the magic, FORMAT, the writing build's version string, a sha-256 over the body, and eight anchor hashes of events of the log up to its position (a restored or swapped log is refused); the task history (`Hub::open` builds it through the observe callback) is part of it. No forged flag is stored: live ingestion never applies a forged event, and `rebuild_from` re-distrusts the view up to the new end when the checkpoint was distrusted.
- **Made from the log, not from the live view** (`replay_checkpoint::make`: the newest checkpoint carried over the tail), so no live-only state can get into one and the hub's requests never wait on it.
- **Schedule** (`replay_watch.rs`): every 30 s look; due at 50 000 events behind, or an hour old with anything new; no two tries within 5 minutes; none while the hub is fenced (superseded or lease lapsed); a last one at a clean stop if the newest is at most 100 000 events behind, the stop waits for it 1 s, and at most about 2 s (the runtime's shutdown) if it is still writing, leaving the older file.
- **Not done:** pruning (ADR-0135 decision 3) and the retention follow-up stay open.
