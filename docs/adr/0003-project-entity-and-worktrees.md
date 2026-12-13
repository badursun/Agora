# 0003. Project as the top-level entity; worktree per agent
Status: Accepted
Date: 2026-11-06

The default-isolation choice and identity rules below are superseded for the new launch flow by
[ADR-0052](0052-agents-run-in-selected-directories.md). Published `AgentStart` retains its original behavior.

## Context
The window is organized by project. One project can have several agents of different or the same kind,
possibly on different machines, and each agent's changes must be reviewable separately.

## Decision
- A project is identified independently of machine: normalized remote URL + root commit hash.
- Each agent runs in its own git worktree and branch by default. Shared worktrees are opt-in and use leases.

## Consequences
- Per-agent diffs and attribution come from git, not from guessing.
- A merge/review flow is needed in the client.
- Non-git directories are supported as L0 terminals but without per-agent change tracking.

## Status of the build (2026-12-13, t-6776)

Corrections to text above, found by the ADR sweep 0001-0099 (`docs/reviews/2026-12-12-adr-sweep-0001-0099.md`); no decision is changed.

- The Status line says only Accepted, but the header above names ADR-0052 as superseding the default isolation and the identity rules for the new launch flow.
