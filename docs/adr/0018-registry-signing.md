# 0018. Adapter registry and signing
Status: Accepted
Date: 2026-11-06
Accepted: 2026-11-07

## Decision
- The registry is a static, versioned index (served over HTTPS, mirrorable) listing manifests and adapter packages.
- Every package is signed with an Ed25519 publisher key; the index pins publisher keys (trust on first use,
  with an official key for first-party packages).
- Hubs can run a private registry and allowlist publishers.
- Nodes verify signatures before installing or running adapters; adapters run with the node's user privileges,
  so installing third-party adapters requires explicit user approval.

## Consequences
New agent support ships without a binary release, and a compromised mirror cannot inject code.

## Additions
- Publisher keys can be rotated and revoked; the index carries a signed revocation list.
- The index is versioned and signed with expiry, and nodes reject an index older than the one they last saw (rollback protection).

## Implementation status
`agora-adapters::registry` verifies a signed index (root key pinned by the node, version and expiry, rollback refusal) and
packages (SHA-256 against the index entry, detached Ed25519 signature under the listed publisher, revoked publishers refused).
Signed data is the exact bytes of the envelope's `payload` string, so there is no canonicalization. Not yet: fetching, caching,
the install step with the user's approval, key rotation flow, and the revocation list as a separate signed document.

## Status of the build (2026-12-13, t-6776)

Corrections to text above, found by the ADR sweep 0001-0099 (`docs/reviews/2026-12-12-adr-sweep-0001-0099.md`); no decision is changed.

- "Not yet: fetching, caching, the install step with the user's approval" is built by ADR-0044. ADR-0044 decision 6 narrowed the key rotation flow and the separate revocation list (a revoked flag in the index; rotation is a new publisher entry).
- "Hubs can run a private registry and allowlist publishers": the allowlist is not built.

## Amendment (2026-12-13, t-6775)

Decided 2026-12-13 (maintainer: 'hepsi önerdiğin gibi, 39 ve 47 hariç'), option B ([seventh round, item 32](../backlog/decisions.md#decided-waiting-on-the-build)).
The pinned root key, the signed publisher list (with `revoked`), and a private registry's own `registry-url` and verification root key are the publisher controls; no additional allow-list is added.
