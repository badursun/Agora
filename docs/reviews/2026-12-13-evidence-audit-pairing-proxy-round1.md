# Evidence audit: pairing limits, passkey challenges and the remote proxy, round 1 (M1.5, 2026-12-13)

Scope 1 of `2026-12-13-evidence-audit-coverage.md` (pairing, TLS, remote proxy: T12 T18 T31 T32 T33 T43 T85), **first slice only**.
Contract read: the threat-model rows above. Code read: `crates/agora-hub/src/proxy.rs` (all non-test code), `passkey.rs` (`Challenges`),
`pairing.rs` (`PairLimits`, `request_on`, `reveal`, `unknown`), `password.rs` (`Client::bucket`).

## What was checked

Fixed-seed property sweeps (no clock, no network, no real token), run in an export on top of main (`cargo test -p agora-hub --lib`):

| Probe | Claim | Result |
| --- | --- | --- |
| P1, 200 000 random file texts (5 352 valid) | T43: whatever `ProxyTrust::parse` accepts has 1 to 4 checked public names, at most 4 proxy addresses, none unspecified or multicast, no loopback name, and `parse(render(x)) == x` | held |
| P2, 100 000 random request heads (two `Host`s, odd `Origin`s, odd carried addresses) | T43/T27: a `Direct` verdict needs a loopback `Host`, no carried address, one `Host` and no public `Origin`; a carried address is never loopback or unspecified | held |
| P3, 200 000 challenge requests from 200 address buckets (v4 and /64) | T18: under 256 distinct buckets a waiting passkey challenge is never evicted | held |
| P4, 200 rounds of 400 pairing admissions in under a minute | T31: at most 3 per address and 10 hub-wide pass per minute | held |

## Findings

None reproduced. Two first runs of P3 and P1 failed, both from the probes' own mistakes (more than 256 distinct buckets, which T18 already
names as the residual; a sweep too sparse to reach the accepting side). They were fixed and the unchanged claims then held. No fix, no
regression test promoted (nothing to promote).

Noted, not findings (no trust or limit is widened):
- `ProxyTrust::new` counts hosts before removing duplicates (5 identical `host=` lines are refused) but proxies after (5 identical
  `proxy=` lines are accepted and kept as one). T43 says "at most 4 addresses".
- A client with no known address shares one rate-limit bucket (`0.0.0.0`) with every other such client, so behind a proxy that sends no
  address, those clients compete for 4 waiting challenges.

## Not covered by this slice (still open in scope 1)

The pairing handshake itself (T31's exporter/leaf/CSR binding, T32's secret handling in logs and audit rows, T33's name check over real TLS,
T85, T12's reverse tunnel). Those need the certificate library and a real TLS session; they are the next rounds. The probes are not kept in
the tree.
