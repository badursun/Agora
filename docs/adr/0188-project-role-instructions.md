# 0188. A project's own instructions for each built-in role (fork)

Status: Accepted
Accepted: 2026-12-16 (the owner: "uygundur")
Date: 2026-12-16

## Context

The owner wants each project to say what its leader, developers, reviewers, communications agent and board keeper do there,
edit that text in the window, and have every agent that holds the role read it on top of its system prompt. Today:

- `team_role` returns Agora's built-in instructions for the role (`crates/agora-mesh/roles/*.md`), the same in every project.
- ADR-0185 lets the owner define specialist roles with their own instructions, but never for the leader, and only as a new role
  beside the five, not as the project's text for a built-in one.
- ADR-0182 lets a launch append a signed system prompt, and a role may suggest one on that device; it is per launch and per device,
  and an agent that is already running never sees a change.

## Decision (proposed)

1. Each project's team (the same writer and version as ADR-0155 and ADR-0185) keeps at most one owner text per built-in role,
   leader included: at most 8 KiB, plain text, the same character rules as a specialist's instructions. Setting or clearing it is a
   new `SpecialistRequest` action pair (`role_text_set { role, text }`, `role_text_clear { role }`), owner only, bumping the team
   version. `SpecialistCatalogue` gains `repeated RoleText role_texts`. Schema additions only; older readers ignore them.
2. `team_role` answers `project_instructions` and `project_instructions_author: "owner"` beside the built-in `instructions`, never
   mixed with them, and the built-in text stays. The agent reads both: Agora's first, the project's after it.
3. When the text of a role changes, the team's writer sends each agent bound to that role the same kind of `agora` notice as a role
   change (t-1797364488373121): "your project's instructions for your role changed; call team_role". Nothing is typed into a terminal.
4. The window edits the texts in the project's team panel: one text box per role, with Save, and shows who holds the role.
5. The text never grants a permission, never changes node policy or approvals, and is not a system prompt: it reaches the agent as
   a tool answer and is untrusted owner data like a specialist's instructions.

## Consequences

Needs the owner's schema OK, fixtures for the new messages, a projection and checkpoint field, and tests: set, clear, too long, hidden
characters, a non-owner refused, an older node (no field), a notice to each holder and none to others.
