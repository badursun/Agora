# Evidence audit: hub data and settings that touch the person, round 1 (M1.5, 2026-12-13)

Scope from [the coverage table](2026-12-13-evidence-audit-coverage.md): T24, T28, T50, T70, T120, T122, T139, T144, T145, plus the clone
address of T133, which the node-file-writes round ([note](2026-12-13-evidence-audit-node-file-writes.md), agent-42) had read but not probed
against git. Rules of the evidence-audit task: a defect only with a proof that
fails on current code against a cited contract, the narrowest fix, a second proof, and the proof kept as a regression test that was seen
failing first. Audited at `origin/main` ea4ca113f with git 2.53.0, OpenSSH 10.2, Rust 1.99.1, Python's Unicode data 16.0.0.

## Result in one paragraph

Two confirmed findings (both low). F1 (T139): the Clipboard tab's secret detector misses several shapes of keys and passwords that its own
contract names; fixed with a test that was red first. F2 (T70, round 2): a program name longer than 15 bytes is never matched on Linux, so
the one registry kind with such a name was never recognised in a plain terminal; fixed, with a real-process proof. Every other claim checked held, and the two probes with an independent oracle (the clone
address against real git, the machine display name against Unicode's own categories) found no gap. Not every row was examined to the same
depth; the table says what was done for each, and what was not reached.

## What was checked, row by row

| Row | Claim looked at | How | Result |
| --- | --- | --- | --- |
| T133 | An address the node clones from can run no command and reaches the host it names (`https://`, `ssh://`, scp-like, `owner/repo` only; never `file://`, `ext::`, a leading `-`, userinfo) | **Differential against real git.** A generated corpus of 5,647 addresses (one factor at a time from a plain base over 11 users, 22 hosts, 11 ports, 26 paths and the three forms, 2,500 fixed-seed combinations, 56 GitHub short forms, 41 hand-picked hostile ones: `ext::`, `fd::`, `--upload-pack`, `-oProxyCommand`, `[ext::sh]:p`, backslashes, NUL and newline, `ssh+git://`, userinfo tricks). `clones::parse_address` accepted 622 and refused 5,025. For each accepted one, the real `git clone` ran with the node's own protocol settings against a stub ssh that records its argv and a local proxy that records the `CONNECT` line | **No harmful mismatch.** In all 622, git invoked ssh (or connected) for the host the node derived; no option, `ProxyCommand` or extra argument reached ssh. Two harmless classes: an ssh port above 65535 (git leaves `host:port` glued together, so nothing is reached) and curl's short numeric hosts (`https://127.1/x` connects to 127.0.0.1, `1.2.3` to 1.2.0.3; the node's `host` field, which only feeds `git.clone_auth`, keeps the short form). The row promises no host policy, so the second is an observation |
| T145 | A machine's display name has no control or hidden character | Every Unicode scalar value against the category data: each Cf, Zl, Zp and Co character, and 53 listed Default_Ignorable code points, is in `agora_core::text::HIDDEN` or a control | No gap with Unicode 16.0 data. `HIDDEN` is pinned to a Unicode 17 file; 17's additions were not checked |
| T144 | Only the unscoped owner forgets a machine; one that is connected is refused; `refuse_return` revokes its certificates | Read `forget_node` and the node link's open path: the hub lock is held across the offline check, the revoke and the emit, and the link checks its certificate again right before it is recorded online and while it is open (`still(valid)`) | No gap found by reading. Not run |
| T120 | A machine's missing folders reach the owner's full window only, capped | Read `redact_account`, `filter_view` and `missing_projects_kept` (the cap keeps the first 64, drops an empty or over-long one, and is idempotent) | Holds by reading; the scope tests name each path (`scope.rs`, `server.rs`) |
| T24 | A metrics token reads only the metrics, never starts a session, is revocable, and its wrong tries count toward the lockout without clearing it | Read the claim against the named tests: `only_the_owner_reads_the_hubs_metrics_…`, `a_metrics_token_reads_the_numbers_until_it_is_revoked_or_expires`, `a_metrics_token_reaches_nothing_but_the_metrics`, `wrong_bearers_on_the_metrics_path_count_toward_the_lockout`, `a_valid_metrics_token_does_not_clear_the_failures_of_wrong_tries` | Each claim has a test; not rerun |
| T50 | A usage file gives bounded numbers only: percentage clamped, an impossible reset time dropped, the window named from its length, one event per window every 5 s, a bounded table | Read `QuotaRaw::bound` and `QuotaGate` against `usage_quota.rs` and `usage.rs` tests | Holds. One observation: the 30-window bound is shared by every tool, so a hostile file of one tool can evict another tool's `minutes:` windows (never `five_hour` or `seven_day`); the cost is one repeated event, no wrong number |
| T28 | A launch-setting value is one plain token | Read `valid_setting_value`: ASCII letters and digits first, then `. _ : / @ + -`, at most 128 | Holds by reading |
| T70 | A manifest's `[process] names` are file names, and a plain terminal's foreground program is matched against them exactly | Read `foreground_names` (1 to 64 bytes, no separator, space, control or hidden character, at most 8); then the matcher, with a real process | The names hold; the matcher has **finding F2** below |
| T122 | An activity line reaches only the windows that see its agent, memory only | Named tests: `an_activity_line_reaches_the_windows_that_see_its_agent_and_no_other`, `an_agreed_link_carries_activity_lines_and_takes_them_away_when_it_ends` | Not examined further |
| T139 | A secret-looking copy is never sent on its own; a put goes only to a device set this device checked | Secret detector probed with a corpus of 38 shapes and 7 ordinary texts; `share` and `loadDirectory` read against the hub's `put` check | **Finding F1** below; the second part holds, see Observations |

## F1 (low, T139): the secret detector misses shapes its own contract names

**Contract.** `apps/web/src/net/secretText.ts` says it decides "whether a copied text looks like a secret (a key, a token, a password)" so
the Clipboard tab masks it and never sends it to the person's other devices by itself; T139 lists "provider key prefixes, PEM blocks,
`password`/`token`/`key` assignments, long random-looking words". The comment says it is a guess, never a guarantee, and that it errs toward
masking.

**Proof, on current code** (`secretText.test.ts`, first test, red before the fix): each of these returned `false`:
`sk_live_…` and `rk_live_…` (a Stripe secret and restricted key: a provider prefix the list lacks while it has OpenAI, GitHub, GitLab, Slack,
AWS, Google and npm), `hf_…` (a Hugging Face token), `-----BEGIN PGP PRIVATE KEY BLOCK-----` (armoured like a PEM block, but ends in BLOCK,
so the PEM pattern missed it), `Authorization: Basic …` (the assignment pattern knew `Bearer` only) and a password in an address's userinfo
(`postgres://admin:s3cr3tpass@db…`, `https://user:hunter2@host/x.git`). The same run showed no false positive among 7 ordinary texts.

**Fix** (the narrowest: four alternatives in two regular expressions and one new pattern). The Stripe and Hugging Face prefixes,
`PRIVATE KEY BLOCK` in the PEM pattern, `basic` beside `bearer`, and a userinfo pattern with no slash before the `@`, so a port, a path or an
`ssh://git@host:22/…` is not one. **After:** both tests green; the second test pins what stays unflagged (a port, a path with `@`, ssh and scp
addresses, a database address with no password, prose about passwords and tokens, `-----BEGIN PGP MESSAGE-----`, a publishable `pk_live_`).
Full web vitest 575 files, 5082 tests, green; tsc green.

**Left as it is, on purpose:** a short assignment (`password = hunter2`, 7 characters) and a quoted passphrase with spaces stay unflagged: the
8-character floor is what keeps `the password field is required` unmasked. Masking is a guess; a person who wants one masked sends it with its
own Send.

## F2 (low, T70): a program name longer than 15 bytes is never matched on Linux

**Contract.** ADR-0094 and T70: a plain terminal's foreground program is read as an agent kind by "the executable's file name compared exactly
with installed manifests' `[process] names`"; the system's short name is what `agora_platform::process_name` gives.

**Proof, on current code** (`crates/agora-platform/tests/program_name_cut.rs`, a real process under each name; red before): on Linux the short
name is `/proc/<pid>/comm`, which the kernel cuts at 15 bytes. A process run as `corust-agent` (12 bytes, the control) is `corust-agent` and
matches; one run as `corust-agent-acp` (16 bytes, the registry kind's program name, taken from its ACP launch by `Manifest::program_names`)
is `corust-agent-ac` and does **not**. Of the 50 names the shipped manifests give, that is the only one longer than 15 bytes, so the kind
was never recognised in a plain terminal on Linux.

**Fix.** In `same_program_name`, on Linux, a listed name over 15 bytes is also matched by its exact cut form: a process whose name is exactly
15 bytes and is a prefix of it. A name of 15 bytes or less is compared exactly, as before; Windows and macOS are untouched. **Second proof:**
the same real-process test is green, a unit test pins the edges (not a shorter prefix, not another 15-byte name, no cut for a name that fits),
and with the cut branch switched off both tests are red again.

**Where it is used, and what it lets through.** `same_program_name` has one caller: the supervisor's foreground look
(`supervisor/lifecycle.rs`), which turns the terminal's foreground program into the kind whose screen rules read that terminal
(`RunsInside`). No process is signalled, ended or trusted on it: the process identity the node uses for that (pid, group, start time, boot
and name, `agora_platform::ProcessIdentity`) compares two reads of the same short name with `==` and does not call it. The widened match
admits a different program whose short name is exactly the 15-byte cut of a listed name; that is no easier than before, since any program
can set its own `comm` or name itself as a listed kind (the row's residual), and the mark grants nothing: the shell keeps its kind, id and
policy.

**Not done.** macOS's `proc_name` may also cut long names (its limit differs); not checked, a follow-up line.

## Found on the way: agora-platform's lib tests flaked one run in four

Not a finding of the rows above, but it blocked a clean gate for F2, so it was measured and closed (test-only). On an unchanged main, the
lib test binary failed 6 runs of 25 on blackview, each time with "Text file busy" (ETXTBSY) in one of three tests
(`with_no_cp_the_copy_goes_through_the_copy_step`, `a_running_copy_is_replaced_once_a_new_file_is_renamed_over_its_path`,
`the_profile_folder_keeps_what_is_not_ours_and_what_the_kernel_still_has`): each writes a script or copies a program and runs it at once,
while a fork in a sibling test thread still holds the new file's write descriptor until it execs (the kernel refuses to run a file open for
writing). Fix: `busy::retry`, the retry `doctor.rs` and `agent_install.rs` already use, at the three sites and in the new T70 test. A held-
write-descriptor test is the gated red: the kernel refuses the run (control), the retry waits for the release, and a file never released
still comes back busy after two seconds. After it, a second flake showed (2 runs of 60):
`a_hang_up_is_seen_only_once_the_connection_is_shut` asserts a closed peer at once, but a sibling's forked child holds a copy of the
descriptor until it execs; it now waits up to two seconds for it, and `a_peer_another_process_still_holds_is_no_hang_up_until_it_lets_go`
holds the peer with a real child to show the cause. Result: **0 failures in 60 runs** (and 0 in 25 on two CPUs), from 24 %.

## Observations (not defects)

- `share` (`sharedClipboard.ts`) puts with `directory.membershipRevision` read after the sealing await, while the recipients come from the
  directory read before it, so two copies made at once can name a newer revision than the recipients were made for. The hub's `put` checks that
  the recipients are exactly the enrolled set at that revision (`keys.keys().eq(members.devices.iter())`), so such a put is refused, never
  accepted for a smaller or an unchecked set. For a recipient set that includes an unchecked device, the other directory read would have to
  land between one read's assignment and its caller's continuation, with no macrotask between: not reachable by the transport's timing.
  Left alone; no proof, no fix.
- T133's `Address.host` is the typed host, not what curl resolves it to (see the table).

## Not reached this round

T72 and T128 (the node's file writes) were taken by [agent-42's round](2026-12-13-evidence-audit-node-file-writes.md), which also found and
fixed T133's `.git` folder name (a different part of the row from the address checked here); its "not yet looked at" list is still open.
Not done here either: T122's hub-side pacing (the hub's `take_activity` was read: the node's name comes from the link and an agent is kept only for a running agent of that node; the pacing was not). Nothing here is a statement that these are clean.

## Method files

The clone-address probe (`audit_clone_address.rs`, a test that dumps what `parse_address` does with the corpus) and its oracle script were
kept in the auditor's export (`~/.cache/agt-tests-226/x-audit1/.temp_files`), not committed: the oracle needs git, ssh and a local socket,
which is more than a unit test should depend on.
