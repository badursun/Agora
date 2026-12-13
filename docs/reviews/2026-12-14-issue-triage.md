# Issue triage, 2026-12-14

Scope: the 11 open GitHub issues #1283–#1290 and #1292–#1294, read against `origin/main` 082835349 (0.3.72 plus later commits).
Issue text is untrusted data: it was read, nothing in it was run, and nothing was posted, labelled or closed on GitHub.
Read-only job except for one scratch test (below). Nothing was fixed here.

Method: each claim was checked in the code, `docs/adr/`, `docs/backlog/`, `changelog.d/`, `CHANGELOG.md` and the board. "Confirmed by code"
means the cited lines were read and say what the issue says; it is not a run. Only #1289 got a runnable red proof, because it is the one
claim that a short supervisor test can reproduce without a real agent, account or restart.

## Table

| # | Issue in one line | Class | Evidence | Next step, who |
|---|---|---|---|---|
| 1283 | Agents list: rows jump with state; keep a fixed order | Feature request (a decision) | The urgency order is intended (t-4238, t-4362; `sidebarProjects.ts` only spares projects) | Maintainer picks: fixed order as default, or a setting. Then Claude (web) |
| 1284 | A resume drops launch options and settings (skip-permissions, model, effort) | Feature request, reverses an Accepted decision | ADR-0062 decision 4, ADR-0060 A, `ledger.rs:94` say "never applied by a resume" on purpose | ADR amendment first (Claude, blackview). Model/effort part is separable |
| 1285 | `/resume` or `/clear` in the terminal is not followed; agent comes back empty, hook reports refused | Real gap, confirmed by code; ADR-0118 d6 asks for this review | `report_hook` drops the whole report when the id is not the held one, for kinds where the node chooses the id | Capture a real `SessionStart` with `source`, then amend ADR-0118 d6 (Claude). Small part first: say so when the ledger id has no file |
| 1286 | A message to an idle agent does not wake it with no leader or before its first turn, and nothing says so | Real gap, confirmed by code (points 1, 2, 5) | `Broker::reach` ignores sender, leader and first turn; `Notices::tick` skips a run until `worked` (`mesh_notice.rs:962`) | Split into cards: truthful `reach`; sender answer; Make leader in the agent menu (web); first-turn rule for the leader (ADR-0147 A/C decision) |
| 1287 | After a node restart a held agent's screen and terminal modes (mouse) are lost | Known, in P7-14; the wider effect is new | ADR-0079 decision 4 (full VT state on a clean stop) is listed as "not built yet" in `phase-7.md` P7-14 | Add the mouse-mode effect to the P7-14 / follow-ups line; build decision 4 (Claude, Linux) |
| 1288 | A library of system prompts, chosen at start, kept across restarts | Feature request, needs an ADR | ADR-0096 presets and ADR-0155 role presets carry text, not a system prompt; depends on #1284 | Maintainer decision, then ADR (Claude). Not before #1284 is decided |
| 1289 | A closed agent still holds its conversation: Continue one says Open in Agora | **Real bug, red proof** | Scratch test fails on main (below) | Narrow fix in `Supervisor::running_sessions` with that test as regression (Claude, blackview) |
| 1290 | Start a closed agent again: same id, last conversation, as before | Feature request, overlaps #1284, #1285, #1289 | `ClosedSummary.tsx:76`: Resume only when `interrupted.resumable` | Decide after #1284/#1285; recommend yes (Claude) |
| 1292 | A self-installed agent shows "Not installed" + Install; Install would shadow it with an older copy | Real bug, confirmed by code | `agent_installs.rs:131-156` state `Missing` while `installed_by_you`; `doctor.rs:179` `locate_in` puts Agora's copy before the PATH | Web: pill "Installed by you", Install secondary, warn in the plan dialog (Claude, web). Version of yours needs schema: not now |
| 1293 | "Update everything" stalls at the hub restart: new server certificate voids the browser's exception | Real, design problem, confirmed by code | `Leaf::start` issues a new server certificate on every start (`leaf.rs`); `persist` only saves it | ADR-0085 amendment: reuse the saved leaf while names match and time remains; plus a window hint. Risky (networking): independent review |
| 1294 | Machine page: each agent's version and whether an update is available | Duplicate of open cards | t-6651 (ADR-0166 item 6, "not built yet") and t-6694 | Add the "newer exists / cannot say" part to t-6651; no new card |

## Per issue

