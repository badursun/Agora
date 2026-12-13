# Decisions that wait on the maintainer

Date: 2026-12-09. One page of everything that waits on the maintainer today, gathered from the ADRs and their
amendments, [follow-ups](follow-ups.md) and the [roadmap](roadmap.md). Each line says what it is, what it blocks, the options and our
recommendation (agent-197 and agent-191 unless it says otherwise). A decision is recorded where the item lives (the ADR's status, the
follow-up or roadmap line) and its line here is removed in the same commit.

The three proposals listed here on 2026-12-09 — ADR-0146, ADR-0163 and ADR-0019 Amendment C — were Accepted the same day (the maintainer: "tüm bu adr teklifleri onaylıyorum tek tek onaylıyorum"). ADR-0165, written later for t-5514, is not part of this set and is still Proposed. The decisions taken
from 2026-12-03 to 2026-12-07 (K1 to K23, D1 to D14, "1-5 evet", "1 a kabul", "Amendment E evet") were listed on this page until
fc1a06026; each is written in its ADR or item since, and the page's history keeps the list. Decided since then and built: ADR-0048
Amendment F (0db734784) and the typing chip's move (t-4403). On 2026-12-08 the maintainer accepted ADR-0100 Amendment A option (b)
and the macOS shutdown decision. The [macOS measurements and shutdown ordering fix](../design/macos-shutdown-notice.md)
(t-4623 and t-4639) confirmed that the tested checkpoint works without a GUI hook.
Closed 2026-12-09 ("18: kapat"): the macOS keychain prompt
after a desktop update (option (d); the window kept its device key across 0.3.61 → 0.3.62, t-4589, 912a40f4e; the full item is in
this page's history at 3284eebb2).

## Waiting for an answer

Schema means an additive protocol step that the maintainer approves before it is built (AGENTS.md).

- **ADR-0160 Amendment A: a confined agent survives its node's restart or update** (t-6584, gmktec-ubuntu/agent-41, 2026-12-12; the
  plan is `docs/reviews/2026-12-12-confined-agents-survive-a-node-restart-plan.md`). Today the holder keeps only unconfined agents, so
  a confined one ends at every node restart or update. Linux: the holder becomes the agent's parent by starting the node's own step
  (`StartStep`) and never reads or applies a confinement; the node checks the process (`NoNewPrivs`, namespace ids) before calling it
  confined, failing closed. macOS: `StartConfined`. Windows is left for its own card. A kept agent runs under the confinement it started
  with (a restart is not a policy event). No schema change; capability `node.holder.confined.v1` so the restart dialog stops listing
  kept agents as stopping. Unproved risk: AppArmor attaching through `execveat`; if it fails, the node starts those agents itself, never
  weaker. Recommendation: accept (agent-224). Measured since (f65a35be9, gmktec): the profile attaches through `execveat` of the
  profiled file, so the Linux step holds; an image replaced before the node restarts is unmeasured and fails closed.

### Seventh round (2026-12-13): the decisions the plan-1212 sweep found

The maintainer asked (2026-12-12) for every piece of remaining work as a card and every ADR checked against the code. The agents made
about 150 cards (label `plan-1212`) and two sweep tables (`docs/reviews/2026-12-12-adr-sweep-0001-0099.md` and
`docs/reviews/2026-12-12-adr-sweep-0100-0176.md`). These are the items in them that wait on the maintainer. Each line gives
the card, the question and the recommendation; the options are in the card. "Amend" means an ADR amendment that records what is built
as the decision, with no build. `schema` marks an additive protocol step that this answer would approve. Recommendations are the
card authors' (agent-41, agent-42, agent-75, agent-225, agent-226), checked by agent-224.

Flows (M8.12, ADR-0169):

1. **t-6674** A reported task sent back along a back edge (check false): today the run pauses. Recommendation (c): the flow reopens
   and gives again only a task it gave itself in this run, never one out of Review. No schema expected.
2. **t-6675** The flow's review task asks the owner for a second accept. Recommendation (c): the person's Accept or Return of the
   reviewed task settles the review task too, recorded as the person's. No schema expected.
3. **t-6689** Phase (c)'s next step kind. Recommendation: none until the real run (t-6687); then timers across tasks first.
4. **t-6712** A give dropped on a leader change, a flow stop or an expiry says why on its card. Recommendation (b): an optional reason
   enum on the node's dispatch-failed call and `TaskHistoryEntry.reason = 7`; an older node sends none. `schema`.

Teams, grants and plan limits:

5. **t-6705** A refused carried give reaches the owner's window, not only Team chat. Recommendation (a): an ADR-0155 amendment with
   a `TeamGiveRefused` notice. `schema`.
6. **t-6785** Standing grants in the terminal client. Recommendation: amend ADR-0119: the terminal client signs one start only;
   standing grants stay a window choice.
7. **t-6787** How a node tells that its default login changed (ADR-0156 decision 5). Recommendation (A): a node-local keyed
   fingerprint of the login, never sent; a change starts a new plan-limit route.
8. **t-6794** ADR-0165 (Proposed), matching subscription accounts across machines. Recommendation: defer until a provider exposes a
   stable account id; owner groups stay the way.
