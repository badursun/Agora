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

## Round 2: the message-rate and count half (runaway loops), no finding

A fixed-seed model sweep (`broker.rs`, `the_rate_and_count_limits_hold_against_a_model_under_a_fixed_seed_sweep`): 6,000 calls of
`send_message`, `ask`, a remote machine's `deliver_remote` (40 senders on two machines) and task creation, on a clock of bursts, gaps
under 2 s and window-long gaps, with small limits (5 posts, 5 tasks, 2 open asks) so each limit is reached. After every call, against
a log of the accepted calls: no sender more than `messages_per_window` posts within the window ending at that call (a remote sender's
too), no machine more than `messages_per_window * MACHINE_POSTS_IN_AGENTS`, no agent more than `tasks_per_window` tasks, no agent more
than `max_open_asks` open asks; and each kind of call reached more than 20 accepted and more than 20 refused. Held. Mutations: `>=`
loosened to `>` in `check_rate` (red at round 27) and in `check_machine_rate` (red at round 688). Read: `check_rate` and
`check_machine_rate` count a refused post against neither; `sweep_rates` drops idle senders and machines once a window, so a name
seen once is not kept for good; a clock that moves backwards only keeps a sender limited longer (the saturating subtraction).
