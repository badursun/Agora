# Project specialists

[ADR-0185](../adr/0185-specialist-roles.md) adds separate messages in
`schema/agora/v1/specialists.proto`. The standalone types and signing format
do not by themselves enable either capability. A client must wait for the
writer to advertise support.

## team.specialists.v1

Only the unscoped owner manages the catalogue. The writer checks project,
current run and team version before changing state. Each successful write
advances the same version as ordinary team edits. Reads return the complete
catalogue to the owner. Change notifications carry only the project, version
and local board node, never instructions. Refresh on reconnect.

A project has up to 32 definitions. A name has at most 48 Unicode scalar
values. Built-in names are reserved. Comparison uses NFKC, maps Turkish dotted
and dotless I to i, lowercases and ignores whitespace, hyphens and underscores.
Instructions are required and fit in 8192 UTF-8 bytes. The base is a built-in
role other than leader. Icon keys are code, check, board, chat, stack, palette,
search, branch, pencil, gauge, flow and files. Readers show a generic badge
for unknown keys.

Create omits the revision. The resulting team version becomes both id and
revision. Edit supplies the exact current pair, retains the id and advances
the revision. Edit and removal clear assignments to the old revision. Assign
and clear name the exact team identity, bound run and revision. The member
must already have the base role. A run exit clears the assignment. A legacy
role command cannot replace a specialist. Grants are independent.

## flow.specialists.v1

Enable requires the usual valid flow statement at the next team version and
a nonempty list of pins sorted strictly by slot. Each pin names a slot bound
to a specific agent. The signing input starts with the ASCII bytes
`agora-flow-specialists-v1` and one zero byte. Append the usual flow message
as one length-prefixed field using the same encoding as the flow message.
For each pin append four more fields in order, the slot, decimal id, decimal
revision and raw 16-byte run id. The signature is in the enclosed statement.

Recheck the exact assignment and live run before dispatch, alongside all
existing permissions, budgets and reviewer independence checks. A stale
pin requires confirmation. Never substitute another member by base role.
