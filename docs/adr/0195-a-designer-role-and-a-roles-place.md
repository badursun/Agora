# 0195. A Designer role, and a Roles place where the owner reads and writes what each role is told (fork)

Status: Accepted (the owner, 2026-12-16: "\"UI/UX Designer\" rolu yaratıcaz. Ayrıca rollerin system promptlarını düzenleyeceğim yeri
bulamadım, sol panelde Roller bölümü yaratıp, rollerin tanımını ve system promptlarını güncelleyebilmemiz lazım")
Date: 2026-12-17

## Context

A project's team has five roles (ADR-0155): Leader, Developer, Reviewer, Communications, Board keeper. Each role comes with Agora's
built-in instructions (`crates/agora-mesh/roles/*.md`, English and Turkish), and since ADR-0188 the owner may add a project's own
text for a role, which `team_role` hands the agent after Agora's. That text is edited in the project's Board → Team tab, under
Specialists, which the owner could not find. The owner also runs agents that design screens and flows, and has no role for them.

## Decision

1. **A sixth role, Designer** (`designer`, `TEAM_ROLE_DESIGNER = 6`), shown as "UI/UX Designer". Like every role it grants
   nothing (ADR-0155 decision 1). Its built-in instructions: work on screens, flows and visual quality against the project's design
   language; show the result to the owner (screenshots in both themes) before it is built; hand implementation details to the
   developers through the board. A node or window that does not know the value shows it as no role, as for any unknown enum value.
2. **A Roles place** in the window's left navigation. It lists every role with its name, what it is for, and Agora's built-in
   instructions (read only: they ship with the release), and, for a chosen project, the project's own text for each role, edited in
   place where the project's team writer takes it (the same `SpecialistCatalogue` change as the Team tab, ADR-0188). The Team tab
   keeps its editor and links here.

## Consequences

- Schema: one enum value, append-only. Every exhaustive match of a role gains the new arm; the CLI accepts `designer`.
- The owner's text stays per project; there is no machine-wide override of Agora's built-in instructions (a later decision if needed).

## Built (2026-12-17)

- `TEAM_ROLE_DESIGNER = 6` in `team.proto`, `Role::Designer` in `agora-core`, every role match in the hub, node, mesh and CLI, and
  the brief `crates/agora-mesh/roles/designer.md` (and `tr/`).
- The window's Roles place (`shell/places.tsx`, `components/RolesPage.tsx`): the side list holds the projects with a team; the main
  area shows, for the chosen project, each role with Agora's instructions (read only, folded) and the project's text with
  Write, Edit and Delete (the role texts of `Specialists`, `about` mode). A window that cannot write the project's team (not the
  owner, or no project with a team) shows Agora's instructions only, and says why. "Who holds which role" opens the project's Team tab.
