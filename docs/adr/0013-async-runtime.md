# 0013. Async runtime
Status: Accepted
Date: 2026-11-06
Accepted: 2026-11-07

## Decision
Use tokio for networking, timers, and orchestration in node and hub. PTY read loops run on dedicated OS
threads that hand bytes to tokio through bounded channels, so a busy terminal cannot starve the runtime.
`agora-core` stays runtime-free.

## Consequences
Hot paths are isolated and measurable; the domain model remains testable without async.

## Status of the build (2026-12-13, t-6776)

Corrections to text above, found by the ADR sweep 0001-0099 (`docs/reviews/2026-12-12-adr-sweep-0001-0099.md`); no decision is changed.

- The node's supervisor and control socket run on OS threads; tokio is used in the node only in `uplink_client.rs`, `pairing_client.rs` and `hub_notify.rs`. The hub runs on tokio.
