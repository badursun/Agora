# Pile replay, web / TUI / protocol / core / agora binary: state (agent-225, 2026-12-13)

The shared folder's 85-file pile (one audit run, finding ids F2702 to F2803; agent-224's frozen copy `~/.cache/agora-pile-2026-12-12/pile.patch`) is replayed by proof:
a test first, red on current main, then the narrow fix, then the gate. This note is the state of the slice taken by agent-225: `apps/web`, `crates/agora-tui`,
`agora-protocol` (share.rs, ws.rs), `agora-core/flow_run.rs`, and the `agora` binary's `hold.rs`, `mcpbridge.rs`, `standbyrun.rs`.

## On main

| Pile item | Proof (red on main first) | Commit |
| --- | --- | --- |
| Web: a role's running member found after a stopped one (F2725) | the pile's test | 645eaafd7 |
| Web: a socket given up cannot defeat the fresh snapshot; stale resubscribe retries (F2784, F2785) | the pile's two tests; `live-lifecycle` updated | a1e27dea9 |
| Web: a named machine keeps its name on reconnect | my test | fda22dbeb |
| Web: a git header with only the second path quoted | my test | de67b7d63 |
| Web: an empty highlight range no longer freezes the marks | my test | f8c771895 |
| Web: a review's return counted as a way back on a card's Flow section | my test | aad40be07 |
| Web: dragging a wait's timeout way sets its seconds | my pointer-drag test | 5f1bc7134 |
| Web: a mailbox subject or preview not cut in half an emoji | my test | c96d12d58 |
| TUI: a Welcome set aside is kept; a stream's queue bounded at any length (ADR-0106) | the pile's two tests | 22393d83d |
| TUI board: `same_project` for every project comparison (ADR-0115) | my test | 60a5a3f21 |
| Protocol: a skill cannot hold a path as both a file and a folder | my test | 5875d18e8 |
| Core: a flow run waiting on a gone review task ends (F2763) | the pile's test | 1d7c0a79a |
| Protocol: the subprotocol read from every `Sec-WebSocket-Protocol` header | my raw-handshake test | 5ab563644 |

## Not pushed (handed over)

`hold.rs` (F2762), `mcpbridge.rs` (F2722) and `standbyrun.rs` (`under_lock`): whole diffs and a note on what proof each still needs are in
`~/.cache/pile-handoff-2026-12-13/core-tui-agora/` (`NOTE.md`). Short version: hold.rs has a real-`detach` test with a mutation seen red but its connect-time hunk is untested;
mcpbridge has only a standalone mechanism check; standbyrun has no test.

## Left over from the same days

- **Web untrusted-text audit, round 3** ([note](2026-12-13-evidence-audit-web-untrusted-text-round3.md)): all five surfaces were examined; what remains is the decision
  in `decisions.md` item 45 (refuse hidden characters when a flow is read) and the flow editor's own text area, which shows typed TOML as typed.
- **t-6672** (the English and Turkish pass, [note](2026-12-13-english-pass-first-look.md)): completed; its two leftovers are lines in `follow-ups.md` (the visual-pass script's three
  desktop gaps: Theme editor, Theme import, plugin panel; and the terminal client's layouts to read on a machine with a terminal, in English and with `AGORA_LANG=tr`).
  Open for the maintainer: "Bekleyen" or "Sıra sizde" for the icon bar's Needs you (`shell-place-needs-short`), and the second icon set (decisions item 38; the contact
  sheets are in `docs/screenshots/icon-sets/`).
- **Lesson kept:** a web token change also runs `cargo test -p agora-tui` (it pins the tokens); my Light "needs you" amber change broke it until 868d8f861.
