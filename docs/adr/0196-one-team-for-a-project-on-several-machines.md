# 0196. One team for a project on several machines (fork, amends ADR-0155 notes 3d-2 and 3d-3)

Status: Accepted
Accepted: 2026-12-17 (the owner: "ekip birleşimi gayet iyi. Bir projede 2+ makinede birlikte iş gücü iyi olur")
Date: 2026-12-17

## Context

The owner runs one project (Bad Bad Rabbit Studio) on two machines: minipc and the Mac. The project id is the same on both
(`github.com/badursun/bad-rabbit-studio#684cc4fd…`), so the hub knows it as one project. Yet each machine has its own team. On minipc
the leader is agent-37. On the Mac, agent-22 is a developer whose leader is agent-21, an agent that has stopped. A question agent-22
asks its leader reaches nobody. The owner (2026-12-16): "Aynı projede diğer makineden ajan başlatabilmem ve lider seçebilmem lazım."

The cause is by design today. ADR-0155 point 8 says the team is written where the board is: the hub for a shared project. Two
implementation notes keep a project like this one on its machines:

- **3d-3:** a project a machine adopted only for its team (Review off, `team_only`) is never handed over. The hub joins only Review
  projects (`hub/boards.rs` checks `review_projects`), and the node refuses the transfer (`local_board/promotion.rs`, `review_off`).
  The older `BoardJoin` is refused too, because the project counts as durable on the machine.
- **3d-2:** a hub board that already has a team refuses a second machine's team with members. No merge rule was taken (the
  maintainer, option (a), 2026-12-06).

Also, a machine board's team takes only that machine's agents (`control/team.rs` `named()`). The window offers only that machine's
agents as candidates (`teamCandidates`). The leader check-in reads the machine's own team and never asks the hub (`hub_leader_of`
runs only for non-durable projects).

## Decision

1. **A project with a checkout on more than one online machine keeps one team, on the hub**, Review on or off. The hub starts the
   durable hand-over (BoardJoinV2) for a `team_only` machine board as it does for a Review board. The hub board keeps Review off.
   The node hands over its team and lets go of the project: out of `review_off` and the broker's durable projects. From then on its
   agents' team and board calls go to the hub, and `leaders_of` asks the hub.
2. **The second machine's team joins the first** (replaces option (a) of 3d-2):
   - its members with a role other than Leader are added, keeping their roles, unless the same agent identity is already there;
   - its leader is added as a Developer when the hub's team already has a leader, and the owner is told, so they can choose;
   - a member whose run has ended and that is bound to nothing is left out (the Mac's agent-21);
   - a leader's grant does not carry over: the owner grants it again.

   Every addition is one `TeamChanged` the window and the agents see.
3. **Specialist definitions and role texts** (ADR-0185, ADR-0188) move with the team. Where both teams have one for the same role,
   the hub's is kept and the owner is told.
4. **While the hub is away**, a machine keeps answering its agents from the last team statement it holds, read only. Team changes
   wait for the hub, as ADR-0155 point 8 already says of a shared project.
5. **The window** offers agents of every machine of the project as candidates for any role, and Start agent lists every machine
   that has the project's folder. Both follow from the board being the hub's.
6. **No new machine-only team** for a project the hub already sees on two machines: `adopt_without_review` refuses it.

## Consequences

- No schema change: the transfer and `TeamChanged` exist. The join rule is new hub logic with its tests: two teams, a leader on
  each, a stopped member, a role text on both.
- Risky (board persistence, mesh, hand-over): it gets an independent review before it is pushed, and a two-machine test with fake
  agents: two nodes, one project, Review off, then one team, one leader, an ask from the second machine reaching it.
- Verified on Bad Bad Rabbit Studio (minipc + the Mac) after the release that carries it. The Mac needs the same release.
