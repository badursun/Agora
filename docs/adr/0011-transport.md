# 0011. Transport: WebSocket over TLS first, QUIC later
Status: Accepted
Date: 2026-11-06
Accepted: 2026-11-07

## Context
Nodes connect outbound from networks we do not control (corporate proxies, hotel Wi-Fi). Browsers can only
speak HTTP/WebSocket. QUIC offers better multiplexing and connection migration but is blocked on some networks.

## Decision
- One logical connection per peer, carrying multiplexed streams with stream ids, per-stream flow control,
  and priorities (control > approvals > events > terminal output > file transfer).
- Transport v1: WebSocket over TLS (mTLS for nodes). Works through proxies and in browsers.
- QUIC added later as an advertised capability, with automatic fallback to WSS.
- SSH bootstrap uses the same framed protocol over the SSH channel's stdio.

## Consequences
- The framing layer is transport-agnostic and must not assume WebSocket semantics.
- Head-of-line blocking on WSS is mitigated by priorities and small terminal chunks.

## Status of the build (2026-12-13, t-6776)

Corrections to text above, found by the ADR sweep 0001-0099 (`docs/reviews/2026-12-12-adr-sweep-0001-0099.md`); no decision is changed.

- SSH bootstrap became a reverse tunnel in ADR-0032 (and ADR-0034); the line above that says SSH uses the framed protocol over the channel's stdio describes the first design. QUIC is deferred by measurement (roadmap M7.11).