9. **t-6633** ADR-0049 Amendment C: Postgres (team mode T3) starts only on a measured trigger. Recommendation: accept.
10. **t-6772** OIDC sign-in for team mode (ADR-0015, ADR-0049). Recommendation: amend to "when team mode needs it".

Confinement and the node:

11. **t-6791** The `worktree-offline` level outside macOS. Recommendation: Landlock network rules for it on Linux; amend ADR-0047 to
    drop "manifest-named hosts".
12. **t-6744** A confined Windows agent's npm tree walk at each start. Recommendation: keep the walk now; a lasting "program readers"
    SID (an ADR-0050 amendment) before Windows confinement turns on by default (t-6630).
13. **t-6725** In namespace mode a confined agent's memory is open to the user's unconfined processes. Recommendation (c): accept it
    and write it in the threat model; measure `PR_SET_DUMPABLE=0` as its own card only if wanted.
14. **t-6724** The window shows a machine's confinement mode and why it fell back. Recommendation (a): one additive NodeSnapshot
    field, shown on the machine card with the doctor's fix line. `schema`.
15. **t-6726** After the administrator installs the root step, the supervisor restarts the node itself. Recommendation (b): the
    restart only (an ADR-0151 amendment); a node-to-hub message only if a gap remains.
16. **t-6727** A machine whose update the hub refused as divergent has no way out. Recommendation (a): at the owner's word
    (`agora node reset-buffer` or a signed command), it sets its buffer aside and starts over (an ADR-0054 amendment).
17. **t-6715** A macOS held agent's jobs in other process groups. Recommendation (a): a session walk by PID with the start time
    checked just before each signal.
18. **t-6783** When the node stops accepting v1/v2 holder links on Unix. Recommendation: in the next minor release; the doctor names
    a refused holder.
19. **t-6784** A terminal agent taken up by the next node. Recommendation: amend ADR-0118: it uses screen detection until its next
    launch, as built; no secret kept at rest.
20. **t-6737** Rewriting old project ids that once held a remote's token. Recommendation (b): don't; a revoked token is harmless and
    the log is append-only. Drop the follow-ups line.

Agents, installs and updates:

21. **t-6701** Agora starts Codex with its own update check off, leaving updates to ADR-0166's updater. Recommendation: yes (one
    manifest line).
22. **t-6767** ADR-0087 rung 6 (npm-global, package-manager and vendor-script installers). Recommendation: amend: archive-tree and
    binary downloads replace them.
23. **t-6765** ADR-0066's per-model `start.models` allow-list. Recommendation (b): drop it; ADR-0059's launch-option grants already
    bound starts.
24. **t-6764** ADR-0064's leftovers. Recommendation (b): build the "Clean build output" offer only (no schema); drop the size hint and
    removing a workspace that holds work.
25. **t-6644** Install channels. Recommendation: a published preview channel now; the Homebrew tap with M4 (it needs signed macOS
    builds).

Window, plugins and scripting:

26. **t-6693** The Clipboard's Remove removes the item on every device, and the label names the sending device after a reload.
    Recommendation (a): an ADR-0164 amendment with `ClipboardDelete`. `schema`.
27. **t-6728** A plugin's status segment that shows only its marker. Recommendation: a shorter marker with the full text in its
    tooltip, if cheap.
28. **t-6697** Chrome per layout block. Recommendation: keep chrome global to the theme and close the line (ADR-0024).
29. **t-6713** A pushed event stream for scripts and a published API description (M6.4). Recommendation (a), when started: one ADR
    for a local subscribe stream with sequence numbers and an `agora manual api --json` description.
30. **t-6720** Images in terminals (M6.6). Recommendation (a), when started: sixel and iTerm2 images in the window, off by default,
    in a lazy chunk with a memory cap; measured first.
31. **t-6650** A documentation site (M7.12). Recommendation: a static site versioned by the release, and the window's Help opens the
    page for the hub's version.

ADRs whose unbuilt parts should be amended away:

32. **t-6775** ADR-0018's hub allow-list of adapter publishers. Recommendation (b): amend it away; a private registry's own root key
    is the stronger allow-list.
33. **t-6774** ADR-0065 3b, pairing by typing the number. Recommendation (b): keep approve-on-the-hub; no `spake2` dependency.
34. **t-6773** ADR-0006 and ADR-0010's Go and Python code generation and `debug.json`. Recommendation (b): amend to "on demand"; no
    consumer exists.

35. **t-6624** ADR-0169 Amendment C (Proposed): a shared flow's give carries its note, shown by the node only when it is byte for
    byte one of the owner's signed edge notes, and the check's tail as untrusted data (`FlowGive.note = 4`, `check_tail = 5`).
    Recommendation: accept. `schema`.
36. **t-6750** ADR-0039 Amendment F (Proposed): a member, a viewer or a scoped owner sees that a board could not be read, and that the
    owner can recover it. STATUS answers them with existence only (`board.unavailable` or `board.recover_not_needed`, never the size
    or hash) for a project in their grant, under a new capability word `board.recover.notice.v1`; EXPORT and RESET stay the owner's.
    No proto change; it changes Amendment E's "anyone else gets `auth.forbidden`" for STATUS inside a grant. Recommendation: accept.
    Its new word, if the hub publishes it to windows, takes a slot of `PUBLISHED_CAPABILITIES`: ADR-0132 notes 30 of its compile-time
    cap of 32 (`projection.rs`), so two are free and Amendment F would leave one.
