# ADR-0180: Report whether a message can wake the recipient

Status: Proposed
Date: 2026-12-14

## Context

Issue #1286 reports delivery with no wake even after a leader was chosen. The current reach estimate lacks sender and first-turn context.

## Decision requested

Amend ADR-0147 C for direct messages from the bound leader of a project to a continued conversation. Allow that one case before its first turn, preserving every other local wake check. Recheck leadership and local policy at delivery. Prefer standby and hook delivery under ADR-0175. Never inject twice.
Use one node decision for reach, dispatch and logging. Report delivery separately from wake eligibility. Add a negotiated result with pending, woken or unread and a bounded reason (no leader, different leader, first turn, busy, local policy or unknown). Show the owner the same reason beside unread mail. A remote estimate with no current evidence stays unknown.

## Consequences and checks

Exercise local and shared projects, a leader change in flight, a fresh conversation, reconnect, active typing, disabled wake and a hook racing the terminal. Older peers keep ordinary delivery.
