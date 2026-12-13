# Evidence audit: pairing secrets in `Debug` output, round 2 (M1.5, 2026-12-13)

Scope 1 of `2026-12-13-evidence-audit-coverage.md`, T32 slice. Contract: threat-model T32, "the types that hold them print without them
(`Debug` is written by hand)"; the commitment is listed among the secrets.

## Finding F1 (low, latent): `pairing::Commit` derived `Debug`

`Commit` (a `PairRequest`'s commitment, name, os, version) derived `Debug`, so `{:?}` printed the 32 commitment bytes. Nothing prints it
today (no `{:?}` of it in `pairing_net.rs`), so this is a deviation from the stated contract that a later log line could turn into a leak,
not a leak now.

- Proof (red on current code): `pairing::tests::a_request_prints_without_its_commitment`: the public name prints (control), the
  commitment (as numbers or hex) does not, in `{:?}` and `{:#?}`. With the derive restored: FAILED at `pairing.rs:1178`.
- Fix: a hand-written `Debug` showing `<hidden>` for the commitment, as `Card` and `Issue` do. No behaviour, wire or API change.
- After: `cargo test -p agora-hub --lib pairing` 63/0, fmt, clippy `-D warnings` clean.

## Read and fine

`Card`, `Issue`, `Pairing` and `Number` have hand-written `Debug`; `Reveal`, `Exchange`, `Delivery` and `Wanted` have none;
`Verified` derives `Debug` but holds only certificates and the CA fingerprint (no private key); `pairing_net.rs` audit rows carry names,
action, outcome code and certificate serial only.

## Still open in scope 1

The handshake over real TLS: T31's binding of exporter, leaf and CSR, T33's name check, T85, T12's tunnel.
