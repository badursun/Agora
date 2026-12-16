# 0191. Follow a conversation the person switched to in the terminal (fork, amends ADR-0179)

Status: Accepted
Accepted: 2026-12-16 (the owner: "uygundur")
Date: 2026-12-16

## Context

Issue #1285: when the person types `/clear` (a new conversation) or `/resume <other>` in an agent's terminal, the agent's run keeps
its first session id. ADR-0179 refuses a report that names another session and flags `agent.session_mismatch` once per run, so a
restart later resumes the old conversation, not the one the person was in.

## Decision (proposed)

The node follows the switch when all of these hold, and refuses it as today otherwise:

1. the report comes from the agent's own authenticated hook of this run (not from the mesh, not from another agent);
2. the named session's file is in the kind's session store for the agent's folder (the `[sessions]` listing finds it) and was
   written after the run started, or is one the listing offers for that folder;
3. no other agent of the node holds that session.

Then the run's ledger entry takes the new id (the old one stays in its history), the agent's resume uses it, and the window gets
the usual `AgentSessionReported`. One `agent.session_switched` notice says it, instead of `agent.session_mismatch`.

## Amendment (the owner, 2026-12-16)

If following a switch on every report costs too much, the node may look once a minute (a one-minute tick) for a newer session of
the agent's folder that passes the checks above, instead of on each report.

## Consequences

Amends ADR-0179's refusal; no schema change beyond a notice key. Tests: `/clear` followed; `/resume` to a folder's other
conversation followed; a session of another folder, one another agent holds, or one named by a non-hook source refused.
