# Evidence audit: the detection-rule list (T6) and the held-work notice (T137), 2026-12-13

M1.5 whole-system rounds, by agent-42 on gmktec, as agent-224 asked ("T137: the small core fix; then T6 as an audit round").

## T137: one finding, fixed (044182701)

- **F1 (low, input-handling): a path's hidden characters reached the notice unescaped.** The row says a notice's paths have control
  characters escaped; `agora-core` `held.rs` `listed()` escaped `char::is_control` only, so a file name holding U+202E (right-to-left
  override) or U+200B (zero-width space) went into `first_paths` as is, and a window or agent read it reordered or with a gap, not as
  the name held (titles get `text::visible`'s treatment for the same reason). Fix: `listed()` also escapes `text::is_hidden`
  characters. Proof, red then green: `held::tests::a_listed_path_has_its_hidden_characters_escaped_too` (red: the names unescaped; the
  control: an ordinary accented name and an emoji pass through). Gate: fmt, clippy `-D warnings` agora-core and agora-node, agora-core
  137/0, node lib `held_watch` 8/0, check-docs. Row, `protocol.md` and a changelog fragment updated.
- Read without a proof: the 10 paths, 200 bytes (cut on a character boundary after the escape), 2,000 kept and the counts in
  `agora-core/src/held.rs`; the notice body is data only (`held_watch.rs` `notice_body`).

## T6: no finding

The list's contract, read against `agora-adapters/src/rules_update.rs`, `agent_install.rs` (`keep_rules_list`, `keep_signed`) and
`agora/src/update.rs`:

- **Signature and namespace.** `verify_rules_list` checks the size (256 KiB) first, the SSHSIG under `agora-detection-rules` second,
  and parses third; the integration tests sign with the real `ssh-keygen`, and cross the agent list's namespace and another key.
- **Only up, a day ahead at most, unexpired.** `now >= expires` is expired; `version > now + MAX_AHEAD` is future; `version < record`
  is a rollback (an equal version is kept again). `keep_signed` reads the record again under the install lock, so a list checked
  against an older record is refused when a newer one was recorded meanwhile; a failed record write puts the earlier file back;
  `kept_rules_list` checks again at every load.
- **Replace only the rule sections.** `apply` removes exactly `detection`, `anchor` and `rules`, refuses any other key in
  `rules_toml` (`NotRuleSection`), and a `Rule` holds a state, a priority, a region and match conditions with `deny_unknown_fields`:
  no action, no command and no key to type, so a list cannot change what starts a program, writes a file or types. `min_engine` can
  only go up; `newer_dotted` fails closed (a non-number or a part over `u64` is "not newer").
- **Off by default.** `manifests.updates` is read only from the node's own policy file; `on` or `true` turn it on and a typo (`yes`)
  keeps it off (existing test); `agora update` writes nothing with it off.
- Residual, as the row says: the one key signs the program and the rules; a same-version list re-signed by it replaces the kept one.

## Not covered

T6's other half (signed agent packages, the install approval, the private registry, ADR-0018) is a larger sweep and has its own audits
(`2026-12-03-t832`, `2026-12-04-t948`); not repeated here.