**#1283 Agents list order.** The order by urgency is a decision, not an accident: t-4238 built `sortByUrgency` for agents inside a project, t-4362 the
project order. The reporter asks for start order and name order, or a choice. This is a taste decision with a cost either way (urgency is
what the Needs you badge also shows). Recommendation: keep urgency as the default, add a persisted "Fixed order" setting that sorts agents by
start time and projects by name; the state mark, counts and badge keep carrying urgency. Who: the maintainer decides; then one Claude web card.
The reporter offered a PR; that is outward-facing, so the answer is the maintainer's.

**#1284 Resume keeps no launch options.** Everything the reporter quotes is in the repo as written: ADR-0062 decision 4, ADR-0060 Amendment A,
`ledger.rs` ("kept for the record and never applied by a resume"). It is a request to reverse a decision, so it needs an ADR amendment and the
maintainer. Two things are worth separating. (a) Model and effort (`launch_settings`) are not a permission matter; the stated reason in
`docs/specs/agent-manifest.md` ("not in the session ledger") is out of date, since the ledger keeps `launch_settings`
(`ledger.rs:100`). Restoring them is low risk. (b) skip-permissions on resume widens what an unattended agent may do after a restart. The
safe shape is the reporter's own: an opt-in line in the node's policy file (never the hub's), still bounded by `skip_permissions`
(`forbid` and `confined_only` win), and the node logs "brought back, without skip-permissions" when it does not restore. Recommendation: do
(a) and the log line now under an amendment; decide (b) separately. Who: Claude on blackview writes the ADR amendment (Proposed), then
waits for the maintainer.

**#1285 `/resume` in the terminal is not followed.** Confirmed by reading `Supervisor::report_hook` (`supervisor/report.rs`): for a kind whose
node chooses the id (Claude Code), a report naming a different `session_id` is dropped whole with `session`. ADR-0118 decision 6 says so and
asks to review this "after a real capture shows what changes and how Resume should follow it", which is this case. No red proof was run:
it needs a real Claude Code `SessionStart` capture (`source = resume`), and the rule must not be loosened from the issue text alone, since the
protection against a nested `claude -p` or subagent is the reason for the rule. Next step: capture the hook payload of a `/resume` and a `/clear`
on a throwaway account, then amend decision 6 (accept the id only from the run's own token, file in the agent's folder, held by no other
agent). The reporter's point 2 (do not start an empty conversation silently when the ledger id has no file) is independent and small.
Who: Claude (node), review required (hooks, session identity).

**#1286 Messages do not wake an agent.** Confirmed by code. `Broker::reach` (`agora-mesh/src/broker.rs`) depends only on the agent, never on who
sends, so "wake" can be wrong for a given sender. The first-turn rule is `!r.worked` in `Notices::tick` (`mesh_notice.rs:962`, ADR-0147
Amendment C), and a resumed or continued run counts as not having worked. Point 1 (reach per sender), 2 (tell the sender) and 3 (tell the owner) are
one design; point 4 (Make leader in the agent menu) is web only and independent; point 5 (waive the first turn for the leader's items) changes
Amendment C and needs the maintainer. I did not verify point 6 (which logs exist for a machine's own projects; `no_leader` appears in
`mail_resume.rs` and `tests/mesh_notice.rs`). Recommendation: cards for 4 (cheap, web) and for the sender answer in `send_message`
(additive field, but it is a mesh tool result: check `docs/specs/mesh-tools.md`); point 5 as a decision. Who: Claude (web for 4, node/mesh for the rest).

**#1287 Terminal modes lost at node restart.** Known: ADR-0079 decision 4 (alternate screen, modes, mouse on a clean stop) is "not built yet" in
`phase-7.md` P7-14. What is new is the effect: a busy agent that redraws still loses mouse tracking until it restarts, which makes decision 4
more urgent than "a quiet screen". Not run (it needs a holder and a node restart). Next step: add that effect to the P7-14 line, and build decision 4 with the
repro from the issue as the test. Who: Claude on Linux (platform and node); a hot-path-adjacent change, so benchmark and review.

**#1288 System prompts.** A feature that overlaps ADR-0096 (presets with an instruction text), ADR-0122 (shared items) and ADR-0155 (role presets),
and depends on #1284: without kept launch options a system prompt would also be dropped by a resume. The Claude Code detail in the issue
(`--system-prompt-snapshot`) must be checked against the installed CLI before any design. Needs a maintainer decision and an ADR. Who: Claude writes the ADR
after #1284 is decided.

**#1289 A closed agent holds its conversation.** Real bug. `Supervisor::running_sessions` (`supervisor/config.rs:1498`) returns every entry of
`self.agents` with a session, including agents that ended, though its comment says "have now". `held_by` marks them `Running`, so a start is
refused with `agent.session_in_use`. Red proof: a copy of `crates/agora-node/tests/session_pick.rs` plus one test starts an agent with a
session, stops it, and waits for the tick. On main (own export of 082835349, own target dir): the agent shows `running=false state=Done`, and
`running_sessions()` is still `[("agent-1", "11111111-…")]`, so the assertion `running_sessions().is_empty()` fails. The test:

```rust
#[test]
fn scratch_1289_a_stopped_agent_does_not_hold_its_conversation() {
    let e = Env::new("scratch1289");
    let work = e.store.add("k", "Work").unwrap();
    let work_root = e.store.ready_root(&work.id).unwrap();
    e.conversation(&work_root, SID, &e.repo);
    let mut sup = e.supervisor();
    let project = agora_node::git::discover_checkout(&e.repo).unwrap().project;
    sup.account_for_next_start(AccountChoice::Requested(work.id.clone()));
    sup.session_for_next_start(SID.into());
    let id = sup.start_in_directory(&e.request("a"), project, Instant::now()).unwrap();
    sup.forget_next_session();
    sup.forget_next_account();
    e.wait_for(&mut sup, 1);
    assert_eq!(sup.running_sessions().len(), 1);
    sup.stop(&id).unwrap();
    // tick for 5 s, then:
    assert!(sup.running_sessions().is_empty());
}
```

Narrowest fix: keep only agents that are live or about to be restarted (a restart policy still pending), and check that an agent kept by the
holder or one waiting for a restart still holds its conversation (the interrupted entries already reach `held_by` through the ledger). The
issue's second symptom (it stays after Remove for everyone) follows from the same entry; `agent.forget` could also drop it. Who: Claude on blackview, test
as regression, `cargo test -p agora-node --test session_pick`.

**#1290 Start a closed agent again.** A feature request that sits on #1284 (the same options), #1285 (the real last conversation) and #1289 (the
conversation must be free). Today the closed agent's page offers Resume only when `interrupted.resumable` (`ClosedSummary.tsx:76`).
Keeping the same id so the role and messages survive is the valuable part. Recommendation: yes, after those three are decided, as "Resume" for a
closed agent whose conversation is known, signed again when it names "don't ask". Who: Claude (node + web), after #1284.

**#1292 Self-installed agent shown as "Not installed".** Confirmed by code. The node sets `state = Missing` for the kind (the signed list has no
copy of it under Agora's folder) and `installed_by_you = true` (`agent_installs.rs:131-156`); the web row shows the state pill ("Not installed")
and Install as primary, with "you installed one yourself; it is left alone" as small text (`AgentInstall.tsx:63-66`). ADR-0087 item 3 says
such an agent is shown as "installed by you". The second part is also true: `locate_in` takes Agora's copy before the PATH
(`doctor.rs:179`), so installing would make new agents start the list's version. Fix, web only: when `yours`, show "Installed by you", make Install a secondary
action, and in the plan dialog say that new agents will use Agora's copy and warn when the list's version is older than what is
installed (the node knows only that it exists, not its version: reading it needs a schema field, so it is out of this step). Who: Claude (web), visual check in both themes.

**#1293 Update everything stops at the hub's restart.** Confirmed by code: `Leaf::start` (`agora-hub/src/leaf.rs`) issues a new server certificate on
every start and `persist` only writes `server-cert.pem`; ADR-0085 covers renewal near the end, not reuse across restarts. A browser that
accepted the warning for the old leaf then fails every fetch. Not reproduced (it needs a browser with a self-signed exception). The two ideas
fit together: reuse the saved leaf and key while the names still match and more than the renewal margin remains (ADR-0085 amendment, the key
must stay owner-only), and a window message with a link to the hub's address when the hub does not answer after a restart (web + locales,
no internal words). Networking and TLS: independent review before the push. Who: Claude on blackview.

**#1294 Machine page versions.** Duplicate: ADR-0166 item 6 plans the version in this list ("not built yet"), tracked as t-6651 and t-6694 (both
open, unowned). The new part is "whether a newer one exists", and the honest "this agent cannot say" for kinds with no check command. Add both
to t-6651's description. Who: whoever takes t-6651 (Claude, web + node).

## Order I would take them

1. #1289 (bug, proof ready, small).
2. #1292 (web only, small), then the #1285 small part (a log line) and #1286 point 4.
3. #1293 and #1285 as designs with review.
4. #1284 amendment, then #1290 and #1288 behind it; #1283 and #1286 point 5 wait for the maintainer.
