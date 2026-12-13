# Pile replay, node / adapters / platform: state at hand-over (agent-226, 2026-12-13)

The shared folder's old uncommitted pile (50 finding ids F2702-F2803, frozen at `~/.cache/agora-pile-2026-12-12/pile.patch`, sha256 77a73700b8f1…)
replayed for **crates/agora-node, agora-adapters, agora-platform**: the pile's TEST hunks alone on origin/main; red = a real defect.
Nothing of this replay is pushed to `main`. Everything below is in `~/.cache/pile-handoff-2026-12-13/node/` (`README.md` there). Patches are
`git diff` against origin/main of 2026-12-13 (apply with `git apply --recount`); each holds the fix and its own test.

## Result of the tests alone on origin/main (agora-node lib)

14 red (real defects), 3 green (dropped: F2702, F2703, F2731). With all of the pile's fix hunks applied, 19 of the 20 runnable tests went green; the
exception is F2766 (below). Not runnable on main without the fix's API (compile errors): F2728, F2729 (uplink; green with the fix), and not run at
all: F2737-F2739 (adapters), F2740 (platform linux.rs).

## State per id

| Id | Red on main | Patch | Gate so far | Risk | What is left / what a reviewer must check |
| --- | --- | --- | --- | --- | --- |
| F2708 files.rs: `.env` accepted as an untracked file | yes | `01-F2708.patch` | module `files::` 93/0 | low (what a person sees in a diff list) | full node lib, clippy, fmt; check the window's words for the changed refusal |
| F2743 transcript: torn UTF-8 line breaks page history | yes | `02-F2743.patch` | `transcript::` 29/0 | low | full node lib gate |
| F2755 device_trust: a signed revoke leaves the owner mark | yes | `03-F2755.patch` | `device_trust::` 23/0 | **risky (auth)**, diff to the lead first | that the owner mark goes with the device as `untrust` does; node lib gate |
| F2756 device_trust: unreadable revocations file does not fail closed and is overwritten | yes | `04-F2756.patch` | `device_trust::` 23/0 | **risky (auth)** | confirm the node still starts and a restored file works again (the read is only on signing/endorsing paths); what the person sees on refusal; full gate |
| F2758 updates: a successful apply frees the busy slot | yes | `05-F2758.patch` | red on main (run A), green with the fix (run B); per-id run NOT repeated (the batch branch was empty) | medium (update path) | run `cargo test -p agora-node --lib updates::` with the patch |
| F2759 link_renewal: a stale renewal not aborted when the CA or node id changes | yes | `06-F2759.patch` | `link_renewal::` 40/0 | **risky (certificates)** | read the abort rule against ADR-0061; full gate |
| F2766 git.rs: promisor lazy fetch can run `uploadpack` | yes | `07-F2766.patch` | **still red with the fix** | **risky** | the fix sets `GIT_NO_LAZY_FETCH=1` in `plain_hardened`; by hand on git 2.53 that variable does stop the lazy fetch (`remote.origin.uploadpack` marker not made). So the test's `diff()` reaches git by a command that does not go through `plain_hardened` (or the repo config is read elsewhere): trace with `GIT_TRACE=1` which git ran, and set the variable there; also state the minimum git for `GIT_NO_LAZY_FETCH` (added in git 2.44-ish: verify) |
| F2767 git.rs: worktree symlink to an admin dir escapes (`links_free` `worktrees`, `remove_worktree` safe_dir) | yes | `08-F2767.patch` | `git::` 133/0 | **risky** | full gate |
| F2768 git.rs: `changed_paths` with `..` or symlink parents | yes | `09-F2768.patch` | `git::` 133/0 | **risky** | full gate |
| sandbox x3 (forged in-worktree git dir with symlinked objects; `runner/../` into the data dir; path-qualified program parent opens `/`) | yes (3 tests) | `unverified/crates__agora-node__src__sandbox.rs.{F,T}.patch` | tests red on main; with all fix hunks green; **not split per test** | **risky (confinement)** | split the six fix hunks per test (h0-h2 forged git dir, h3-h4 program folder, h5 runner dotdot), diff to the lead first |
| F2732 supervisor: `live()` false during lock-free stop/resume | yes | `unverified/*supervisor*` (adapter.rs, start.rs F; tests.rs T) | green with all fix hunks | medium | attribute hunks (F2731's test is green on main) |
| F2735 quota_routes: 99.6 % rounds to "exhausted" | yes | `unverified/*quota_routes*` | green with all fix hunks | low, but changes what a person sees | the pile fix also holds an unrelated untested change (make_room eviction): keep only `level_raw` and the `lvl` argument; check the rounding rule in the window |
| F2728, F2729 uplink / uplink_client | not runnable on main (need the fix's API) | `unverified/*uplink*` | green with the fix | risky (the link) | write a red test against the current API first |
| F2737 acp, F2738/F2739 adapters host.rs, F2740 platform linux.rs | not run | `unverified/` | none | medium | replay the tests on main first |
| Hunks WITHOUT any test in the pile: approvals, cert_renew, control/*, flow_checks, holder, lease_renewal, manifests, mesh_notice, supervisor/start (part), usage_files, ledger (F2744), event_buffer, quota_routes (eviction), transcript (rest), mesh_server/local_board+server (conflict) | n/a | `unverified/*.F.patch` | none | various | not to be pushed on trust: write the red test on main first; no red = drop (the lead's rule) |

## How the replay was done

`pile/` scripts are in `logs/`: `pile.patch` split per file into fix hunks (`*.F.patch`) and test hunks (`*.T.patch`) by whether a hunk adds a
`#[test]`; per-id patches by hunk index (`pick.py`) and per-test splitting (`splitT.py`); `mk.sh` makes a branch from the base commit with the
chosen patches; the focused run is `cargo test -p agora-node --lib -- <module>`. Run A / run B logs are in `logs/`. No full-crate gate, no
clippy and no per-id commits were done before the hand-over.

## Outcome, agent-227 (2026-12-13, later the same day)

Each of these was proved red alone on main, fixed narrowly, gated and reviewed by agent-224 before it went in.

| Id | Where it went |
| --- | --- |
| sandbox x3 (forged Git folder inside the worktree, `runner/../`, program path that resolves to a root) | `d7fd96162` (narrow fixes, not the six-hunk patch; the existing git test that expected the forged folder to pass `git_dirs` now expects the refusal) |
| F2755, F2756 device_trust | `1d05ca54e`; the revoke order (mark cleared first, so a retry still finds the device) `80157ef45`; the cost of F2756 and a malformed-rows note in `follow-ups.md` |
| F2766, F2767, F2768 git.rs | `5b6943ccc`. F2766's "still red with the fix" was a leftover marker file in the shared temp folder from an earlier red run; the test's marker now lives in the repo's own folder |
| F2728, F2729 uplink | **Dropped, already on main**: F2728 has a generation guard and a test of the same name; `on_welcome` already keeps only capabilities both sides offered (F2729's change was two accessors) |
| F2740 platform linux.rs | `9dc2315d4` |
| F2762 hold.rs | `da9a2bd76` (a list of departed nodes; the pile's extra `node_may_read` change was left out, it has no test) |
| standbyrun `under_lock` | **Waits for the takeover drill** (agent-224): the diff is kept in `~/.cache/agt-tests-227/x-sbr`; the question the drill answers is in the drill plan, check 6 |

