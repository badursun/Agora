# Evidence audit: the strings every snapshot carries (T10, G020), 2026-12-13

Scope (M1.5 whole-system, agent-224's order): T10's contract, "an agent's rows that every window's snapshot carries whole are short (G020:
a lease path 1 KiB, an agent's lease paths 32 KiB together, a task title 512 bytes)". By agent-42, in an export, on gmktec. Mesh code is
read-only here: no finding, so no fix.

## Method

A fixed-seed property sweep (`broker/fields.rs`, `every_string_a_snapshot_carries_stays_within_its_bound_under_a_fixed_seed_sweep`): 4,000
mixed calls of `task_create`, `task_create_subtask`, the owner's `edit_board` create, change and finish (Send to review), `give_back`,
`task_claim` and `lease_acquire`, with strings of 0, 1, 31 to 33, 127 to 129, 200, 511 to 513, 1,023 to 1,025 and 2,560 bytes built from
ASCII, 2-, 3- and 4-byte characters, NUL, a zero-width space, a right-to-left override, line breaks, tabs, slashes, backslashes, dots and
`ß`, uniform or mixed. After every call each stored row is checked (title 512, detail the body limit, summary the body limit, labels at
most 8 of 1 to 32 bytes with no control or hidden character, a release reason 512; every live lease path 1,024 bytes, the agent's lease
bytes 32 KiB and count 256), and a refused `task_create` must leave the board as it was. The test also asserts the sweep reached each
accepting path (counts) and the title limit itself, so a pass cannot mean nothing ran. Mutation: the title check in `validate_task`
loosened by 1,000 bytes makes it fail.

## Result: no finding

The bounds held on every entry point reached. Read, with the reason each holds:

- **Title (512).** `validate_task` (agent create, subtask, review task) and the owner's create and change check the text after
  `visible()` has turned hidden characters into `\u{..}` escapes (up to five times as long), so a stored title never exceeds the limit; a
  short title of NULs is refused as too long, which is the safe side, not a hole.
- **Lease path (1,024) and bytes (32 KiB).** `lease_acquire` checks each raw path, and the call's raw bytes plus what the agent keeps.
  `normalize` only drops or merges parts and turns `\` into `/`, so the stored path is never longer than the counted one.
- **Labels (8 of 32).** One check (`labels`) for the owner's edits and an agent's fields; control and hidden characters refused.
- **Release reason (512)**: `give_back` re-checks after `visible()`. **A person's Send to review note** is checked at 512 before
  `visible()` and not after, so the stored summary can reach about five times that (the sweep saw 815 bytes); it stays within the body
  limit that every other summary has, and nothing reads it as a 512-byte field. Left as it is; if the spec ever calls it a 512-byte
  stored field, `give_back`'s second check is the pattern.
- **Promotion** (`board/promotion.rs`): title, detail, summary and refs are checked against the same `Limits` before the rows are
  imported; leases go through `lease_acquire`, so its bounds apply.

## Not covered

- The hub's projection of a node's `LeaseGranted` and `TaskChanged` events (`projection.rs`) takes what an authenticated node sends
  without its own bound. A node's broker has checked it; a compromised node is the node-trust model's case (T3, T4), not this row's. Noted.
- `import_tasks` and `import_leases` (a store's restore) trust the store; the hub and node write them from validated rows. A store
  from before G020 may hold a longer title, which is shown whole. Noted, no proof.
- The other T10 half, runaway mesh loops and message rates, is not looked at here.
