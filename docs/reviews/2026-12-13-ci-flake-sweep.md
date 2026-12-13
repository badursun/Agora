# CI flake sweep — one-shot checks, clocks and host names in tests (t-6640)

**Date:** 2026-12-13
**Author:** agent-226 (`blackview`)
**Baseline:** `origin/main` at `2d4c808de` (916 `.rs` files under `crates/`). Read only: nothing was run.
**Why:** the 0.3.70 release CI had three test-only reds (`report_peer.rs:348`, `held_work.rs:198`, `agent_install.rs`), each a one-shot check on a
busy runner or a fixture fixed to one OS. This is the sweep for the same three patterns, and the one thing next to them that the sweep
turned up.

## Method

- **A. A single non-blocking check used as an assertion** (`try_lock`, `try_recv`, `try_wait`, `try_read`, `try_write`, one poll):
  every `.try_*()` call in `crates/` (362), narrowed to test code (293: files under `tests/`, `tests.rs`, and the `#[cfg(test)]` module
  of a source file), then to the tests that also spawn a thread, task or process or `await` (114). Each hit that asserts something
  *arrived* or *ended* was read in its test. A `try_*` that asserts "nothing yet" can only pass too early, never fail on a slow
  machine, so it is not a hit; a `try_*` inside a loop that runs to a deadline is the fixed form; a `try_*` after a `join()`, or in a
  test with one thread, is deterministic. The same was done for `is_finished`, `try_next`, `try_iter` and `now_or_never`.
- **B. A TTL, expiry or deadline smaller than how far the test can move its clock** (and a hook set after its reader started): every
  clock-moving hook (`advance_clock_for_tests`, `test-clock`, `TestClock`, tick setters) was found; then, because the same failure comes
  from the wall clock, every `assert!(… elapsed … < N)` and every short `recv_timeout` that has to deliver, and every short fixed
  sleep followed by an assertion (91, of which about 60 are "nothing changed" waits).
- **C. A host key or name fixed to one OS or arch where the host's own is meant** (`linux-x86_64`, a target triple, `/bin/sh`, a binary
  path without `EXE_SUFFIX`, `sh -c`) in test code that is not behind `#[cfg(unix)]`, `cfg(target_os)`, a file-level gate or a runtime skip
  (190 literals): read against `.github/workflows/ci.yml`, which runs `cargo test --workspace` on ubuntu, macos and windows.

## Result

Few hits, all low or medium confidence. No product code is involved in any of them.

| # | Where | Pattern | Why | Confidence |
|---|---|---|---|---|
| 1 | `crates/agora-platform/tests/local_stream_wait.rs:49-52` (`a_full_stream_waits_the_whole_time_given_and_not_less`) | B (wall-clock upper bound) | A wait of 300 ms must end before `want + 500 ms`: a stall of the test thread of half a second, the size of the runner stalls this card started from, fails it. The half that matters (`took >= want`, "not less") cannot flake. | medium |
| 2 | `crates/agora-platform/tests/local_stream_wait.rs:34` and `:65` | B | `wait_writable(5 s)` and `wait_writable(MAX)` on an idle stream, then `elapsed() < 1 s`. The `true` they already assert proves it did not time out; the 1 s adds only a stall to fail on. | low |
| 3 | `crates/agora/tests/mesh_bridge.rs:361` | B | A call is answered "at once" with `call("echo", 2 s)`, then `elapsed() < 1 s`. A call that was left hanging would reach the 2 s timeout and fail `unavailable(&a)` already. | low |
| 4 | `crates/agora-platform/src/unix.rs:3121` | B | "A later write fails at once", `elapsed() < 500 ms`; the same test bounds its other waits at 5 s. | low |
| 5 | `crates/agora-platform/src/unix.rs:2876` (`try_wait_is_none_while_running_and_cwd_and_env_apply`) | A | `try_wait()` must be `None` straight after the spawn of `sh -c "…; sleep 0.3"`: if the test thread is stalled 300 ms between `spawn` and `try_wait`, the child has ended and it reads `Some`. The child should wait for the test (read from its terminal), not for a short sleep. | low |

