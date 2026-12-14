# ADR-0181: Show the selected program and update evidence per machine

Status: Proposed
Date: 2026-12-14

## Context

Issues #1292 and #1294 need the version actually selected by the machine. The package list alone cannot supply it. This extends ADR-0166 item 6 and ADR-0087.

## Decision requested

Add a negotiated version report keyed by machine and kind with installation source, optional detected version, check support, last check time, outcome and optional offered version. Only a successful explicit check can establish current or available. Use the existing authorised updater path. An unsupported or failed check never implies current. Invalidate results on a program change.
Show both versions before replacing a personal installation, warning on a known downgrade. A batch limited to known updates uses fresh plans and the existing signatures.

## Consequences and checks

Old nodes show unknown values. Test unmanaged and managed copies together, stale checks, unsupported versions, failures and machines with the same kind at different versions.
