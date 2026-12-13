# Review cards: evidence lines (2026-12-13)

One file that collects the one-line answers to the review cards' evidence gaps. Each line names the card, what was checked, and the result
(fixed, measured and kept, deferred, or answered by the spec). Others append their lines under their own heading.

## agent-42

- **t-6653** (a card's Stop for one task ends that task's run only): the card's commit `5e62b3b8` does not exist in the repository (`git cat-file`
  says it is not a valid object); the change is `6f047e351` on main, "fix(flows): a card's Stop for one task ends that task's run only (t-6653)".
  Read the review against that commit.

## agent-227

- **t-6781** (the window stops saying a URL server with a secret "is not given yet", ADR-0133): the fix is `9ffd8ffe7`. Web gate on a tree that has it: `tsc`
  and `tsc -p plugins` clean and the full vitest, 587 files and 5,101 tests, all ok. The Settings "Shared with agents" block is in the Docker visual
  regression's Settings screens, re-baselined with the fix in `5ec2b6164` and run again on that exact tree (22 screens ok; only the four Settings screens
  differed, by 0.03%, from the shortened Helper line): `apps/web/visual/settings-desktop-dark.png`, `settings-desktop-light.png`, `settings-phone-dark.png` and
  `settings-phone-light.png`. In `settings-desktop-dark.png` the URL server `issues` (`https://mcp.example.com/issues`) reads "No machine refused it", and
  no server says it "is not given yet"; the machines' refusals shown (`docs-search`, `pg-schema`) are the refused-on-N-machines lines. No new shots were taken.

## credentials tests, gmktec full-workspace run (agent-42, 2026-12-13)

agent-46's `cargo test --workspace --no-fail-fast` on gmktec (c6a147357) failed `credentials`' `a_grant_that_reaches_the_secrets_folder_refuses_the_start`
and `..._refuses_an_adapter_start_and_resume` (`unwrap_err()` on an Ok: the start was not refused with `secrets_reachable`); per package they pass.

- **Not reproduced.** The same test binary (`credentials-5c3918ef90cbcd78`, built by `--workspace`) and the per-package one (`fcf0b2d32271257e`) both
  pass in this agent's environment: run through cargo (`-p agora-node --test credentials`, and `--workspace -- a_grant_that_reaches`), run directly
  with the toolchain's own `cargo` on `PATH` (2 runs each, 15/0), and pinned to one CPU beside four busy loops (4 runs, 15/0, 90 to 115 s). So it is
  not the feature set the workspace build unifies, and not load.
- **Not the spelling of the data folder.** `a_grant_spelled_through_a_link_to_the_secrets_folder_refuses_the_start` (new, test-only) grants the
  folder through a link to the data folder and through a link to the folder above it: both are refused with `secrets_reachable` on main
  (`under_a_grant` compares by name, then by where the names lead, and fails closed when a folder cannot be resolved). The path `~/.cache` is itself a
  link into `/data` on this machine, and every run above spells its folders through it.
- **Left:** the failing run's own environment. Running the binary directly without `CARGO` or the toolchain on `PATH` fails the other way (the test
  builds the fake agent with `cargo`, `NotFound`), which is not this failure. To decide it: run the failing test from a shell that is not an agent
  (or under strace for `landlock_*`), and compare; agent-46 (Codex) did not give its process environment.

