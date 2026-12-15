//! ADR-0067 Amendment A3 (t-6760): the bytes a person's device signs to turn Tailscale access on or off on the hub's own machine
//! (`agora-remote-access-v1`). One place for the node; the window builds the same bytes (vectors:
//! `schema/fixtures/signing/remote-access-v1.json`). Pure: no hashing, no I/O.

use crate::signing::field;

/// The word the signature carries for an operation (`tailscale-on`, `off`), `None` for `REMOTE_ACCESS_OP_UNSPECIFIED` or a number
/// this build does not know.
pub fn operation_word(operation: i32) -> Option<&'static str> {
    match crate::v1::RemoteAccessOp::try_from(operation).ok()? {
        crate::v1::RemoteAccessOp::TailscaleOn => Some("tailscale-on"),
        crate::v1::RemoteAccessOp::Off => Some("off"),
        crate::v1::RemoteAccessOp::Unspecified => None,
    }
}

/// The signed bytes of a `RemoteAccess`: `agora-remote-access-v1`, one NUL byte, then `F(node_id) F(operation) F(port) F(expires_at_ms)
/// F(nonce)`, the numbers as canonical decimals and the nonce as its 32 lowercase hex characters. The node fills in its own id, so a
/// request for one machine never acts on another.
pub fn signed_message(
    node_id: &str,
    operation: &str,
    port: u32,
    expires_at_ms: u64,
    nonce: &str,
) -> Vec<u8> {
    let mut out = b"agora-remote-access-v1\0".to_vec();
    for x in [
        node_id,
        operation,
        &port.to_string(),
        &expires_at_ms.to_string(),
        nonce,
    ] {
        field(&mut out, x.as_bytes());
    }
    out
}
