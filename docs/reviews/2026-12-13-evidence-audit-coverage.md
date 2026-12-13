# Evidence audit: coverage of the threat model and the components (t-6657, 2026-12-13)

Roadmap M1.5's last line: which threat-model rows (`docs/security/threat-model.md`, T1 to T146 as listed) and which components (`crates/*`, `apps/*`) the evidence-audit rounds in `docs/reviews/` have covered, and which not. Built by a script over the repository on origin/main (2026-12-13): it reads the 74 files in `docs/reviews/` whose name holds `audit`, and greps tests.

## How a row is classed

- **audited**: an audit file names the row's T-id (`T27`).
- **tested**: a test or e2e script names the T-id in its text, but no audit does.
- **adjacent**: no audit names the T-id, but one cites an ADR the row cites. Weak: the round may not have looked at this threat.
- **none**: none of the three. These are the uncovered scopes.

A T-id match is a lead, not proof that the round examined the row; a reader opens the audit before relying on it.

## Result

146 rows: **57 audited**, 6 tested only, 58 adjacent only, **25 none** (updated by agent-42 after the node file writes, snapshot bounds, detection-rule list and held-notice rounds, and by agent-227 after the dispatch, handoff-store, account-choice and session-reader round, read only).

## Threat-model rows

| Row | Threat | Class | Rounds, tests or adjacent audits |
| --- | --- | --- | --- |
| T1 | Hub compromise → commands to all nodes | audited | 2026-12-03-t832, 2026-12-04-t1143-client-chain |
| T2 | Stolen client session | audited | 2026-12-04-t1143-client-chain |
| T3 | Rogue node enrollment | audited | 2026-12-04-t1143-client-chain, 2026-12-06-t3657 |
| T4 | Cross-agent prompt injection over mesh (agent A tells agent B to exfiltrate or delete) | audited | 2026-12-04-t1143-client-chain, 2026-12-09-untrusted-text |
| T5 | Prompt injection from repository content causing destructive commands | audited | 2026-12-04-t1143-client-chain |
| T6 | Malicious adapter or manifest | audited | 2026-12-13-evidence-audit-rules-list-held-notice |
| T7 | Secret leakage via terminal streams or logs | **none** |  |
| T8 | Agent escapes its worktree | audited | 2026-12-09-linux-proc-env, 2026-12-09-macos-confinem, 2026-12-09-windows-proces |
| T9 | Supply chain (our dependencies, our releases) | adjacent | 2026-12-03-t832, 2026-12-04-t948 |
| T10 | Denial of service by runaway agents or mesh loops | audited | 2026-12-13-evidence-audit-snapshot-bounds |
| T11 | Local privilege issues (socket accessible to other users) | audited | 2026-12-09-second-user |
| T12 | A local user on an SSH-only machine reaches the hub's reverse-tunnel port (ADR-0032) | **none** |  |
| T14 | An agent is talked into starting agents (ADR-0057): injected content makes it call `agent_ | adjacent | 2026-12-04-codex-framed-composer |
| T17 | Someone who learns the window's address guesses a way in (ADR-0067: password guessing) | adjacent | 2026-12-03-t832, 2026-12-06-office-phone |
| T18 | Lockout as denial of service: an attacker misses on purpose to lock the owner out | **none** |  |
| T13 | A node forges messages as another node's agent (ADR-0031) | audited | 2026-12-09-mesh-tools |
| T15 | An agent is started so that it does not ask (ADR-0059): by accident, by a compromised hub  | tested | `apps/web/src/components/approvalRequest.test.tsx`, `apps/web/src/components/startCards.test.tsx` |
| T19 | A node claims that it, or another node, is online (or hides that one went away) by sending | tested | `crates/agora-hub/src/hub/tests.rs` |
| T16 | **Mitigated on macOS, Windows and Linux** (found in the ADR-0059 review, pre-existing): a  | audited | 2026-12-09-linux-proc-env, 2026-12-09-macos-confinem, 2026-12-09-windows-proces (+1) |
| T20 | A malicious or compromised hub offers a fake candidate device (its own key under the owner | adjacent | 2026-12-09-front-door |
| T21 | A stolen or compromised trusted device endorses more devices (an attacker's browser) to ke | adjacent | 2026-12-03-t832, 2026-12-04-shared-board |
| T22 | A web page in any browser on a machine running the desktop app reaches the hub through the | audited | 2026-12-08-desktop-trust-path |
| T23 | A member or viewer of a team project (ADR-0049), or anyone a window is shared with, reads  | adjacent | 2026-12-03-t832, 2026-12-04-shared-board |
| T24 | A leaked metrics token (ADR-0076): a scraper's config, a backup or a log reveals the token | **none** |  |
| T25 | A confined agent needs a git configuration, and the person's own holds secrets and program | adjacent | 2026-12-04-adr0150, 2026-12-09-linux-proc-environ |
| T26 | A message no person sent carries on a step that was half done after a restart (ADR-0060 Am | adjacent | 2026-12-04-adr0150, 2026-12-09-linux-proc-environ |
| T27 | A web page in a browser on a node machine reaches the hub through the loopback forwarder t | tested | `crates/agora-desktop-tunnel/tests/accept_error.rs` |
| T28 | An agent is started with a model or reasoning effort the user did not choose (ADR-0066): a | **none** |  |
| T29 | A confined agent is given a login the node holds (ADR-0084), and the secret leaks: to the  | audited | 2026-12-09-linux-proc-env, 2026-12-09-macos-confinem, 2026-12-09-scoped-windows (+1) |
| T30 | A machine or browser on the network asks to join or sign in without the owner meaning it ( | adjacent | 2026-12-03-t832 |
| T31 | A party in the middle of a pairing, or a second connection that names someone else's `pair | **none** |  |
| T32 | A pairing secret leaks: the number, the nonces, the commitment, the exporter or the CSR in | **none** |  |
| T33 | The hub's certificate does not name the address a machine dialled, so the machine cannot c | **none** |  |
| T34 | A party on the local network uses the hub's discovery answer: to learn that a hub is open  | adjacent | 2026-12-03-t832 |
| T35 | The hub's TLS certificate is replaced while it runs (spec section 5b), so a connection or  | adjacent | 2026-12-03-t832, 2026-12-06-office-phone |
| T36 | A reverse proxy on the hub's machine (`tailscale serve`, later a tunnel) connects from loo | adjacent | 2026-12-03-t832, 2026-12-06-office-phone |
| T37 | Hostile or damaged data reaches the hub's certificate, the terminal or the machine through | adjacent | 2026-12-03-t832, 2026-12-06-office-phone |
| T38 | A way in from outside is on with no screen password, or the password is removed while it i | adjacent | 2026-12-03-t832, 2026-12-06-office-phone |
| T39 | `agora remote` damages the person's own Tailscale setup, or exposes more than the hub | adjacent | 2026-12-03-t832, 2026-12-05-office |
| T40 | A visitor forges the client address, or the proxy's own address is taken for the owner (AD | audited | 2026-12-09-hub-http |
| T41 | A page of another site, or a rebinding name, makes a visitor's browser talk to the hub thr | audited | 2026-12-09-hub-http |
| T42 | The owner turns the proxy on and the hostname is open to the world, or the hub stays reach | adjacent | 2026-12-03-t832, 2026-12-05-office |
| T43 | The `remote-proxy` file is damaged or hand-edited into trusting more | audited | 2026-12-13-evidence-audit-untrusted-input |
| T44 | A card that opens over the window ("Needs you") is a click-jacking surface: it can appear  | audited | 2026-12-05-office, 2026-12-06-office-phone, 2026-12-08-desktop-trust-path (+1) |
| T45 | Argument injection through a batch file on Windows (CVE-2024-24576, "BatBadBut"): an argum | **none** | not run: Windows only (`conpty.rs` quoting), needs WHITE |
| T46 | A program's output or a paste uses the terminal client's pane to act for the person (`crat | audited | 2026-12-09-terminal-escap, 2026-12-09-untrusted-text |
| T47 | The terminal holder's endpoint (ADR-0079 decision 6, `docs/specs/holder-link.md`) is reach | audited | 2026-12-03-t832, 2026-12-09-holder-link, 2026-12-09-second-user |
| T48 | A preview forward (ADR-0088, `docs/specs/preview.md`) is turned against the machine or the | audited | 2026-12-09-untrusted-text |
| T49 | The new text of a structured agent's conversation (ADR-0090: thinking, tool output and tit | audited | 2026-12-03-t832, 2026-12-09-untrusted-text |
| T50 | A tool's own usage file feeds the plan limits the window shows (ADR-0091): a file written  | **none** |  |
| T51 | An approval card for a mode or option that makes a running agent act without asking (ADR-0 | audited | 2026-12-09-untrusted-text |
| T52 | A converted ACP registry entry (ADR-0092): the registry is unsigned, so an entry could car | audited | 2026-12-03-t832, 2026-12-09-untrusted-text |
| T53 | The dormant worktree file writer (`Files::write`, issue #847; `files.write` stays disabled | adjacent | 2026-12-09-node-file-access |
| T54 | `agora agent install` (ADR-0087 rung 3, `binary-download`): a list entry or DNS answer tha | adjacent | 2026-12-04-t948, 2026-12-09-signed-updates |
| T55 | A compromised hub serves a page that signs with the person's own device key: the web clien | audited | 2026-12-04-desktop-file-drop, 2026-12-08-desktop-trust-path |
| T56 | Prompt injection through task text (ADR-0095): a task title or detail written by an agent, | adjacent | 2026-12-03-t832, 2026-12-05-office |
| T57 | A task given to the wrong agent, project or machine (ADR-0095): a window or hub bug, or a  | adjacent | 2026-12-03-t832, 2026-12-04-board-restore-refusal |
| T58 | Dispatch spam (ADR-0095): a window or a script gives tasks over and over, or one task twic | audited | 2026-12-13-evidence-audit-dispatch-handoff-accounts |
| T59 | A program's output, or a file it prints, stops the node's terminal emulator: with the kitt | adjacent | 2026-12-09-terminal-escapes |
| T60 | ADR-0101 "Allow always for this session" on a structured agent's request: a hub that turns | audited | 2026-12-09-untrusted-text |
| T61 | A structured agent's chat transcript on the node's disk (ADR-0089, ADR-0104 C1) is read by | audited | 2026-12-09-second-user |
| T62 | The node's durable handoff inbox (ADR-0109, `<data>/handoffs/`), filled by the hub: a comp | audited | 2026-12-13-evidence-audit-dispatch-handoff-accounts |
| T63 | A community plugin in the web window (ADR-0114, `docs/ux/plugins.md`): a bad or hijacked p | audited | 2026-12-09-plugins |
| T64 | The hub-wide view for agents (ADR-0112, `machines_list` and `agents_list {scope: "hub"}`): | adjacent | 2026-12-03-t832, 2026-12-04-archived-tasks |
| T65 | The community theme catalog (ADR-0113 decision 6, `agora hub themes`, `crates/agora-hub/sr | audited | 2026-12-09-untrusted-text |
| T66 | A theme pack (ADR-0113 decision 5, `docs/ux/themes.md` "Theme packs", `apps/web/src/themes | adjacent | 2026-12-03-t832 |
| T67 | Each person's settings value on the hub (ADR-0113 decision 6 step 4, `UserSettingsGet`/`Us | adjacent | 2026-12-03-t832, 2026-12-09-scoped-windows |
| T68 | The community plugin catalog (ADR-0114 decision 7, `agora hub plugins`, `crates/agora-hub/ | audited | 2026-12-09-plugins |
| T69 | The desktop app's notification command (ADR-0048 Amendment A, Accepted), one of the two sh | audited | 2026-12-08-desktop-trust-path |
| T70 | A plain terminal's foreground program read as an agent kind (ADR-0094) | **none** |  |
| T71 | A preview forward (ADR-0088, `crates/agora-node/src/preview.rs`): the hub, or whoever cont | adjacent | 2026-12-03-t832 |
| T72 | The node's workspace clean-up (ADR-0064) deletes files: an agent (or someone who can write | adjacent | 2026-12-13-evidence-audit-node-file-writes |
| T73 | Helpers started on another machine (ADR-0119): a compromised or misled machine (or an agen | adjacent | 2026-12-03-t832, 2026-12-04-k16-k18-k17-k11 |
| T74 | Task handoff delivery on the shared board (ADR-0121). A node forges a receipt status or a  | **none** |  |
| T75 | Shared skills and MCP servers (ADR-0122): a compromised hub (or a member) pushes a program | audited | 2026-12-04-opencode-shared-skills., 2026-12-09-shared-items.m |
| T76 | Nested tasks on a shared board (ADR-0126). A node forges a parent link, an agent names ano | audited | 2026-12-13-evidence-audit-untrusted-input |
| T77 | A task acceptance notice reaches the wrong agent or a replacement run (ADR-0128) | **none** |  |
| T78 | Previews through the hub (ADR-0088 Amendment A): one preview reads another's or the window | adjacent | 2026-12-03-t832 |
| T79 | The terminal holder's endpoint is served by someone else (M2.6, Windows). A pipe name is g | audited | 2026-12-09-holder-link |
| T80 | A terminal agent's own state reports (ADR-0118): a neighbour agent, a stale hook of an ear | audited | 2026-12-03-t832, 2026-12-12-hook-mail |
| T81 | The bridge to a shared MCP server at a URL with secret headers (ADR-0133 decision 4): the  | audited | 2026-12-09-shared-items.m |
| T82 | A plugin's actions (ADR-0114 Amendment B, P1 and P2: `pane.open`, `agent.focus`, `prompt.p | audited | 2026-12-09-plugins |
| T83 | A stop request on Windows is forged or swallowed (M2.6). A supervisor, a node and the hold | **none** | not run: Windows only, needs WHITE |
| T84 | The dispatcher's notice (ADR-0130 Amendment B): someone gets told of, or claims credit for | **none** |  |
| T85 | A person adds the hub's own certificate authority to a device's trusted certificates to si | **none** |  |
| T86 | A confined agent's hooks file (ADR-0118 decision 8, Linux and macOS): the agent rewrites t | adjacent | 2026-12-03-t832, 2026-12-12-hook-mail |
| T88 | Confinement per project and per kind (ADR-0047 decision 1): a confined agent shares a node | adjacent | 2026-12-09-macos-confinement |
| T87 | macOS: the node's own files for a confined agent are reopened below its closed home (`Sand | **none** |  |
| T89 | A ready agent ("Helper", ADR-0096) naming a hostile or wrong agent kind: a changed bundled | **none** | read, no proof (agent-42, 2026-12-13): `cleanPreset`, `kindOk`, `plainValue` against the node's `valid_setting_value`: no gap found |
| T90 | The Helper as a confused deputy (ADR-0096): it reads task text and repository content (T4, | adjacent | 2026-12-03-t832, 2026-12-05-office |
| T91 | Credential exposure through the Helper (ADR-0096) | tested | `crates/agora/tests/helper_signin.rs` |
| T92 | A session taken from another device, or left signed in somewhere forgotten, keeps acting f | adjacent | 2026-12-03-t832, 2026-12-05-office |
| T93 | A compromised release host or delivery path can supply an older validly signed program und | adjacent | 2026-12-03-t832, 2026-12-04-t948 |
| T94 | An agent account's folder (ADR-0134 Amendment A): a confined agent given its account's fol | **none** |  |
| T95 | A first message for a terminal agent (Helper's, ADR-0096, or any `AgentPrompt`) typed with | tested | `crates/agora-adapters/tests/shipped_manifests.rs` |
| T96 | A program installed on a machine from the window (ADR-0142) that its owner did not mean: a | adjacent | 2026-12-04-t948, 2026-12-09-signed-updates |
| T97 | An ACP agent signed in on a machine from the window (t-606, ADR-0092 decision 4) by someon | **none** |  |
| T98 | A node update from the hub (ADR-0019 Amendment A, being built, t-601) that its owner did n | adjacent | 2026-12-03-t832, 2026-12-04-t948 |
| T99 | A confined agent that reads or writes another terminal of its user (G014, Linux and macOS) | audited | 2026-12-09-macos-confinem |
| T100 | A confined agent that signals a process of its user it did not start (G017, Linux and macO | tested | `crates/agora-platform/tests/winsandbox.rs` |
| T101 | Agent accounts chosen from the window (ADR-0134 decision 4, M3.10): a hub, a member or a s | audited | 2026-12-13-evidence-audit-dispatch-handoff-accounts |
| T102 | The hub record (ADR-0086 step 2, M3.9): a rogue hub presents a record to be followed; an o | adjacent | 2026-12-03-t832, 2026-12-04-chain |
| T103 | Hub takeover (ADR-0086 step 3, M3.9, `docs/design/hub-takeover.md`): an attacker makes a h | adjacent | 2026-12-03-t832, 2026-12-04-chain |
| T104 | Default Claude Code login (ADR-0149): a scoped window, an agent or a replay of an owner re | adjacent | 2026-12-03-t832, 2026-12-04-chain |
| T105 | The node's durable copy of each run's ordinary mesh inbox (ADR-0079, `<data>/inboxes/<run> | adjacent | 2026-12-03-t832, 2026-12-09-holder-link |
| T106 | A program in a web window's terminal offers clipboard text with OSC 52 (`apps/web/src/term | audited | 2026-12-04-adr0150, 2026-12-09-terminal-escap |
| T107 | The node tells an idle agent that mesh messages wait for it (ADR-0147): input the agent di | audited | 2026-12-04-t943 |
| T108 | Someone who can write the hub's database edits its audit trail (ADR-0049) to hide or inven | audited | 2026-12-04-chain, 2026-12-04-k14 |
| T109 | The standby grant (ADR-0086 Amendment B, t-947): someone makes the hub serve a copy of eve | audited | 2026-12-04-k14, 2026-12-04-replication |
| T110 | A person or a machine changes someone else's shared task, hides a held claim, or fills the | adjacent | 2026-12-04-adr0148-ordering-giveback, 2026-12-04-archived-tasks |
| T111 | A flood of connections that never finish opening holds the hub's port (t-832 HTTP audit):  | audited | 2026-12-04-k16-k18-k17-k1 |
| T112 | A member or viewer who holds a project on one machine learns, through the shared board, wh | audited | 2026-12-04-t945-scoped-board |
| T113 | A kind's earlier conversations (ADR-0154): the list shows conversation titles (the person' | audited | 2026-12-13-evidence-audit-dispatch-handoff-accounts |
| T114 | The desktop app's browser command (ADR-0048 Amendment B, Accepted), the hub page's second  | audited | 2026-12-08-desktop-trust-path |
| T115 | Status and notices from plugins (ADR-0114 Amendment C, P3): a plugin poses as the window,  | audited | 2026-12-09-plugins |
| T116 | Another process of the same user speaks as an agent on its mesh socket (ADR-0158, t-2445): | adjacent | 2026-12-09-mesh-tools |
| T117 | Plan limits on routes (ADR-0156 slice 1, t-2154): a machine's plan usage reaches a project | adjacent | 2026-12-03-t832, 2026-12-05-office |
| T118 | The leader's grant (ADR-0155 slice 2, t-2128): a hub invents a leader or widens a grant; a | adjacent | 2026-12-03-t832, 2026-12-04-k16-k18-k17-k11 |
| T119 | A task handed on at a checkpoint (ADR-0156 slice 3, t-3205): two transfers race for one cl | adjacent | 2026-12-05-office, 2026-12-06-t3536 |
| T120 | A machine's project folders it could not open (ADR-0157 Amendment A, `NodeOnline.missing_p | **none** |  |
| T121 | The start step (ADR-0160, Linux): a confined terminal agent's steps run in `agora start-st | adjacent | 2026-12-06-t3536, 2026-12-12-restart-from-window |
| T122 | An agent's activity line (ADR-0161, schema step): an agent's words (a tool's path or name, | **none** |  |
| T123 | A person's Team chat message (t-3741, schema step): a person with access to a project's Te | adjacent | 2026-12-03-t832, 2026-12-04-t944 |
| T124 | How a machine gates typing (ADR-0041 Amendment C, `NodeTyping`, `NodeSnapshot.typing`, sch | adjacent | 2026-12-03-t832, 2026-12-04-t944 |
| T125 | The keys of an agent's unread items (ADR-0147 Amendment B, `MeshPost.post_id`, `AgentUnrea | adjacent | 2026-12-04-codex-framed-composer, 2026-12-04-t943 |
| T126 | The desktop app's window frame on Windows (ADR-0048 Amendment E, t-4082): the hub's page c | audited | 2026-12-08-desktop-trust-path |
| T127 | The desktop app's installers as the install scripts fetch them (ADR-0048 Amendment G, `ins | adjacent | 2026-12-03-t832, 2026-12-04-t948 |
| T128 | The node's own git writes a file an agent chose through a link in the shared Git folder (t | adjacent | 2026-12-13-evidence-audit-node-file-writes |
| T129 | An agent's own updater run by the node (ADR-0166, `AgentSelfUpdatePlan`, `AgentSelfUpdate` | audited | 2026-12-13-evidence-audit-web-untrusted-text-round2 (the updater's output lines drawn raw, F1); read, no proof (agent-42, 2026-12-13): `UpdateSpec::valid` and `update_arg_ok`; the planted-manifest case rests on the owner-signed plan, not exercised |
| T130 | Agents start agents with no card under a machine's start grant (ADR-0170, t-5861, schema s | audited | 2026-12-11-agents-start-a |
| T131 | Automatic hub takeover's votes (ADR-0086 Amendment E, `AGORA-VOTE1`, t-3558 S5a, the voter | adjacent | 2026-12-03-t832, 2026-12-04-chain |
| T132 | A terminal agent's session file read for its Chat view (ADR-0168, t-5520 S2b): someone out | audited | 2026-12-13-evidence-audit-dispatch-handoff-accounts |
| T133 | A new folder or a clone made by the node from the Start an agent dialog (ADR-0171, `Folder | audited | 2026-12-13-evidence-audit-node-file-writes |
| T134 | The hub's own check of the release host (ADR-0019 Amendment C, C1, t-5509): a hostile rele | adjacent | 2026-12-03-t832, 2026-12-04-t948 |
| T135 | A project's GitHub read through the machine's own `gh` login (ADR-0172, t-6009, schema ste | adjacent | 2026-12-04-t948, 2026-12-09-signed-updates |
| T136 | A flow's check run on the task holder's machine (ADR-0169 decision 4, `FlowCheckRun`, t-60 | audited | 2026-12-12-flow-checks |
| T137 | A shared folder's held work told to the project's leader (ADR-0173, `WorkspaceHeldChanged` | audited | 2026-12-13-evidence-audit-rules-list-held-notice |
| T138 | The hub restarts into its machine's new release on its owner's word (ADR-0019 Amendment C, | adjacent | 2026-12-03-t832, 2026-12-04-t948 |
| T139 | The Clipboard tab sends this window's copies to the person's other devices on its own (ADR | **none** |  |
| T140 | The root step left after an update (ADR-0151 Amendment A, `NodeOnline.root_step_build`/`ro | adjacent | 2026-12-04-adr0151-namespaces, 2026-12-05-adr0151-s3-profile |
| T141 | A machine's restart from the window (ADR-0019 Amendment D, `NodeRestart`, t-6297): a compr | adjacent | 2026-12-03-t832, 2026-12-04-t948 |
| T142 | How mail reaches an agent (ADR-0175 decision 6, `AgentReachChanged`, `MeshPost.node_notice | adjacent | 2026-12-12-hook-mail, 2026-12-12-mail-notices |
| T143 | A shared project's flow, run by the hub (ADR-0169 Amendment A, t-6269 S3d, `flow.shared.v1 | audited | 2026-12-12-flow-checks |
| T144 | Forgetting a machine (ADR-0073, `NodeForget`, `refuse_return`): a member, a viewer, a scop | **none** |  |
| T145 | A machine's display name (ADR-0073 Amendment A, `NodeRename`, `NodeRenamed`, `NodeSnapshot | **none** |  |
| T146 | A flood of WebSocket upgrades from one address, or from many (ADR-0067 rung 5, `upgrade_li | adjacent | 2026-12-03-t832, 2026-12-06-office-phone |

## Components

Rounds that name the component's path (`crates/<name>`, `apps/<name>`) in their text.

| Component | Rounds naming it | Count |
| --- | --- | --- |
| `agora` | 2026-12-04-t823-windows-status, 2026-12-04-adr0148-ordering-gi, 2026-12-04-adr0151-namespaces … | 29 |
| `agora-adapters` | 2026-12-04-t823-windows-status, 2026-12-09-adapter-host, 2026-12-12-clean-exit-box-not- | 3 |
| `agora-core` | **none** | 0 |
| `agora-desktop-tunnel` | 2026-12-08-desktop-trust-path, 2026-12-09-desktop-surface | 2 |
| `agora-fake-agent` | **none** | 0 |
| `agora-hub` | 2026-12-04-adr0148-ordering-gi, 2026-12-09-untrusted-text, 2026-12-11-auto-takeover … | 5 |
| `agora-i18n` | **none** | 0 |
| `agora-mesh` | 2026-12-12-hook-mail, 2026-12-09-mesh-tools | 2 |
| `agora-node` | 2026-12-09-second-user, 2026-12-12-hook-mail, 2026-12-05-g023-preview-note … | 14 |
| `agora-platform` | 2026-12-04-adr0151-namespaces, 2026-12-09-second-user, 2026-12-09-holder-link … | 5 |
| `agora-protocol` | 2026-12-11-agents-start-agents | 1 |
| `agora-tui` | 2026-12-09-terminal-escapes | 1 |
| `agora-vt` | **none** | 0 |
| `apps/web` | 2026-12-08-desktop-trust-path, 2026-12-05-office, 2026-12-04-browse-trust-notice … | 11 |
| `apps/desktop` | 2026-12-08-desktop-trust-path, 2026-12-09-desktop-surface, 2026-12-03-t832 … | 5 |

`agora-core`, `agora-vt`, `agora-i18n` and `agora-fake-agent` are named by no round. `agora-vt` is the terminal emulator that a program's output reaches (T59), `agora-core` holds the folding and policy logic. `agora-protocol` and `agora-tui` are named by one round each. `agora` (the binary) is named in most rounds as the place a command lives, so its count says little.

## Uncovered scopes (class none), grouped

The board is full (`board.full`), so no cards are made here; agent-224 picks which become `M1.5: evidence audit of <scope>` cards (each risky).

- **Pairing, TLS and the remote proxy**: T31, T32, T33, T43, T85, T12, T18. `crates/agora-hub` pairing and certificate code, `agora remote`.
- **Tasks, dispatch and the shared board's notices**: T58, T74, T76, T77, T84. ADR-0095, 0121, 0126, 0128, 0130.
- **Confinement and agent accounts**: T87, T94, T97, T101, T89, T129. macOS reopened files, account folders, Helper kind, self-update plan.
- **Windows process handling**: T45, T83. batch-file arguments, forged or swallowed stop requests.
- **Hub-side data and settings that touch the person**: T24, T28, T50, T70, T120, T122, T139, T144, T145. metrics token, model choice, usage file, foreground kind, activity line, clipboard sync, forget and rename a machine.
- **Node file writes and clones**: T72, T128, T133. workspace clean-up, Git link writes, clone from the start dialog.
- **Whole-system**: T6, T7, T10, T137. adapter manifests, secrets in streams and logs, runaway loops, held-work notice.

Every `none` row appears in exactly one group above.
