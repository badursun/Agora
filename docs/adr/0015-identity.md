# 0015. Identity and device enrollment
Status: Accepted
Date: 2026-11-06
Accepted: 2026-11-07

## Decision
- **Users:** local accounts with passkeys (WebAuthn), password as fallback. OIDC login in team/cloud mode.
- **Devices:** every node and every client device has its own key pair. A node enrolls with a one-time code
  shown in the window; the hub issues a client certificate (mTLS). Revocation is immediate.
- **User approval keys:** each client device holds a signing key used to sign approvals (see ADR-0020).
- Multi-user from day one in the model; the local hub simply has one user.

## Consequences
No shared secrets in config files; stolen hub credentials do not let an attacker enroll nodes silently.

## Open item (resolve before Phase 4)
Where the browser holds the approval-signing key is decided in the Phase 4 design: a WebAuthn assertion over the approval
digest, or a non-extractable WebCrypto key. The choice must align with the mobile client decision (Q14).

## Status of the build (2026-12-13, t-6776)

Corrections to text above, found by the ADR sweep 0001-0099 (`docs/reviews/2026-12-12-adr-sweep-0001-0099.md`); no decision is changed.

- "Open item (resolve before Phase 4)" is resolved: the browser holds a non-extractable WebCrypto key (ADR-0028 left the choice to the client; `apps/web/src/net/approval.ts`).
- OIDC login in team or cloud mode is Accepted and not built; no roadmap line holds it.
