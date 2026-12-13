# Evidence audit, M1.5: dispatch spam (T58), the node's handoff store (T62), a window's account choice (T101) and a kind's earlier conversations (T113) and a terminal agent's session file in the Chat view (T132) (2026-12-13)

Round by agent-227, from the coverage table's `none` and `adjacent` rows ([coverage](2026-12-13-evidence-audit-coverage.md)). **Result: one
finding, fixed (T58); no finding for T62, T101, T113 and T132.** T62, T101 and T113 were **read** against their rows' claims and the tests that already
hold them, and nothing was run for them; T132 was **run** (below); the T58 finding has a proof that failed on main and passes after the fix. Each line says which test
holds the claim, so a reader can tell evidence from reading. The tree for the reading is origin/main at `fe43e8577`.

## T58, dispatch spam (ADR-0095)

The row says: one dispatch per task at a time, at most 8 tries a minute per person across all windows, the agent's prompt queue bound, the
board's own limits.

- **The count.** `DispatchRates::admit` (`crates/agora-hub/src/dispatch.rs`, `MAX_DISPATCHES` 8, `DISPATCH_WINDOW` 60 s) keeps the times of each
  person's recent dispatches under the authenticated `Access.user`, drops those 60 s old or older on every call (so the map keeps only people
  who dispatched in the last minute), and refuses the ninth. `prepare_dispatch` calls it for a `TaskDispatch` only and writes `by_user` over
  whatever the client wrote; the window's command handler calls it for every command (`server/commands.rs`, "a dispatch names the person who
  asks"), after the checks that come before it there (a local read's target, a quota group's capability). Held by a test: `dispatch.rs` (`MAX_DISPATCHES` accepted, the next refused, the same
  person again after `DISPATCH_WINDOW`).
- **A client cannot send a flow's give.** A window's `TaskDispatch` with `flow_give` set is never forwarded (`dispatch.rs`,
  `a_clients_flow_give_is_never_forwarded`).
