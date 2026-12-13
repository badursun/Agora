# 0015. Identity and device enrollment
Status: Accepted
Date: 2026-11-06
Accepted: 2026-11-07

## Decision
- **Users:** local accounts with passkeys (WebAuthn), password as fallback, and device pairing. Add OIDC only when team mode needs it.
  [Seventh-round decision 10](../backlog/decisions.md#decided-waiting-on-the-build), option (b), accepted 2026-12-13 by the maintainer (t-6772). ADR-0049 sets its scope.
- **Devices:** every node and every client device has its own key pair. A node enrolls with a one-time code
  shown in the window; the hub issues a client certificate (mTLS). Revocation is immediate.
- **User approval keys:** each client device holds a signing key used to sign approvals (see ADR-0020).
- Multi-user from day one in the model; the local hub simply has one user.

## Consequences
No shared secrets in config files; stolen hub credentials do not let an attacker enroll nodes silently.

## Browser approval-signing key
The browser keeps a non-extractable WebCrypto key for signing approvals (ADR-0028 and `apps/web/src/net/approval.ts`).

## Status of the build (2026-12-13, t-6776)

Corrections to text above, found by the ADR sweep 0001-0099 (`docs/reviews/2026-12-12-adr-sweep-0001-0099.md`); no decision is changed.

- OIDC is deferred until a team needs it. There is no implementation step now.
