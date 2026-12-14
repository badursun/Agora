# Board, Team and remote access guide walk on Linux

2026-12-14 · t-6680 · gmktec-ubuntu · Agora 0.3.71 (released binary and its embedded web window), Chrome for Testing 159.0.8154.6.
The [Board](../guides/board.md) and [Team](../guides/team.md) guides were written by other contributors, as checked with
`git blame`. The test used a loopback hub, two temporary nodes with the same project identity, a separate ungranted
project, and independent browser sessions for the owner, a member and a viewer. The agents were built from
`agora-fake-agent` at the release tag.

| Walk | Result |
| --- | --- |
| Board entry and task creation | **Pass after guide correction.** **Board** opens the project list. The fake agent used `task_create` and the owner added a separate card via **Add task**. Both appeared in Backlog. The board offered **Machine** grouping for the shared project. |
| Board Review | **Pass.** The owner turned Review on and off in **Board settings**. **Workspaces** showed the full project identity. `agora hub task-review enable` on that identity worked. The agent claimed its card and submitted a report, which the owner read and accepted. The card moved from Doing through Review to Done. |
| Team invitation and scope | **Pass after guide correction.** The owner added a member and a viewer, discovered the project on each machine, and granted it separately on both. The grant printed a standby status line. Each person signed in with their own code. Both could read the shared board, and the unrelated project was hidden. The owner could add cards. The member could see **Give to an agent**. The viewer had neither the give nor the add action. |
| Team browser trust | **Pass with the guide's steps.** The member found their fingerprint in **Settings** > **Devices and trust**. The owner matched it to the member device listed by `agora node trust --from-hub`, trusted it by fingerprint and the member started a fake agent from the same browser. The start window suggests answering `y`, which only works for the hub owner's own devices. The member-specific hint is tracked in t-7023. |
| Team assignment and audit | **Pass.** The member gave the owner's card to a fake agent and the board confirmed the dispatch. The hub's audit chain verified, and the member's filtered export included the sign-in, agent start and task dispatch. The role change, grant removal and user removal commands succeeded. |
| Remote access A, local setup | **Partial.** The fresh loopback setup also asked about restoring agents and starting at login. With no screen password, Tailscale Serve setup stopped at `remote.password_required`. Setting the password, reading remote status and generating a browser sign-in code worked. |
| Remote access A, real Tailscale Serve | **Blocked by host permissions.** With the screen password set on a separate loopback hub, `agora remote tailscale --serve` returned `remote.tailscale_not_operator`. The current account has no Tailscale operator privileges, and sudo needs interactive authentication. Serve had no rules before or after the attempt. The test hub was stopped and its data removed. |
| Remote access B, address selection and browser sign-in | **Pass in an isolated network.** A wildcard listener on the scratch hub started when the machine had no public IPv4 listener address. On an internal container network with a public-class address from the documentation range, first run saved that address and refused to start before a screen password was set. After it was set, a browser outside the container signed in using the code and password. The CA fingerprint and address matched. A second isolated run on a private LAN address verified sign-in with a code. The guide now explains how the startup check classifies wildcard and explicit addresses. |

The Windows PowerShell walkthrough (t-7035), a browser connecting through real Tailscale Serve with a machine operator, and
the public-address service setup on an internet-facing server still need a walk. The isolated browser run used temporary
Agora data and did not install a user service, expose a test port to the internet or change the machine's Tailscale Serve rules.
