# Agents' own updaters from the window: the run on macOS (ADR-0166, t-6789)

Date: 2026-12-15

Machine: ersins-macbook-air, macOS 27.2.1 (arm64), Google Chrome (playwright-core), npm 11.21.1 on Node 24.13.0. A debug build of
`main` at 20877b59c (0.3.75), a throw-away hub and node (`scripts/browser-harness.mjs`), the owner's window in Machines › Mac.
The script is `scripts/e2e-agent-self-update.mjs`.

**Result: the plan, the signed run and the end in the window all behaved as the Linux review and the ADR say, for Claude Code and
Codex. Amendment A held: no "Check for update" is offered where there is no check, and a kind with no `[update]` is not listed.
No failure, so no new card.** Windows (the `.cmd` and `.exe` shims, the process-tree timeout) is not run; that is WHITE's step.

## How it was kept off this machine's own agents

This Mac runs real `claude`, `codex`, `agy` and `wstack` (the first is an npm install under nvm). None of them was run or updated.

- The two updaters were shell scripts named `claude` and `codex` in a folder of the run's own, first on `PATH` for the node: they print
  `claude --version` as `2.1.340 (Claude Code)` and `codex-cli 0.176.0`, and on `update` write the next version (2.1.341, 0.177.1) to
  a file beside them. Any other word ends with status 64.
- Before the Update button was pressed, the script read the plan and failed unless the Program line was the run's own script. The
  plan said `…/agt-shim-…/claude` and `…/codex` (not `~/.nvm/...`, not `~/.local/bin`).
- The hub, node and `AGORA_HOME` were the harness's own. The live node and its three agents were not touched.

## What ran

| Step | Result in the window |
| --- | --- |
| Machines › Mac, the list | "Update agents on this machine": Antigravity, Claude Code, Codex, WrongStack. A kind added with no `[update]` (`noupd`, a program on `PATH`) is **not listed** (Amendment A). |
| Claude Code, Codex, WrongStack's check | Antigravity, Claude Code and Codex say "Cannot check for updates" and have only **Update**; WrongStack, which declares a check, has **Check for update** and **Update**. |
| Claude Code, Update | Plan: program (the stand-in), `claude update`, version now 2.1.340. After the signature: the updater's lines, then "Updated Claude Code from 2.1.340 to 2.1.341." The stand-in was called once, with `update` only. |
| Codex, Update | Plan: `codex update`, version now 0.176.0. End: "Updated Codex from 0.176.0 to 0.177.1." |

The kept from → to shows in the end line, and the updater's own output is in the dialog under "What the updater says". The environment
the updater saw, and the refusals (a running agent, a program that moved, a kind that updates itself) are covered by the node's tests
(`crates/agora-node/tests/self_update.rs`) with the fake updater; this run did not repeat them.

## Not covered

- Real vendor updaters on the Mac: not run on purpose; they would change the programs the live agents here run. The Linux review ran
  the real ones in a jail.
- Antigravity and WrongStack were listed (their programs exist on this Mac) but not updated.
- npm 12's refusal at plan time (t-6307) needs an npm 12 install; this Mac has npm 11.
- Windows: see the card's step 2.