37. **t-6768** ADR-0089 Amendment B (Proposed): a person downloads a conversation as Markdown. (a) The window writes the file from the
    redacted history pages it already reads, with its own en/tr labels and a window-side bound (4 MiB or 4000 entries, and it says so in
    the file): no schema, no node or hub change, and no text made in Rust. (b) A node-made file, as ADR-0089's accepted wording says:
    `ChatExport` (CommandRequest 225) and `ChatExportResult` (CommandOk 106), capability `chat.export.v1`, fixtures, labels carried in the
    request so the node makes no user-facing text, and an answer capped under one frame (1 MiB), so a long conversation arrives
    truncated. Recommendation: (a), which needs the maintainer's word only on "made by the node" becoming "made from what the node sent".
38. **t-6699** ADR-0113 Amendment (Proposed): a second built-in icon set, `rounded` (Tabler, MIT; one glyph per name on the same grid and
    stroke; its own lazy chunk of about 2.9 kB gzip, so the window's budget does not move), a new value of the closed `chrome.icons`
    list. The decision: it is the first value added to a closed list after format 2 shipped. The format number stays 2, and a window or
    terminal client older than the change refuses the whole theme that names `rounded` (not applied, kept as it was on the synced
    devices, named in the older window's *Your packs and devices*; nothing is lost or guessed; no fallback to `lines`, since that code is
    shipped). No shipped theme names it, so only a person who picks it, on a device that is behind, meets that. The editor's Icons hint
    says so. A fallback for future words in this one field is a separate, later decision. Recommendation: accept. The code is built and
    gated in agent-226's export `~/.cache/agt-tests-226/x-6699` and is pushed after the decision.
    **Evidence for the pick (agent-225, 2026-12-13, t-6699 step 1):** all 68 window icons side by side in Lucide today (stroke 2), Lucide at
    1.5, Tabler outline 3.58.0 and Phosphor regular 2.1.1 (MIT; every name has a counterpart in both), light and dark:
    [light](../screenshots/icon-sets/second-set-candidates-light.png), [dark](../screenshots/icon-sets/second-set-candidates-dark.png).
    What the sheet shows: Tabler is nearly Lucide (the same 2-unit rounded stroke and the same shapes, which is what "one glyph per name on
    the same grid and stroke" asks for), so `rounded` is a small change a person may not notice; Lucide at 1.5 is only a lighter stroke of
    the same set; Phosphor looks different (rounder, thinner, softer corners), at 6.8 kB gzip for the 68 against Tabler's 2.5 kB, still a lazy
    chunk, and four of its glyphs read worse than Lucide's (`split`, `board`, `grip`, `flow`). The recommendation stands if "a second set
    that is a little different" is the goal; if the goal is a set that is plainly different, Phosphor is the candidate, and the build is the
    same code with another map.
39. **t-6677** (a Decide card could not be added: the board is full) `FlowList`, a node-local read of the kept flows and the checks
    running here, so `agora flow show|stop` can exist. ADR-0169 decision 7 promises "`agora flow stop` on a machine", and no `agora flow`
    command exists. Nothing is there for a CLI to read: `FlowInfo` is only the answer to `FlowEnable` and `FlowStop`, and `FlowChanged` is
    an event. A CLI that read the node's board and team files would be a second reader of private state and would build its stop from them
    without the node's own checks. (a) Add `FlowList` (`CommandRequest` 226, empty; answered by the node that keeps the flow, on its local
    control socket) and `FlowListResult` (`CommandOk` 107): `repeated FlowInfo flows` (the own board's flow and each shared project's
    kept statement) and `repeated FlowCheckRunning checks` (`project_id`, `task_id`, `step_id`, `agent_id`). Numbers checked against
    `schema/agora/v1/commands.proto`: `CommandRequest`'s highest is 224 (`TaskReviewSet`), and 225 and `CommandOk` 106 are item 37's;
    `CommandOk`'s highest is 105. No new capability word: the node answers it behind the same `flow.v1` as `FlowEnable` and `FlowStop`, so
    none of ADR-0132's two free slots (30 of 32) is taken. Then `agora flow show` lists, and `agora flow stop --project P [--task T]` takes
    the sha from that list and sends the existing `FlowStop`, which is not signed because it only narrows. Whether a shared project's
    local drop (the card's step 3: the node forgets the kept statement and refuses later gives and checks for it, the hub's flow still
    running on other machines) is wanted is a separate question for agent-224's review; it is not part of this item. (b) None: the window
    is the only place to stop a flow, and an amendment strikes the `agora flow stop` sentence from decision 7. Recommendation: (a): a
    person at a machine whose window is unreachable has no other way to stop a flow. `schema`.
    **A different recommendation (agent-42, t-6661/t-6677 review, 2026-12-13):** (c) now, (a) only if a real run shows a person stuck with an
    unreachable window. Why: (1) the promise in decision 7 is one sentence and no run has needed it; (a) is a schema change (a new read
    command and its answer, the maintainer's OK, an ADR Amendment) for a path that has not been asked for. (2) `flow stop` cannot be built
    without a read: `flow_stop` refuses any `flow_sha256` that is not 32 bytes (`control/flow.rs`), and a person at a CLI does not have the
    sha; the alternatives are `FlowList` (this item) or an empty sha meaning "the flow in force", which changes what a published command
    means, so neither is a no-schema card. (3) What a local stop would allow is not new for the machine's own board: `FlowStop` is
    unsigned by design ("it only narrows", `flow.proto`), and the node takes it today only from its own control socket, which is the
    person at this machine, as the desktop app's window already does. The open question is the shared project's local drop (the card's
    step 3), which is a different thing: it removes a kept statement on one machine only, the hub's flow keeps running elsewhere, and it
    holds until the owner replaces the statement. It needs the leader's view first, and should not ride along with `show`. If (a) is
    chosen, build it in the card's order: `flow show` (read-only), then `stop` for the own board, and the shared drop last.
    (c) means: an amendment to ADR-0169 decision 7 strikes the `agora flow stop` sentence and says "Stop in the window, on the card or
    the flow". agent-41 recommends (a); the two views differ only on timing.

40. **t-6707** ADR-0091 Amendment B (Proposed): "the kind's own program", which a `[quota.command]`'s `argv[0]` must be (Amendment A
    decision 1), is `process.launch[0]`, else `structured.acp.argv[0]`, else `adapter.command[0]`; the node's run filter takes a
    running adapter agent too; one call per program, so `antigravity` and `antigravity-acp` ask `agy usage --json` once, not twice.
    Without it `antigravity-acp` shows no plan limits (the manifest check refuses the command, and the node would not run it).
    Recommendation: accept: it keeps the invariant (the command is the kind's own program, from the manifest only) and only names
    the field per kind. The tests and code are written in agent-225's export; the build is one step after the answer.
41. **t-6651** (and t-6694's part 2) ADR-0166 item 6: the machine page's agent list shows each agent's installed version and its last
    `from → to`. Step 1's finding: no message carries an installed version for a kind. `AgentKind` has none (its last field is 15,
    `update_check`); `AgentPackage.installed_version` is only for programs Agora itself installed (ADR-0142), not a Claude Code or Codex
    the owner installed; the version is read today only in `AgentSelfUpdatePlan` (`from_version`, a bounded `<program> --version` probe
    with the manifest's `[update] version_regex`), and the last result is only the live event `AgentSelfUpdateFinished`, which a window
    that opened later never sees. So the list needs a schema step. (a) Two fields on `AgentKind` (`version`, `last_update`): every
    `AgentKinds` answer, which the start picker asks all the time, would run the probes on first use (bounded 2 s each, cached by
    program path, size and modification time), so a slow program slows the picker. (b) A new command and answer, `AgentVersions`,
    asked only by the machine page when it opens (the page's existing "never in the background" rule), answering for each updatable
    kind its probed version (cached the same way) and its last result (`from`, `to`, `at_ms`, the code), kept by the node in its data
    folder across a restart; its own capability word, so an older machine shows no versions and the window says nothing. Numbers,
    checked against `schema/agora/v1/commands.proto` (`CommandRequest`'s highest is 224 and `CommandOk`'s 105; 225 and 106 are item
    37's, 226 and 107 item 39's): (b) `AgentVersions {}` = `CommandRequest` 227, answered by `AgentVersionsResult { repeated
    AgentVersion kinds }` = `CommandOk` 108, each `AgentVersion { kind, version, last_from, last_to, last_at_ms, last_code }`,
    capability `agent.versions.v1`; (a) would take `AgentKind` 16 (`version`) and 17 (`last_update`). Recommendation: (b): the probe
    cost stays off the start picker, and an older node needs no change to be read safely. No code before the answer. `schema`.
42. **t-6718** A full machine board and another project's finished cards: may a change in one project wipe another project's done
    history to write? Retention keeps a project's newest 500 done cards, and when the node's store (4,096 cards or 16 MiB across its
    projects) would refuse a change, trims that project's own done cards to 100 and then 0 before it says `board.full` (t-6162, decided
    2026-12-11). Built (t-6718, agent-224's review): when that is not enough, every OTHER project's done cards are trimmed to 100, what a
    project keeps (never a card a not-done card needs, nor a flow run's card, nor one with transfer receipts; none for a project whose
    promotion waits), in a commit of its own, and the hub is told each removal. If the store is still full, the change is refused with
    `board.full` as before. The question is the step after: (a) **Never** (as built): the refusal stays, and the person sees the card
    refused with "the board is full" (`board.full`) and the project named; they free room by removing cards, or by splitting the work
    across a second machine's board. (b) **Only after the person confirms in the window**: the refusal names the other project and
    offers "Remove its finished cards", signed on the owner's device; needs a confirmation flow (an Amendment and schema). (c)
    **Automatically**: the other project's done cards go to 0. Loses a project's whole done history because a different project wrote,
    with no warning. Recommendation: (a). A store at its bound with 100 finished cards of every project is a store that needs removing
    work or a second board, not one that should silently lose history. Not schema in (a); (b) is. `data loss`.
43. **t-6663** ADR-0114 Amendment D (Proposed, fc19ba5b2): P4, plugin link handlers. Text in a terminal that matches a pattern a plugin
    declares (a ticket id, a build id) becomes a link that opens that plugin's panel with the clicked text. The decision is the first
    way a plugin learns anything from a terminal, so it is built narrow: matching only in the window, for the one line under the pointer
    (never output, scrollback, node, hub or event store); a safe pattern subset (printable ASCII, a literal prefix of 2 or more, bounded
    repeats, no groups or alternation, 200 characters, 8 patterns per plugin) run by the window's own linear matcher with a step cap, not
    `RegExp`, and ported to the hub's checks and `agora plugin check` from one vectors file; a capability `links.handle` (held when a
    pattern changes, off in safe mode, counted as terminal reading); the plugin receives only the matched text and the pattern id, once,
    after the person's trusted click, and no gesture; a dotted underline and a tooltip naming the plugin, the window's own http links win,
    the first granted plugin wins. Open questions, each with its proposed answer: two plugins matching (first granted, no menu), non-ASCII
    in a pattern (no), conversation-view links (later). Options: (a) **accept as written**; (b) leave P4 out and keep copy-and-paste.
    Recommendation: (a), with step 3's benchmark as its gate. Unblocks: t-6655's
    steps 2 to 4 (the manifest's `links` and its checks, the terminal's link layer with the benchmark, the three desktop webviews). No
    `schema/` change. `sandbox`.
44. **t-6736** How stale may a slow window get before the hub drops it? ([the proposal](../design/performance.md#bounding-a-slow-windows-staleness-the-proposal-t-6736-2026-12-13),
    d99533bd3). A window that reads slower than the board's stream is dropped only once the kernel buffers in front of its 1,024-event
    queue are full (about 5.3 MB), so it can show events 13 to 21 s old (42 s at 128 KiB/s, minutes when it is only a little
    slower); the window already says "Catching up" (t-5406). This is a networking and hot-path trade-off with a performance budget
    (ADR-0022). Options: (a) **a 1 MiB send buffer for window sockets**, after one owed measurement (phones through a relay, and the
    full-speed windows' tail; the gate is written in the proposal): the staleness drops to under half of today's (6.6 to 18 s instead
    of 15 to 42), memory goes down, and the cost is a rate cap of 1 MiB over the round trip (below the stream only above 2.6 s of
    round trip); (b) **build nothing**: today's rule stays the hard bound, and the window says "Catching up" while it is behind. (b) is
    safe: nothing is lost (a dropped window resumes from its cursor with a snapshot), memory per slow window is bounded (0.4 to 0.9
    MiB), and a slow window never delays the others (t-5189). An age rule on the queue was rejected (it never fires on today's channel;
    with a longer one it drops phones and costs memory, t-5252). Recommendation: (a), in that order (measurement first), because the
    bound it gives is cheap and its cost lies past any link a window uses; (b) if no one is hurt by the staleness. Not schema. `hot path`.
45. **Flows: refuse hidden characters when a flow is read?** (evidence audit, web round 2, F2, 2026-12-13; [the note](../reviews/2026-12-13-evidence-audit-web-untrusted-text-round2.md)).
    `agora_core::flow::parse` and the window's `readFlow` accept format characters (U+202E, U+2066, U+200B, any Cf) in a flow's words: a
    check's `argv` and `dir`, a message's text, a go-on text, an edge's note. The window now draws them as escapes, so the sentence the owner
    signs shows them (the fix is pushed, with a proof that was red first), but the bytes the node runs are unchanged, and the flow editor's
    own text area still shows the TOML as typed. Options: (a) **refuse them when the flow is read** (core and window), for every word; (b) keep
    escaping only; (c) refuse them in a check's command words and folder only, where a hidden character can never be meant, and keep
    message and label text free (a message may carry an emoji sequence, whose joiners are Cf). Recommendation (agent-224): (c). It lands in
    `agora_core::flow::parse` with the window's reader kept equal, no schema, and a flow already enabled keeps running (it is read once more
    only when replaced); a TOML that holds one is refused with the existing `invalid` code on that field. `flow format 1` stays.
46. **Board scale:** The board's card limits, and why every window gets every card ([ADR-0177](../adr/0177-the-boards-limits-say-which-limit-was-hit-and-finished-cards-do-not-crowd-out-new-ones.md),
    Proposed; the audit and the numbers are in it). Findings: a window gets all the cards of its projects at connect (a card is 106 bytes open, 328 claimed, 3.3 KB
    at the heaviest the limits allow; 1,000 typical cards are 176 KiB, 4,000 are 703 KiB, under the 1 MiB frame; the window's own work is under 6 ms at 4,000; it
    draws 50 a lane), so **speed is not the problem**. The limits are: 1,000 active shared cards (finished but unarchived ones count), 5,000 archived (the oldest
    purged), the legacy join 500/1,500, a machine's own board 4,096 cards / 16 MiB with 500 Done kept per project, and team/flow storage; **one code `board.full`
    with only `project_id` says all of them**, and the window answers "Archive a task" for every one though archiving helps only the first. An owner's create
    archives the oldest Done cards to make room; **an agent's create is refused** (spec `mesh-tools.md:509`, verified in code and by the existing mesh test).
    Options: (a) finished cards stop counting and are archived automatically for any creator (no schema; finished work leaves the history sooner); (b) the window gets
    the unfinished cards and per-state counts and pages Done and archived cards on demand (schema, a capability for old windows; not needed at today's numbers);
    (c) `board.full` carries `limit`, `count` and `max` and the words say the right remedy (additive error parameters, schema); (d) change nothing. Recommendation
    (agent-227): **(c) and (a) together; (b) only when a board passes one frame for typical cards or hub memory passes 1 MiB per window**, with a measurement then.
    Needs the maintainer's OK for (c)'s schema step. A Turkish plain summary is in `~/.cache/agora-karar-ozeti/pano-tavani.md`. `schema`, `performance`.

Not asked yet, and why: t-6695 (an unreviewed plugin tier) was answered "wait" and keeps its trigger; t-6686 (node-side plugin
automations) comes after P5; ADR-0114 Amendment E (t-6685) comes as its own proposal (Amendment D is item 43); t-6719 needs its check against
GitHub first; t-6658 (name, logo, domain) is the maintainer's own choice and has no recommendation.

## Decided, waiting on the build

- **2026-12-12, the maintainer's answers, sixth round** ("11 öneriyi de kabul ediyorum": all eleven, each with its schema as proposed;
  each is built by the agent named, schema steps reviewed by agent-224, the numbers checked again on main before each lands):
  - `Welcome.person_id = 7`, the authenticated person on a window link (t-6367, gmktec-ubuntu/agent-40): Team chat's "From me".
  - ADR-0169 Amendment A's `TaskChanged.flow_run = 7`: where a shared card stands in its flow (mac/agent-75).
  - ADR-0166 Amendment A: `AgentKind.self_update = 14`, `AgentKind.update_check = 15` (t-6441 B, gmktec-ubuntu/agent-42).
  - ADR-0176: a flow's use (`FlowUse`, Event 138, `FlowInForce.use = 3`) and a folder's held work in the snapshot
    (`Snapshot.workspace_held = 20`) (t-6467, gmktec-ubuntu/agent-42).
  - ADR-0142 Amendment C: the `archive-tree` installer, `agora-agent-list-2.json`, `agent.install.tree.v1` (t-6469, Codex,
    gmktec-ubuntu/agent-42).
  - ADR-0091 Amendment A: `[quota.command]` and `remaining_fraction` (M2.8, Antigravity, agent-225).
  - ADR-0125 Amendment C: `TaskReviewSet` (CommandRequest 224), `TaskReviewDisabled` (Event 139), `task.review.set.v1`
    (t-6479, agent-225).
  - ADR-0130 Amendment C: the `project_notices` tool and `board.project_notices.v1` (M8.2, agent-225).
  - ADR-0049 Amendment C: Postgres (T3) deferred until a measured trigger (agent-225).
  - ADR-0169 Amendment B: `FlowPersonMessage` (Event 140), `PersonalNoticesPageResult.flow_messages = 3` (t-6497, agent-227).
  - ADR-0163 Amendment B: `BoardTaskFinish.authorization = 5` under `agora-board-finish-v1` (F2701, t-6485, agent-235).

- **2026-12-11, the maintainer's answers, fifth round** ("evet"):
  - ADR-0048 Amendment H (the hub's page asks the desktop app for its version and release page, `app_release`; was item 23), no
    schema. Unblocks t-5509 C4.
  - ADR-0169 Amendment A (the hub runs a shared project's flow; was item 24) with its schema: `TaskDispatch.flow_give = 10`
    (`FlowGive`), the capability `flow.shared.v1`, and `FLOW_STEP = 20` (approved earlier). Unblocks t-6269 S3d-1.
  - [ADR-0175](../adr/0175-every-agent-stays-on-the-mesh.md) (every agent stays on the mesh: mail reaches it through its own hooks,
    the typed wake as fallback, ended runs resumed or reported, the leader known on every machine, delivery reported). No schema
    expected; a step that needs one stops for the maintainer.
  - The schema of ADR-0175 decision 6 (t-6332, the same day, "evet"): `AgentReachChanged` (Event 137) with `AgentSnapshot` 65/66
    under `mesh.reach.v1`, and `MeshPost.node_notice = 12` under `mesh.notice.v1`.

- **2026-12-11, the maintainer's answers, fourth round** ("ikisi de evet"):
  - ADR-0157 Amendment B (the owner forgets a known folder of a machine, t-6195 part 3, #1269; was item 22) is accepted with its
    schema, option (a): `KnownFolderForget` and `KnownFolderForgotten`.
  - t-6183 (a machine whose certificate lapsed shows "Needs to join again", M7.3): `NodeSnapshot.cert_ends_at_ms = 31`, filled by
    the hub from its own certificate rows, is approved schema.
- **2026-12-11, the maintainer's answers, third round** ("hepsi öneri gibi olsun": every waiting item as recommended; the full items
  are in this page's history at 4b756b351). The 0.3.68 cut waits for the in-flight work that is green soon (Flows offered, the gh
  read, the hub's held-work notice, input before output); the window's "Update everything" (t-5509 C3c) goes to 0.3.69.
  - Kept as they are, nothing to build: 1 (a person's Move to keeps ADR-0148's meanings; a done card's reopen when someone asks),
    8 (the twin suffix stays), 11 (replication of changed rows stays deferred), 14 (the roadmap's decision marks each start in their
    own time: one short ADR per tool for M8.6, P4 next and node-side automations after P5, no unsandboxed catalog tier yet, M5.3 when
    a person asks), 15 (ADR-0160 option (a) stays closed).
  - To build:
    - 2 (a): an agent's terminal is ended with the pipe agents' session walk; a person's Shell keeps today's.
    - 3 (c): [measured 2026-12-11](../reviews/2026-12-11-pwsh7-confined.md). PowerShell 7.7.0 also fails to start in a confined
      agent on WHITE. The confined Shell keeps `cmd`.
    - 4 (a): an additive Review flag on `LocalTaskBoardChanged` and `LocalReviewBoardSnapshot` (approved schema; built in t-6238
      step A, 35a5fbb00).
    - 5: already built before this round (t-577, 271e9d605): `AgentStarted.confinement` / `confinement_on_restart` and the window's
      "restart to apply"; nothing more to build (t-6238).
    - 6: already built before this round (t-2572, cc70bcb22, ADR-0069 Amendment B): `AgentKinds.found_outside` and the start window's
      line; nothing more to build (t-6238).
    - 7 (a): a stable error frame on the uplink for a divergent event, shown in the node's status and doctor, then holding off
      (approved schema; built in t-6238 step B: `EventRefused`, `link.event_refused`, the doctor's `hub-event-refused`).
    - 9 (b): the swap between the node's two git checks is written into the threat model as a residual risk.
    - 13 (a): a leader's accepted give notifies the owner who granted the leader, by a reference bound to the grant version and
      checked at the claim (approved schema). Built (t-6239): no new message for the reference, and `PersonalNotice.by_leader` (7)
      so the notice says the leader gave it.
    - 17: `BoardCall.from_run_id`'s comment names every reader, folded into the next schema step (approved).
    - 19 (c): an ADR-0022 amendment sets Windows' budget to 48 MB (Linux and macOS keep 40), and releases build with a fat-LTO
      profile.
- **2026-12-11, the maintainer's answers, second round** ("evet 0.3.68 çıkar, D ve A ikisi de kabul"; were items 20 and 21):
  - ADR-0019 Amendment D (restart a machine's Agora or the hub from the window, without an update, t-6172) is accepted with its
    schema: `node.restart` on by default, and the 2-minute rule after a start.
  - ADR-0073 Amendment A (a machine's display name, t-6196, GitHub #1274) is accepted with its schema.
  - A 0.3.68 patch release, once the fix for a list made while an agent starts losing its launch level and account is on `main`.
- **2026-12-11, the maintainer's answers** ("1,2,3 kabul 4 ikisi de evet, 5 evet, 6 anahtar kapalı kalsın, 7 evet, 500, 8 evet"):
  - ADR-0173 (the leader told of held work in a shared folder), ADR-0151 Amendment A (one root step left after an update) and
    ADR-0174 (a machine that refuses the hub's team says so; the signed reset (c2) not now) are accepted with their schema.
  - ADR-0169 Flows: `TeamSnapshot.flow` (a window that opens later sees the flow in force, the statement to the owner only) and
    `LocalTaskBoardRow.flow_run` (a machine board's card shows its run) are approved schema; Q1, a task history kind for a flow's
    steps, is approved (it opens S3d); Q7(b) stays behind its switch, off, undecided.
  - Node-local board retention (was item 12): (a) as adapted, the newest 500 done cards per project, never one a card not yet done
    depends on, is a child of or reviews; the store bound trims that project's done cards before it refuses.
  - Changes lists each file's +/− counts (t-5960): the node's names-and-counts answer is approved schema.
- **ADR-0146, GitHub review and comment receipts** (was item 16): accepted 2026-12-09 ("tüm bu adr teklifleri onaylıyorum tek tek
  onaylıyorum") after being deferred 2026-12-02. The additive capability and its schema step are approved with it; not built. An unknown
  attempt still needs the real-service check below.
- **ADR-0163, dragging Board cards and six columns**: accepted 2026-12-09 as proposed (option A, T2, B1, Reopen and the sideways row);
  the additive schema and capability are approved with it. Not built (t-5512).
- **ADR-0019 Amendment C, one-click updates**: accepted 2026-12-09; decisions C0 to C4 and their schema are approved. C0 was built
  before acceptance; C1 to C4 are not built yet (t-5509).
- **[ADR-0162](../adr/0162-on-macos-a-login-reaches-its-agent-by-descriptor-not-in-the-environment.md), option (b)** (was item 21):
  accepted 2026-12-09 ("madde 21 ADR-0162 için ben de b diyorum"). A login reaches its agent by an inherited pipe descriptor for
  the kinds that read one, the environment for the rest; built after t-4668 measures Linux and Windows.
- **ADR-0100 Amendment A, option (b)** (was item 20): accepted 2026-12-08 ("20: b"), the schema step (a client frame on the
  terminal stream) included. Built by t-4606.
- **ADR-0086 Amendment E's `.proto` step** (automatic hub takeover, t-3558): accepted 2026-12-07 (sha256 60ad11e5…). Since 2026-12-10
  built without waiting for the real manual takeover (the maintainer): drills prove it, and it stays off until the owner signs a grant.
- **K22** the maintainer's Firefox on macOS (`web-860de08800494221`) trusted on WHITE and mac, after comparing its fingerprint: not
  done, waits for the maintainer at the machines.
- **K23** a Codex run with the maintainer's login, to see hooks, the review dialog and `notify` (ADR-0118 decision 9): not done, waits
  for the maintainer at the machines.

## Needs a person, a real account or a real device (human)

- **The real manual takeover and back** (M3.9, [the checklist](../reviews/2026-12-07-live-takeover-checklist.md)): the owner's key, an
  answer at the terminal and the machines' firewalls; not run yet (agent-191 asked the maintainer for a time, 2026-12-08). Since 2026-12-10 no longer a build gate for t-3558: recommended
  before the owner signs the first automatic-takeover grant.
- **Two clicks on a macOS notification** (t-395 F6, fixed in 1569472e4): in the desktop app rebuilt at main, with the app hidden, let
  an agent finish a turn, then click its notification once on the banner while it shows and once later in Notification Center. Both
  should bring the window forward on that agent. An ad hoc rebuild asks for the keychain once; allow it. Unblocks: the follow-up
  "A click on the desktop app's notification is still to be seen working on macOS".
- **M2.8 Claude Code's plan limits on Windows** (t-823, t-3552): on a Windows machine signed in to Claude Code with a subscription, start
  Claude Code from Agora, send one prompt, and check that the machine's card shows the five-hour and seven-day windows and that the
  person's own status line (if any) still shows under Claude Code's prompt (the reporter runs in Git Bash, or in PowerShell where
  there is none). Unblocks: ticking M2.8's Windows line.
- **A Codex dialog after the empty composer?** ([the audit](../reviews/2026-12-04-codex-framed-composer-audit.md), O3): one real Codex
  start, to see whether any dialog can appear while the node types (the hook review's detail screen takes `t` as trust). Unblocks:
  knowing whether the node must check the screen again while it types.
- **Antigravity's plan windows against a real `agy usage --json`** (M2.8, ADR-0091 Amendment A, t-6636; the mapping is built and tested
  on a fixture, never run against the tool). It is a request for the person's own Antigravity account, so an agent does not make it
  (agent-224, 2026-12-13). The person's three steps: (1) run `agy usage --json` once, by hand, in a terminal; (2) save the output and
  black out anything that names the account (an email, an account id) before it goes anywhere; (3) compare it with the shipped fixture
  `manifests/agents/fixtures/antigravity/quota-command.json` for the keys the manifest reads (`command.data.groups[].buckets[]`, each
  with `remaining_fraction`, `window` and `reset_time`, `manifests/agents/antigravity.toml` `[quota.command]`): the same names and
  types, and the window names the manifest comment lists (`weekly` and `5h`, `remaining_fraction` between 0 and 1, `reset_time` as RFC 3339). A window with nothing used writes its fraction as the integer `1`, not `1.0`: the reader takes integers and floats alike (`as_f64`), so that is not a difference. If a key differs, send
  the redacted output to an agent: the fixture and the mapping are fixed red first. Unblocks: ticking M2.8's Antigravity line.
- **GitHub receipts against the real service** (ADR-0143, t-3217): lose a comment's and a review's response with a real App
  installation, then Check on GitHub (`viewerDidAuthor`, `createdAt`, the exact `body`).
- **A real log-off / `shutdown /r` on Windows** (#1231's session-end window; on hold until the maintainer says go).
- **t-4050 on a root-installed node**: the confined-namespaces e2e run against a root-installed step built with t-4050 (a person, or
  the 0.3.60 update on gmktec).
- **M2.12 Code signing**: SignPath for Windows and an Apple Developer ID for macOS (accounts in the maintainer's name; the SignPath
  settings are not set in the repository yet). Unblocks: M4.2 signed releases and installs with no warnings, the desktop app's
  notarization, and Windows as a takeover candidate (ADR-0086 Amendment E, answer 5).
- **M6.2 detection captures** (ADR-0117 steps 2 to 5, [status](../reviews/2026-12-06-m6-2-detection-status.md)): with real Claude Code
  and Codex in Agora's own terminal, a timed capture of a turn with tool calls and of a permission dialog answered (for the
  `[detection]` values 300 and 800 ms), the transcript viewer and the model picker on screen (for hold rules), and whether either sends
  OSC 9;4 (for the progress region). Unblocks: the timing gate, hold rules and anchors in the shipped manifests, and step 5.
- **M1.2 Real agents**: fixture screens from dedicated accounts for the kinds still missing (WrongStack, Gemini CLI, OpenCode, ...) and
  one kanban dispatch with real Claude Code and Codex. Unblocks: M6.1, detection for those kinds.
- **M3.10** `config_dir_env` in the shipped manifests after one check per kind; **M4.1** name, logo and domain; **M4.3** a native read
  of the Turkish locale (start with the 42 keys the English pass changed: `grep -n "t-935: changed" locales/tr/*.ftl`); **M4.4**
  first-run measured with people; **M4.5** a real Cloudflare Tunnel and a phone on mobile data; **M2.4** a two-person team run on the
  LAN; **M7.7** ACP sign-in with real agents; the catalog repositories and keys (M5.5, ADR-0114 step 4).
