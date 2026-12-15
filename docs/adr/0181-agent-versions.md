# ADR-0181: Show the selected program and update evidence per machine

Status: Accepted
Date: 2026-12-14

## Context

Issues #1292 and #1294 need the version actually selected by the machine. The package list alone cannot supply it. This extends ADR-0166 item 6 and ADR-0087.

## Decision

Add a negotiated version report keyed by machine and kind with installation source, optional detected version, check support, last check time, outcome and optional offered version. Only a successful explicit check can establish current or available. Use the existing authorised updater path. An unsupported or failed check never implies current. Invalidate results on a program change.
Show both versions before replacing a personal installation, warning on a known downgrade. A batch limited to known updates uses fresh plans and the existing signatures.

## Consequences and checks

Old nodes show unknown values. Test unmanaged and managed copies together, stale checks, unsupported versions, failures and machines with the same kind at different versions.

## Node query (t-7239)

The hub routes `AgentVersions` only from the unscoped owner and only to a machine that negotiated
`agent.versions.v1`. The query is `CommandRequest` 229 and its answer is `CommandOk` 109. The fields
named in the original proposal were already published for other commands. The node answers from its cache
and refreshes on a worker. It resolves the
selected program through the same lookup as the kind list. Managed versions come from the installer
record. Personal versions come from the manifest's version probe when the node permits it. The node
keeps the previous successful update and the latest explicit check separately. A failed check or
changed program cannot establish that the installed version is current.

## Machine page (t-7288)

An owner's machine page requests the version report when opened and after an updater finishes on
that machine. Each installed agent shows its detected version, the last explicit check and the last
successful update. Values without evidence are unknown, including on an older machine that refuses
the query. The window retries a refreshing report for a bounded time.
