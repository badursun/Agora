# Node, adapters and platform pile replay handoff

13 December 2026. This updates the [initial handoff](2026-12-13-pile-replay-node-state.md). The reference for the original hunks
and logs is `~/.cache/pile-handoff-2026-12-13/node/` on blackview. Reviewed output patches and the local test logs are in
`~/.cache/agt-patches-246/`. The shared checkout was left out of the replay.

## On main

| Finding | Commit | Verification |
| --- | --- | --- |
| F2743 | `9ff28ac89` | Tests-only failure on the base. The fix passed the regression for current, archived and task-linked history and 29 transcript tests. The full node suite passed 1,833 tests with 18 ignored. |
| F2708 | `d6089e616` | File visibility checks were extended to untracked links. The existing file tests passed. No independent finding test was run in this replay. |
| F2732 | `8c476db99` | Tests-only failure while the stop was still in progress. The test passed with the fix, including the resume window. |
| F2735 | `725fe9d70` | Tests-only failure at 99.6 percent. The test passed with the fix and still classified 100 percent as exhausted. |
| F2758 | `c6a147357` | Tests-only failure after a simulated apply completed. The test joined the update worker and checked the second request. All 48 updates tests passed with the fix. |
| F2728 | `d4c729cf2` | Tests-only failure when dropping a completed download from an earlier connection. The test passed with the fix. All 53 uplink tests passed. |

The combined full node run for F2708, F2732 and F2735 passed 1,835 tests with 18 ignored on a four-thread repeat. The first
full run had one failure in the existing resume process reconciliation test. That test passed three times on its own with
the same binary. Formatting, node Clippy for all targets and document checks passed for the delivered patches.

## Remaining findings: all closed (14 and 15 December)

Each was proved red alone on main (or dropped), fixed narrowly, gated and reviewed by agent-224 before it went in.

| Finding | Result | Where |
| --- | --- | --- |
| Sandbox x3 (forged Git folder, `runner/../`, program path that resolves to a root) | fixed | `d7fd96162` |
| F2755, F2756 device trust | fixed | `1d05ca54e`, `80157ef45` |
| F2759 stale link renewal | fixed (the held patch was not used) | `507084fb1` |
| F2766, F2767, F2768 Git | fixed | `5b6943ccc` |
| F2740 platform | fixed | `9dc2315d4` |
| F2729 uplink agreed capabilities | **dropped, no defect**: `on_welcome` already keeps only what both sides offered, and the held patch only added accessors for its own test. Taking the filter out of `on_welcome` turns two existing tests red (`a_gated_arm_goes_without_its_body_to_a_hub_that_did_not_agree`, `a_resumed_link_that_agreed_hears_the_last_typing_report_again`), so the caller's use of the agreed set is already guarded | none |
| F2737 ACP permission request | fixed. The held test was a false red (its line was exactly `MAX_LINE`, which the node accepts); the new test pads the smallest valid request to exactly `MAX_LINE` in four places and checks every emitted line (40, 8, 31 and 41 bytes over on main). Titles and the always label are cut at 4096 bytes; an always option whose id is longer is not offered, because the signed id is never cut | `69b61f6bd` |
| F2739 call queued when the node lets an adapter go | fixed: the check in `write_loop` ran only for calls with a policy check, so a `session/cancel` was written after the let-go and its caller got `Timeout`, not `Exited`. The held test hung for ever when it failed; it now collects both answers and ends the reader before asserting | `f60b06b0b` |
| F2738 shutdown behind a full event queue | fixed, not as the held patch did: `release()` makes the reader stop at the first event after the request, so an adapter that says one last thing before its reply is not heard out. `shutdown` now puts the queue in a discarding state (the reader goes on and drops events). Red on main: 5.000 s of a 5 s grace; red with `release()`; green with the discard | `f6e1b4ee5` |
| F2722 shared URL tool bridge (`mcpbridge.rs`) | fixed: a line cut inside a character, or not UTF-8, ended the bridge, and a long line went out as several messages. Red-first on a seam that holds main's own expression (5 of 7 cases wrong) | `125aefcfc` |

## Hunks without per-finding evidence

The unverified directory also holds changes for approvals, certificate scheduling, local control client, sign-in, team and
transfer, event buffering, flow checks, the holder, lease renewal, ledger (F2744), manifests, mesh notices, local board and
mesh server, adapter restart, quota row eviction, other transcript handling and usage files. They have no new per-finding
evidence from this replay. The remaining work is to identify the intended behavior, find the relevant regression and gate
each change independently before review.
