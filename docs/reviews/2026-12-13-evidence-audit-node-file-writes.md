# Evidence audit: node file writes (T72, T128, T133), round 1

2026-12-13, agent-42 (gmktec-ubuntu), M1.5. Scope: `crates/agora-node/src/{workspaces,clones}.rs`, `git.rs`'s ignored-path reads,
`crates/agora-node/tests/clones.rs`. Contracts: threat-model rows T72, T128, T133. Method: the `evidence-audit` skill; a finding needs a
test that fails on current code.

## Confirmed and fixed

- **F1 (T133, input-handling, low to medium): a clone's default folder name could be `.git`.** `parse_address("https://host/x/.git.git")`
  gives the repository name `.git` (the last part without its `.git`), and `folder_name_refusal` refused only an empty name, a
  separator, `.`/`..` and platform-invalid names, so `RepoClone` with no name made `<parent>/.git` and cloned into it; `FolderCreate` took
  `.git` typed. A repository whose tree holds `HEAD`, `config` and `hooks/` would then make that folder a git directory that the person's
  own git reads in the parent folder, and its `config` runs commands (`core.fsmonitor`). It needs a person who pastes an attacker's
  address and a parent folder that is not already a repository, so low to medium.
  Fix: `folder_name_refusal` refuses `.git` in any case (a volume that ignores case opens `.GIT`) and `GIT~1` (its short name on NTFS) with
  the existing reason `refused`. Proof, red before and green after: `tests/clones.rs`
  `a_folder_named_for_gits_own_directory_is_refused_typed_or_from_the_address` (red: the first address is accepted; control: `.github`,
  `.gitignore`, `git`, `my.git`, `.git-keep`, `git~2` still clone).
  Gate: fmt, clippy `-D warnings` agora-node, `--test clones` 15/0, `--lib clones` 8/0.

- **F2 (T133, input-handling, low): a query or fragment in a clone address was taken.** `parse_address("https://host.example/r?token=x")`
  was `Ok` with the url given to git unchanged and the default folder name `r?token=x`, so a token typed into the address reached the
  audit (`RepoCloneFinished` holds the normalized address; the contract says without credentials, and userinfo was the only form
  refused) and the folder name. Fix: `plain_path` refuses `?` and `#` (reason `scheme`, as the other malformed addresses). Proof, red then
  green: `clones::tests::local_option_credential_and_other_addresses_are_refused_with_their_reason` (five new rows: https, ssh and scp-like
  with `?` and `#`; red: `Ok(Address { repo: "r?token=x" })`). Gate: fmt, clippy `-D warnings` agora-node, `--lib clones` 8/0,
  `--test clones` 15/0.

- **F3 (T72, bug, low to medium): an edit git hides was removed with its worktree.** With real git 2.53: edit a tracked file, run
  `git update-index --assume-unchanged f` (or `--skip-worktree`): `git status --porcelain` prints nothing and `git worktree remove`
  without force removes the worktree and the edit. `keeps_work` asked `status` only, so the clean-up, after its grace period, removed it,
  against the row's "any uncommitted change ... keeps it". Tools use these flags too (a local edit of a tracked config file). Fix: `keeps_work`
  also asks `git ls-files -v` and keeps the worktree (`changes`) for any assume-unchanged entry (lower-case tag) and any skip-worktree entry
  whose file is on the disk; a skip-worktree file a sparse checkout left out is no change. Proof, red then green:
  `tests/workspace_cleanup.rs` `an_edit_git_status_cannot_see_is_never_removed` (red: `[Removed]`, the edit gone; control: the sparse
  checkout file is removed as before). Gate: fmt, clippy `-D warnings` agora-node, `--test workspace_cleanup` 31/0, `--lib git` 210/0.
  Not covered: a flag a tool sets on a file git tracks inside a submodule (a checked-out submodule already keeps the worktree).

## Read and not reproduced (no proof, so no finding)

- **T133 address parser** (`parse_address`, `url_form`, `scp_form`, `github_form`): read for userinfo hidden behind `?`, `#`, `\`, a second
  `@`, an IPv6 without brackets, a zone id, uppercase schemes, `::` helpers, a leading `-` in the user, host or path (also after
  `//`), and the default name. Every case is refused or reaches git as a plain host and path; the authority is split at the first `/`
  and any `@`, `?`, `#` or `\` in it fails `plain_user` or `plain_host`. A token in a query string (`https://h/r?token=x`) passes
  `plain_path`; the audit then holds it. Proven afterwards as F2 below.
- **T72 `disposable` and `needed_ignored`**: a folder is judged by its last name only, so a `.env` inside an ignored `dist/` goes with
  it. That is the decided rule (the maintainer, 2026-11-27: the listed folders are regenerable), not a defect.
- **T72 `remove_build_output`, `remove_claimed`, `claim`**: the owner's names are `[A-Za-z0-9._-]`, never starting with `-` or ending
  with `.`, never `.git`; a name is acted on only as the disk spells it at the top, a real folder, ignored by git and tracking nothing.

## Round 3 (reading only, no proof, so no finding)

- **T128 callers' path set** (`create_worktree`, `StartWorktree::unlinked_after`, `delete_branch`): each walks `logs/refs/heads/<branch>`
  before and after the one git command that writes it (and the rollback's deletion the same way); the branch name passes the core's
  branch-name rules first, so no `..` or empty part reaches the walk; `HEAD`, `config`, `packed-refs` and `refs/` are the pin's. The new
  worktree's own `logs/HEAD` is in a folder git creates new. Nothing found; a Windows reparse point still needs WHITE.
- **T133 move and copy** (`place`, `place_one`, `take_back`): every entry is checked free through the held handle before it is moved, a
  move that finds another volume falls back to the handle copy, and a failure takes back what was put. The one gap, an entry an agent
  puts at a name between the check and the rename is taken back with the clone, is the row's own stated residual (the agent's loss).

## Not yet looked at

T72's claim stamps and stale-claim release, `git::keeps_work` against a rewritten `.gitignore`, T128's `ref_paths.rs` walk on Windows
reparse points, and the move/copy across volumes of T133.
