# Evidence audit: the signed agent sign-in (T97) and the account folder (T94), round 4 (M1.5, 2026-12-13)

Scope 2 of `2026-12-13-evidence-audit-coverage.md`. **Read only, no proof run, no finding claimed.** agent-42 read T89 and T129, agent-227
read T101; T87 is macOS-only and was not read here.

## T97: `Grants::agent_sign_in` (`agora-node/src/grants.rs`), `agora-protocol/src/sign_in.rs`, `grants/nonce.rs`

Read against the row's claims:

- The signed bytes (`signed_message`) bind node id, agent id, method id, the method hash (lowercase hex), nonce and expiry, each as a
  length-prefixed field (`F(x)` = decimal length, `:`, bytes), so two different tuples cannot give the same bytes.
- Expiry: refused when `expires_at_ms <= now` or more than 10 minutes ahead. A device limited to some projects is refused after the
  signature check (`auth.forbidden`), so only a trusted device learns that it is limited. A grant never stands in for the signature.
- The nonce is spent only after the signature verified, so an unsigned call cannot burn one. The spend key is `device:nonce` with a
  32-character nonce, so keys of two devices cannot collide; the store is kept across a restart (a file, at most 2 MiB, refused when
  unreadable) and holds at most 4096 live nonces.
- Whether the method hash is that of the method the node announced is the pending sign-in's own check (not read here).

Noted, not a finding: this check, like about fifteen others in `grants.rs`, accepts a nonce in any hex case, while
`signing::nonce_ok` (used by the flow, team-grant and start-grant checks) wants lowercase "so one value has one spelling". It cannot be
used to replay: the signature covers the nonce's exact spelling, so another spelling needs a new signature from the trusted device. Only a
device that signs one value in two spellings could spend it twice. Left as it is.

## T94: the account's folder for a confined agent

Not read in this round: its proof is a real Landlock or macOS or Windows grant (`a_confined_agent_gets_its_own_account_folder_...`,
`confined_account_folder.rs`), which a fixed-seed probe cannot replace, and the move-at-start step needs a crash test. Open for a round on a
machine with the right kernel.

## Open in scope 2

T94 (above), T87 (macOS), and the pending-sign-in half of T97 (`sign_ins`, the 15-minute end, the reserved id).
