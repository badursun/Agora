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

## Remaining findings

| Finding | State | Evidence still needed |
| --- | --- | --- |
| F2729 | Patch prepared and held. The 53 uplink tests passed with it. Its new test uses accessors introduced by the patch. | An independent red test or a mutation proof of the caller's use of the agreed capabilities. |
| F2767 | The Git worktree metadata change was reviewed statically. No patch from this replay was put forward. | Independent evidence and a review that the metadata restore remains confined to the verified folder during the operation. |
| F2768 | The Git file listing and classification change was reviewed statically. No patch from this replay was put forward. | Independent evidence for the claimed containment behavior. Check ordinary listing and measure the cost of the new folder opens. |
| F2759 | Defensive patch prepared and held. The 39 existing link renewal tests passed. Agent-42 took the next review. | Separate evidence for the stale renewal behavior. Existing renewal tests alone do not establish this finding. |
| Sandbox, Git metadata confinement | Hunk and prior batch evidence in the initial handoff. This replay did not isolate the finding or run its test. | A separately reviewed fix and per-finding evidence. |
| Sandbox, runner path validation | Hunk and prior batch evidence in the initial handoff. This replay did not isolate the finding or run its test. | A separately reviewed fix and per-finding evidence. |
| Sandbox, program folder confinement | Hunk and prior batch evidence in the initial handoff. This replay did not isolate the finding or run its test. | A separately reviewed fix and per-finding evidence. |
| F2755 | Device trust revocation patch and prior module result in the initial handoff. Outside this replay's assignment after reallocation. | Individual review and verification of the signed revocation behavior. |
| F2756 | Device trust storage patch and prior module result in the initial handoff. Outside this replay's assignment after reallocation. | Individual review and verification of the fail-closed and recovery behavior. |
| F2766 | The prior handoff says the regression remained red with the candidate Git change. No further reproduction was run here. | A reviewed fix with evidence that the operation remains offline and legitimate Git reads still work. |
| F2737 | Static review only. The ACP patch handles both display labels and identifiers. | Evidence for the output bound and for correct selection identity after applying it. |
| F2738 | Static review only. The adapter shutdown queue change is separate from F2739. | A targeted shutdown test and review of the event delivery contract during shutdown. |
| F2739 | Static review only. The handoff includes a test for a queued call and a call already being written. | An independent before-and-after run and the adapter crate gate. |
| F2740 | Static review only. The Linux folder-boundary patch is in the initial handoff. | Per-finding proof and a Linux platform check that ordinary grants still work. |

The initial handoff records F2702, F2703 and F2731 as green on the base. No patches were carried for them here.

## Hunks without per-finding evidence

The unverified directory also holds changes for approvals, certificate scheduling, local control client, sign-in, team and
transfer, event buffering, flow checks, the holder, lease renewal, ledger (F2744), manifests, mesh notices, local board and
mesh server, adapter restart, quota row eviction, other transcript handling and usage files. They have no new per-finding
evidence from this replay. The remaining work is to identify the intended behavior, find the relevant regression and gate
each change independently before review.
