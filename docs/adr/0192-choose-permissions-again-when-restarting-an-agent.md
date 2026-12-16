# 0192. Choose permissions, model and effort again when restarting an ended agent (fork, amends ADR-0179)

Status: Accepted
Accepted: 2026-12-16 (the owner: "Bunu çözelim")
Date: 2026-12-16

## Context

ADR-0179 decision 3 gave an ended agent a signed restart: **Start again** on a closed agent shows the plan the node keeps for it (folder,
kind, account, settings, launch options, whether it acts without asking, last conversation) and starts it with the same id and name,
in its last conversation or a new one. The node starts only the plan it keeps: a request whose plan differs in anything is refused
(`control/execute.rs`, `&plan != signed`).

So the way the agent was first started is fixed for its whole life. The owner (2026-12-16): an agent started asking for permission
cannot be stopped and started again acting without asking (or the other way round), nor on another model or effort, without becoming
a new agent through **Start an agent** › earlier conversations, which loses its id, name, colour, role and board claims. "Stop the agent,
then start it again choosing its permission again" is the change that would solve the most for them.

## Decision

1. **Start again** on a closed agent shows the plan's launch choices as editable, with the same controls and words as **Start an agent**:
   the "act without asking" option, and the kind's settings (model, effort). They start as the plan has them, so pressing **Continue the
   last conversation** without touching them does exactly what it does today.
2. The window sends the edited plan in `AgentRestart.plan`, signed as today (`restartDigest` already covers the settings, the launch
   options and `skips_permissions`), so a hub can neither add, drop nor change a choice.
3. A node that publishes the new capability `agent.restart_choose.v1` accepts a signed plan that differs from the one it keeps **only**
   in `settings`, `launch_options` and `skips_permissions`; every other field (agent, run, folder, project, kind, account, conversation,
   shared prompt) must still match, or it refuses as today. It checks the new choices exactly as a start checks them: each option and
   setting must exist in the kind's manifest now, and acting without asking must be allowed by the node's `skip_permissions` policy and
   confirmed by the person in the dialog (the confirmation the start dialog already asks for, signed with the plan). A refused choice
   refuses the restart with the start's own error codes; nothing is silently dropped.
4. The restarted agent keeps the new choices: a later restart or resume (ADR-0060 Amendment C) uses them.
5. A node without the capability keeps today's behaviour, and the window shows the plan read only as today for it.

No schema change: `AgentRestart` already carries the plan with these fields. What changes is what a node accepts in it, which is why it
is behind a capability. Resuming an **interrupted** agent (`AgentResume`) is not part of this decision: such an agent can be stopped first
and then started again with this dialog.

## Consequences and checks

- Tests on the node: a plan that differs only in the choices is accepted with the capability and refused without it; one that differs
  in anything else is refused either way; an option the manifest no longer has, a policy that refuses acting without asking, and a
  missing confirmation are refused with the start's codes; the saved launch carries the new choices into the next resume.
- Web tests: unchanged choices send the plan as today; a changed choice sends it signed; a node without the capability shows it read only.
- Docs: `docs/specs/protocol.md` (the capability and what `AgentRestart` accepts with it), `docs/ux/main-window.md` (the dialog),
  screenshots of the dialog in both themes, a changelog fragment.

## Built (2026-12-16)

- Node: `agent.restart_choose.v1` (`handshake::RESTART_CHOOSE_V1`, offered by every node). `control/execute.rs` `chosen_again` takes a
  signed plan that differs from the kept one only in `settings`, `launch_options` and `skips_permissions`; the start is checked against
  the kept plan again under its lock, and the launch carries the new choices (`start_reviewed`). Test
  `a_restart_may_choose_its_launch_options_again` (`tests/session_pick_node.rs`): an unknown option, an option that skips permissions
  signed as one that does not, and any other changed field are refused; a chosen option starts the same agent in its conversation with
  it and is kept for the next restart, and taking it off again works.
- Hub: publishes the capability to windows (`PUBLISHED_CAPABILITIES`, now 34 of 48), agreed in `hubcli`.
- Web: `RestartClosed` loads the kind as the machine lists it and shows `Choices` (settings, then **Permissions** with its own
  confirmation); `chosenPlan` sends the kept plan untouched unless a choice changed. The demo window offers it on a closed agent.
  Screens: `docs/ux/screens/restart-choose-{dark,light}.png`.
