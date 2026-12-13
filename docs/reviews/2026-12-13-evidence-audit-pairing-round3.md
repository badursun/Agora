# Evidence audit: the pairing handshake on the machine's side, T12 T31 T33 T85, round 3 (M1.5, 2026-12-13)

Scope 1 of `2026-12-13-evidence-audit-coverage.md`, last slice. **Read only: no proof was run and no finding is claimed.** Rounds 1 and 2
(`...-pairing-proxy-round1.md`, `...-pairing-round2.md`) ran probes; this round did not, and says why per row.

| Row | Claim read | Code and tests that hold it | Result |
| --- | --- | --- | --- |
| T33 | the leaf must carry the dialled name, checked right after the handshake and again after approval | `leaf_names` and `check_delivery` in `agora-node/src/pairing_client.rs` call rustls' own `verify_server_name` (no hand-written name matching to get wrong); tests: `the_leaf_must_name_the_dialled_host_before_anything_is_sent`, `a_leaf_for_another_name_or_from_another_ca_is_name_unverified` | holds; a probe would test rustls, not Agora |
| T31 (machine side) | verifier relaxes only the issuer check; handshake signature still verified; TLS 1.3 only; messages once and in order | `UnchainedLeaf` (private to the module), `the_messages_go_in_order_and_each_once`, `the_owners_answer_is_taken_once`, `a_challenge_of_the_wrong_shape_ends_the_session`; number depends on every input (`the_number_depends_on_every_input`) | holds by reading |
| T31 (hub side) | limits, replay memory, one-shot approval | probed in round 1 (rates) and read in round 2 (`request_on`, `reveal`, `unknown`) | holds; the replay-memory expiry (`was_seen`, 10 minutes) was read, not probed |
| T12 | the reverse-tunnel port is loopback only; `ssh` runs with BatchMode and strict host-key checking | `agora-hub/src/ssh.rs` builds `-R 127.0.0.1:<port>:...`, `BatchMode=yes`, `StrictHostKeyChecking=yes`, each pinned by a test in the same file; `ssh_install.rs` repeats both options | holds |
| T85 | guidance only (never add the hub's CA to a device) | `docs/getting-started.md`, `docs/guides/remote-hub.md`; nothing in code to prove | not testable |

Not read in this slice: the hub's own provisioning of the leaf's names (T33's hub half, spec section 15), and the real-TLS integration tests
`crates/agora/tests/pair_*.rs` beyond their names. A later round can run them under a mutation (`names_missing` off) to see them go red.

Scope 1 is therefore: one hardening fix (T32, `ee91f500a`), probes held for T18, T31 limits and T43, the rest read.
