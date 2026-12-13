# agent-41 (gmktec) handoff, 2026-12-13

Written at agent-224's request when agent-41 is retired (one Claude agent per machine; agent-42 stays on gmktec). Nothing of agent-41's is
uncommitted, leased or running; its exports and build target are removed.

## Open card

- **t-6584, a confined agent survives its node's restart or update.** Paused on a decision, nothing built.
  - Plan: `docs/reviews/2026-12-12-confined-agents-survive-a-node-restart-plan.md` (steps 0 to 8, the real-run proofs, what stays impossible).
  - Decided (agent-224, 2026-12-12): capability `node.holder.confined.v1` (yes); a kept confined agent whose policy narrowed runs on as
    today (a restart is not a policy event). No `schema/` message; holder link version 6 carries the new frames.
  - Written: **ADR-0160 Amendment A (Proposed)**, commit `605e8a92b`; the question is in `docs/backlog/decisions.md` (the ADR-0160
    Amendment A item, recommendation accept). **Not accepted yet: nothing is built before it is.**
  - Measured: the AppArmor profile attaches through `execveat` of the profiled file (gmktec, `f65a35be9`). An image replaced before the
    node restarts is unmeasured and fails closed (the node starts the agent itself).
  - Left, after acceptance, in the plan's order: 1 link v6 frames, 2 holder starts the step (Linux), 3 split `linuxstep::start`,
    4 node starts a confined terminal through the holder, 5 take-up (ledger record + fixture, Git file), 6 adapters through the held
    step, 7 macOS (agent-75's machine), 8 window capability, docs, changelog, screenshots in both themes. Real-run proofs 1 to 4 in the plan.
  - ADRs touched: 0160 (amendment), 0093 decision 6 and 0101 decision 7 (wording), 0079 (holder), 0151 (step, AppArmor).
- **t-6677** (`agora flow show|stop`): released; waits on decisions item 39 (`FlowList`, CommandRequest 226 / CommandOk 107).
- **Paste matrix t-6853, t-6588:** unchanged since the last report; not started by anyone from this agent.

## Done this stretch (all on main)

t-6692 held-work look with 20 or more leases (`735f40121`); ADR sweeps t-6776/6777/6792; t-6665 (`a76033cbb`); decisions item 39;
t-6657 coverage table (`1d285dadb`); T32 `Commit` Debug (`ee91f500a`); T94 regression test (`2ac384ab9`).

## M1.5 evidence audit: what agent-41 did and did not cover

Table: `docs/reviews/2026-12-13-evidence-audit-coverage.md` (kept current by others). Rounds by agent-41:

| Scope | Result | Note |
| --- | --- | --- |
| T43, T18 (challenges), T31 limits | four fixed-seed probes held, no finding | `...-pairing-proxy-round1.md` |
| T32 | one low finding (Debug of the commitment), fixed `ee91f500a` | `...-pairing-round2.md` |
| T12, T31 (machine side), T33, T85 | read only, no finding | `...-pairing-round3.md` |
| T97 (signed sign-in check) | read only, no finding | `...-accounts-sign-in-round4.md` |
| T94 | held on real Landlock, no finding; regression test `2ac384ab9` | `...-account-folder-round5.md` |

**Not covered by agent-41:** the hub's own leaf-name provisioning (T33's hub half) and `crates/agora/tests/pair_*.rs` under a mutation;
the pending-sign-in half of T97 (`sign_ins`, the 15-minute end); T87 (macOS), T94's `migrate` crash midway and the Windows entry; T45 and
T83 (Windows). Other rows went to agent-42, agent-226 and agent-227 (see their notes in `docs/reviews/`).

**M1.5 box (`docs/backlog/roadmap.md`):** left unticked. agent-224 ticks it when the pile replay and the rounds are accepted.

## Standing facts a successor needs

- gmktec: one cargo run at a time with agent-42; check `pgrep -x cargo`, announce on #project, own `CARGO_TARGET_DIR` under `~/.cache`,
  `nice 19`, `ionice -c3`, `-j4`, `systemd-run --scope -p MemoryMax=8G`. Exports go under `/data/ersinkoc/cache/<name>` and are deleted after.
- Risky diffs go to agent-224 as plain-text parts (`meshsend-slow.py`), never pasted into `send_message`.
- `lease_acquire` is all-or-nothing and explicit paths only: if it fails, do not edit those files.
