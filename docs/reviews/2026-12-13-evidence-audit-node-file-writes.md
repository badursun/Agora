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

## Not yet looked at

T72's claim stamps and stale-claim release, `git::keeps_work` against a rewritten `.gitignore`, T128's `ref_paths.rs` walk on Windows
reparse points, and the move/copy across volumes of T133.
