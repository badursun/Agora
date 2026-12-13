# Evidence audit: rows that take untrusted input, round 1 (T43, T76), 2026-12-13

By agent-42 on gmktec (agent-224's order: the coverage table's "none" rows that parse bytes from a peer, a file, a URL or a hub message
first). T74, T77 and T84 follow in a later round.

## T76: nested tasks (ADR-0126): no finding

A fixed-seed sweep (`broker/fields.rs`, `subtask_trees_stay_within_their_depth_and_fan_out_under_a_fixed_seed_sweep`): 3,000 subtask
creations with parents that are open, claimed, archived, unknown, another project's, or the root that takes a third of them (so its
fan-out limit is reached), with archives between. After every call: no task more than `MAX_TASK_TREE_LEVELS` (3) deep, none with more
than `MAX_TASK_CHILDREN` (50) children (archived and done ones count), no parent link across projects, and a refused call changes
nothing; it must have reached more than 200 accepted and more than 200 refused. Mutations red: the ancestor walk one step longer
(round 17: a task 4 levels deep) and the fan-out check one higher (round 199: 51 children).

Read, no proof: the hub's two other doors take the same limits. A joining node's rows (`board/promotion.rs`) are leveled in number order
(a parent must be lower, so no cycle, and must be a row of the same join), refusing a parent at level 3 and a 51st child; a restored
board (`board/mod.rs`) walks each parent's ancestry and counts children, and refuses a cycle or a dangling parent whole. The hub alone
publishes a parent link.

## T43: the `remote-proxy` file: no finding

Read against `agora-hub/src/proxy.rs` (`read_from`, `ProxyTrust::parse`, `checked_host`, `judge`): the file is looked at without following
a link, opened with the platform opener, and the handle must itself be a regular file; at most 4 KiB and 32 lines; every line is
`header=`, `host=` or `proxy=` and goes through the command's own checks, a second `header=` line is damaged, a name with a space or a
non-ASCII byte is refused whole (`from_utf8_lossy` can only produce a character `checked_host` refuses), `host=` over 4 is refused before
dedup (the safe side). `judge` and the rest of the request path split the head the same way (`\r\n`), so a bare LF cannot hide a header
from the judge and show it to a second parser inside the hub; after the judge, a WebSocket upgrade goes to a library parser that is
lenient about a bare LF, which needs a non-browser client, and the Origin check protects against browsers. The existing tests cover the
link, FIFO and over-size cases the row names.

## Not covered

T74, T77, T84 (read next). A Windows reparse point for `remote-proxy` needs WHITE.