**Windows-only hits not read here** (their files are `cfg(windows)`, so no Linux run covers them; for WHITE): `conpty.rs:2294`
and `:2311` (the same upper-bound shape as 1 to 4, 2 s and 1 s), `conpty.rs:1776`, `:1803` and `:2110` (`while …try_recv().is_ok() {}` drains,
which end at the first gap), `winhold.rs:582` (`held.try_wait().is_some()` straight after a hand-back), `winproc.rs:776`.

## What was checked and is fine (so nobody reads it twice)

- **A.** The 79 `try_wait` hits in test code (`crates/agora/tests/*`, the platform tests and the unit tests) are deadline loops (`ended`, `finish`, `while …is_none()` with
  an `Instant` bound), absence checks (`is_none()` after a signal), or follow `kill_process_tree`, which kills and **waits**
  (`agora-platform/src/lib.rs:3647-3658`), so `try_wait().is_some()` after it is not a race. `a_node_started_ignoring_hangups…`
  (`front_door.rs:1443`) asserts the node did **not** end. `tuicmd/tests.rs:4514/4531` read after `join()`. `pair_node.rs:542` reads after
  the machine thread was joined; `shown()` is a 20 s poll loop. `agora-adapters/src/host.rs:2934/2984/2987` read after `worker.join()`.
  `local_board.rs:3151` is one thread: its `try_lock().unwrap()` asserts the lock is not held *by this thread*. The `report_peer.rs`-shaped
  case (a single `try_lock` that another thread may be passing) has no second instance. `hub/server/tests.rs:5073/5123` call
  `post_for_node`, a plain function that does not spawn, so its answer is in the channel when it returns. Every `!is_finished()` asserts "has not ended".
- **B.** The only code that moves a clock is `held_watch` (`held_work.rs`, fixed in `ff42c20cc`: its lease TTL is 30 days and the tick is set before
  the node starts) and `stand_tests.rs`' `TestClock`, which moves only when slept on, so it cannot outrun a TTL. The other wall-clock
  bounds are 5 to 600 s against operations that take milliseconds (`ssh.rs`, `front_door.rs`, `orchestrate.rs`, …). The "short sleep, then
  assert" family is, in the positive direction, "wait until a longer timer passed" (`preview.rs:481`, `alacritty.rs:804` sleep 300 ms past a
  150 ms timeout): a stall only makes those safer. The rest assert that nothing changed.
- **C.** CI runs the whole workspace on ubuntu, macOS and Windows, so a literal that was wrong for a host fails there, and since 0.3.70 none
  does: the target triples and `linux-x86_64` keys in `update.rs`, `hubrestart.rs`, `projection.rs`, `ssh_install.rs`,
  `agent_packages.rs`, `registry_convert.rs` are fixture *data* (a node's reported target, a list's platform keys), not the host's; where
  the host's own is meant the tests ask for it (`update.rs:136` `triple_and_ext`, `agent_install.rs:2738` `platform_key()`). Files that
  write a script named `agora` or `agora-fake-agent` (`supervise.rs`, `hubrestart.rs`, `self_report.rs`, `node_start_step.rs`) are
  `cfg(unix)`. What CI does not run is **aarch64 Linux** and any host key a test reads from the environment; no hit depends on either.

## Steps (each under 1 h; tests only, no schema)

1. **This list.** Done (415e2a08c).
2. **Pattern A:** hit 5. Done: the child now waits for a newline the test writes (`read _`), not for `sleep 0.3`. Red shown first: the old
   child with a 500 ms stall injected between `spawn` and `try_wait` fails (`left: Some(ExitStatus { code: Some(0) … })`, `right: None`);
   the new child passes under the same stall.
3. **Pattern B:** hits 1 to 4. Done: the "ended late" bound of `local_stream_wait` is the wait plus 5 s (it kept `took >= want`, the half
   that matters); the two "returns at once" bounds that the return value already proves are gone; the `mesh_bridge` call has a 10 s
   timeout and a 5 s bound (a hang is still seen); `unix.rs`' later-write bound is 5 s. No stall can be injected into those without a
   hook in the product, so their red is not shown (the bounds were removed or widened, not replaced by new checks).
4. **Pattern C:** nothing to fix. The Windows-only hits above go to WHITE (a read, and a run of `agora-platform` on Windows).
