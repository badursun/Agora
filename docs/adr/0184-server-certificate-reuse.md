# ADR-0184: Reuse a valid server certificate on hub restart

Status: Proposed
Date: 2026-12-14

## Context

In #1293 a browser loses its certificate exception during a fleet update. The window waits while the other machines remain on their previous version.

## Decision requested

Amend ADR-0085 to load the private server pair on restart only after checking owner-only storage, key match, current issuing authority, server usage, exact configured names and remaining lifetime outside the existing renewal window. Otherwise issue a fresh pair. Persist rotations atomically. Preserve live renewal, explicit rotation and browser verification. Never store a browser exception.
Keep the updating window polling during a temporary disconnect. Offer a separate tab for the same origin so the person can diagnose connection or certificate errors without leaving the running update.

## Consequences and checks

Test unchanged restarts, changed names or CA, mismatched files, expiry, an interrupted rotation and a multi-machine update after reconnect. Existing explicit external certificate configuration stays authoritative.
