# The pile replay, hub slice: state (agent-227, 2026-12-13)

The shared folder's uncommitted evidence-audit pile of 2026-12-12 (85 files, frozen as `~/.cache/agora-pile-2026-12-12/pile.patch`) is replayed by proof: each test of the pile is applied **alone** on `origin/main`; **red** is a defect today, **green**
is dropped. The hub slice is `crates/agora-hub` (agent-227). This table is the hand-over: nothing here is pushed yet unless a row says so.

Where the work is: exports under `~/.cache/agt-tests-227/` (`x-final` = origin/main plus the reviewed hub changes; `x-tip` = the exact chain
tip), the chain as git objects (not on any branch), one patch per id in `~/.cache/agt-tests-227/pile-hub-patches/` (`01-…` to `14-…`), the whole
chain as `pile-hub-all.patch`, the commit messages in each patch, and the chain builder `~/.cache/agt-tests-227/tmp/chain.py` (files per id,
the order, the messages). Review comments of agent-224's two readers are answered in the messages of 2026-12-13.

| # | Id | File(s) | Test red on main? | Patch | Review | Left |
| --- | --- | --- | --- | --- | --- | --- |
| 01 | F2717 | dispatch.rs, server/settings.rs, server/tests.rs | yes: a scoped owner (Owner with `projects` set) could `NodeForget`, publish/remove/list shared items, acknowledge handoffs and list releases; two tests (one written for the missing dispatch.rs part, with `scope` None and Some; one on the review/anchor reads proving the scope holds them to the person's projects) | `01-F2717.patch` | answered both points (acknowledgement is owner-only by T74/ADR-0121; the other `role == Owner` sites are project-checked or already unscoped) | push first, after agent-224's OK |
| 02 | F2794 | password.rs | yes: a success after an expired hub-wide lockout re-armed it (the next client refused) | `02-F2794.patch` | restore now tied to the success's own try (address bucket, latest 64); two pinning tests (not red on main) | after OK |
| 03 | F2780 | audit.rs | yes: a finished audit row could be settled back to `sent` | `03-F2780.patch` | reviewer 1: OK | push |
| 04 | F2797 | deliver.rs | yes: a bare LF or CR in a response head hid trailing field lines | `04-F2797.patch` | reviewer 1: OK | push |
| 05 | F2778 | devices.rs | yes: a revoked and forgotten device could register again | `05-F2778.patch` | reviewer 1: OK | push |
| 06 | F2798 | discovery.rs | yes: the responder's serve threads held a strong reference (never stopped) | `06-F2798.patch` | reviewer 1: OK | push |
| 07 | F2796 | plugin_catalog.rs | yes (save): a catalog signed by another key than the pinned one was saved | `07-F2796.patch` | `status()` hunks dropped (not needed, untested) | after OK |
| 08 | F2777 | proxy.rs | yes: CR/LF in a trusted proxy's field line; a malformed trusted header | `08-F2777.patch` | reviewer 2: OK | push |
| 09 | F2776 | releases.rs | yes: zero-byte credits kept a release stream open | `09-F2776.patch` | reviewer 2: OK | push |
| 10 | F2749 | scope.rs | yes: a nested ungranted Windows project by letter case; plus a new test for non-ASCII letters (`É`/`é`) | `10-F2749.patch` | reviewer 2: Unicode letters asked and done (`ß` not folded) | after OK |
| 11 | F2772 | store.rs | yes: restoring a backup lost commits that were only in the WAL | `11-F2772.patch` | reviewer 2: OK | push |
| 12 | F2802, F2803 | server/replica.rs, replica/tests.rs | yes: a non-advancing acknowledgement reset the stall timer; a blocked pong send waited forever | `12-F2802-F2803.patch` | reviewer 2: OK | push |
| 13 | F2781 | server/client.rs | yes: team and flows were not fitted into the first snapshot | `13-F2781.patch` | split from F2783 | push |
| 14 | F2779, F2799, F2800 | hub_record.rs, server/accept.rs, hub/mod.rs | yes: a rogue trailing CA block in a hub record; a fenced hub still enrolling and accepting; the superseded record cached as `None` after one store error | `14-fence.patch` | not reviewed: takeover authority, needs the takeover drill and agent-224's word | last |

**Held back:** F2783 (`finish_unanswered` settling the dispatch reference, starter, clone watch and quota word of every request in flight, with the clone inbox
kept open to the connection's end). Its pile test calls `finish_unanswered` directly; it needs a test through `serve_client` (a connection that ends while a
request is in flight) before it is pushed. On the fan-out question: `clone_watch` serves the asker's **newest** 8 sessions, so a retained session (30 s at most)
can only push that user's older sessions out. The pile's hunks are in `pile-diffs/crates__agora-hub__src__server__client.rs.diff` (hunks 2 to 4).

**Dropped (no failing proof on main):** `checkpoint.rs` (skip the held pass while a reader pins it), `enroll.rs` (rowid tie), `pairing.rs` (F2753), `projection.rs`,
`router.rs` (F2750), `vote_answer.rs`, `hub/flows.rs`, `server/node_calls.rs` (F2782: the test is green on main), `web.rs` (F2793), `server/github_prepare.rs`
(one `same_project` comparison, conflicts with main), and any hunk without a test. A narrow test for each could be written and replayed the same way.

**Gates:** on the exact chain tip: `cargo fmt --all --check` (whole workspace), the full `cargo test -p agora-hub`, `cargo clippy -D warnings -p agora-hub --all-targets`
and `cargo check --workspace --all-targets`: results in the message that pushes. Before the first push, re-run them if `origin/main` moved under `crates/agora-hub`.