- **Finding F1 (low, fixed in `62fe1d03c`): a transfer was not counted, so the owner could make the hub flood a node.** A window's
  `TaskTransfer` takes its own route (`Route::TaskTransfer`, the unscoped owner's only) and the hub makes the target's `TaskDispatch` itself
  (`server/task_transfer.rs`), so it never passed `prepare_dispatch`: T58's "8 tries a minute per person" did not apply to it. Contract: the
  T58 row and `docs/specs/protocol.md` ("at most 8 tries per minute per person"; "one dispatch per task at a time"). Reachability: the owner's
  window or script, one connection (the handler's 256 in-flight requests were the only bound; the node's own prompt queue of 8 is far away).
  **Proof**, a test on unchanged main (it printed the expected and the actual counts): 300 transfers of ONE task at one claim
  revision, each with its own transfer id, to a target node that never claims: the hub sent the node **300 probes and 300 replacing
  dispatches** (0 refused at once), each issuing a reference kept two minutes. **Fix:** `start` counts the transfer against the person's
  `DispatchRates` as its first statement, every try (a retry too), refusing with the existing `task.dispatch_limited`; a refused one issues,
  writes, probes, sends and claims nothing. After: 8 accepted, 8 probes and 8 dispatches, 292 refused (`a_flood_of_transfers_of_one_task_is_limited_like_dispatches`).
  The window's hand-on error says it in the existing words (`give-refused-limited`).
- **Recorded, not changed (hardening): the reference table evicts across people.** At 1,024 waiting references (`MAX_ISSUED`)
  `DispatchRefs::issue` drops the oldest of **any** person's (agent-42's reading; a model test with one person's 1,034 references evicting
  another's failed on main: "bob's reference was evicted by alice's 1034 references"), so the evicted person's dispatch notice, or a flow's
  give, is lost (their claim stands as a legacy dispatch). Before F1 a flood of transfers filled the table by itself; with the limit one
  person holds at most about 80 references (8 a minute, a dispatch's kept ten minutes), so it is reachable only by many accounts (about 13 or more), which T58 already names as its residual. Narrow fix if it ever matters: evict the same person's oldest first. The model test was not kept (it fails by design).
- **Not looked at:** the node's `agent.queue_full` (8) and the held dispatch dropped after 15 minutes (node side).

## T62, the node's durable handoff inbox (ADR-0109)

- **File names come from no text.** A record's name is `filename(Id)` of the delivery's 16-byte id (`crates/agora-node/src/handoff_store.rs`), joined to
  the store's folder; nothing the hub wrote (summary, refs, task or sender ids) reaches a path.
- **Fill limits.** 1,024 records and 32 MiB (`MAX_RECORDS`, `MAX_BYTES`); both are applied again on reopen, and a record the limits cannot hold is
  set aside as `.rejected`, one that cannot be read now stays in place. Held by tests in the same file: `the_record_limit_applies_on_reopen`,
  `the_byte_limit_applies_on_reopen`, `a_record_numbered_past_the_id_clamp_is_set_aside`, `a_record_that_cannot_be_read_now_stays_in_place`.
- **Not looked at:** the grant check and the run match of a delivery (`mesh.recipient_unknown`), which belong to the mesh route and were read in
  the mail rounds (`2026-12-12-evidence-audit-mail-notices.md`).

## T101, an account chosen from the window (ADR-0134 decision 4)

- **No path comes from a request.** `AccountChoice::from_request` returns an account only for exactly `acct-` and 16 lowercase hex digits (21 bytes;
  the slice after the ASCII prefix is on a character boundary), else `""` (the kind's choice), `none`, or nothing (`invalid`)
  (`crates/agora-node/src/accounts.rs`). The index parser drops a line whose id is not that form, and drops a choice or a strictness record naming no
  account, so an edited index cannot put `../` in a folder name. Held by tests: `bad_names_labels_and_index_lines_are_refused_or_dropped` (a `../../etc`
  id, an unknown choice), `a_windows_account_choice_is_an_id_none_or_nothing`.
- **The folder.** `ready_root` is a real folder and never a link (`a_link_in_place_of_the_folder_is_not_ready`); a confined launch is given only
  `grantable_root` (beside the data folder, never one still inside it); `remove` deletes exactly the id's two possible folders with
  `remove_dir_all`, which does not follow a link inside; `copy_tree` copies links as links. Held by `a_node_with_a_home_keeps_account_folders_beside_its_data`
  and `folders_move_beside_the_data_unless_a_run_uses_them`.
- **Read, no proof, not reachable from a window:** `label_ok` refuses control characters only, so a label may carry a bidi override. A label is set
  by `agora node account add` at the machine (`crates/agora/src/accountcmd.rs`), never by a hub or window command, and the window shows it as text, so
  nobody but the person at the machine can plant one. If a window command ever sets a label, `label_ok` must refuse hidden characters first.
- **Not looked at:** the signed `directory-action-v5` check of the launch (the client-chain rounds), and the probe that reads an account's login
  status (`accounts::status`, `probe_default_login`).

## T113, a kind's earlier conversations (ADR-0154): the session reader and the hidden-character list

- **Reading.** `read_head` (`crates/agora-node/src/session_list.rs`) opens a file with `open_read_no_follow`, refuses anything that is not a regular
  file (a FIFO or a device never blocks it), reads at most `HEAD_BYTES` (64 KiB) in whole lines (a line cut by the head's end is not judged, a
  line that is not UTF-8 ends the read), takes the id and the folder from the file only to compare (the folder is compared as written, never
  looked up) and refuses an id that is not `argv_safe`. `expand_no_follow` follows no link below the store's fixed folder, with at most 5,000
  entries and 5,000 files. Held by tests in the same file: `links_out_of_the_store_fifos_and_hidden_characters_are_kept_out`,
  `an_id_that_could_be_read_as_an_option_is_left_out`, `read_head_never_waits_on_a_fifo`, `a_deadline_ends_the_list`, `titles_are_cleaned_and_cut`,
  `a_pick_is_started_only_when_listed_here_now_and_held_by_no_agent`.
- **Titles.** `clean_title` splits on whitespace, control characters and `agora_core::text::is_hidden`, joins with one space and cuts at the
  title limit; so a title holds none of them. That is only as good as the list, so the list was compared with Unicode 16.0.0 (python3's
  `unicodedata`, no code of the repository run): **every code point of the categories Cf, Zl, Zp and Co is in `HIDDEN`**, and so is every
  Default_Ignorable_Code_Point range (the standard's list written out by hand: U+00AD, U+034F, U+061C, U+115F-1160, U+17B4-17B5, U+180B-180F,
  U+200B-200F, U+202A-202E, U+2060-206F, U+3164, U+FE00-FE0F, U+FEFF, U+FFA0, U+FFF0-FFF8, U+1BCA0-1BCA3, U+1D173-1D17A, U+E0000-E0FFF). No code point of those
  sets is missing. The list is pinned to `hidden-characters.txt`, which the web client is tested against too; a newer Unicode version must be
  compared again when the repository moves to it.
- **Not looked at:** T132's reader of a terminal agent's session file (`session_files.rs`, 2,483 lines: the cost bounds and the check before and
  after every open), and the signed start with a picked id (`directory-action-v6`).

## T132, a terminal agent's session file read for its Chat view (ADR-0168): hostile files through the real reader

Test (`crates/agora-node/src/terminal_chat.rs`, `hostile_session_files_cost_a_bounded_time_and_ring`, kept as a regression test; it writes
each file into a rig, opens the agent and ticks twice, then reads the board). Each case ends within a second or two on a loaded blackview,
the ring never holds more than its entries (500) or bytes, no entry is over the chat cap (16 KiB), and nothing panics:

| File | Result |
| --- | --- |
| a line of 200,000 nested `[` and `]` | read as nothing (the JSON reader's depth limit), 40 ms |
| one line with 100,000 content blocks (2.7 MB) | 256 entries: the "at most 256 pieces a line" claim holds, 0.6 s |
| one assistant text of 8 KiB, 16 KiB, 17 KiB, 100 KiB, 1 MiB, 8 MiB | one entry each, cut to 16 KiB, 40 to 140 ms |
| 2,000 repetitions of bytes that are not UTF-8, NULs, CRLF and a cut multibyte character, between person lines | the good lines are read (500 entries), 65 ms |
| 150,000 tool calls with distinct ids (24 MB) | the ring at 500 entries, 0.7 s |
| 100,000 tool results naming no call (14 MB) | the ring at 500 entries, 0.7 s |

Control: the person lines among the junk and the orphan results are read (500 entries), so the harness reads real files. **Not run:** the link,
FIFO and outside-the-store cases (already held by `a_session_file_that_is_a_link_is_never_read` and `a_session_file_outside_the_kinds_folder_is_never_read`
in the same file), the 4 MiB-a-second rate over a long follow, and the residual the row names (a folder swapped for a link between the two checks).

## Coverage

T58 (one finding, fixed), T62, T101 and T113 (read, with the Unicode comparison above for T113's titles) and T132 (run) are audited by this note; the header counts of the coverage file are 57 audited, 6 tested only, 58 adjacent only, 25 none.
