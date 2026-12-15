//! ADR-0067 Amendment A3 (t-6760): `remote_access::signed_message` builds exactly the bytes of
//! `schema/fixtures/signing/remote-access-v1.json`, which a separate implementation wrote from the description.
#![allow(clippy::expect_used)] // expect is allowed in tests

use agora_protocol::remote_access::{operation_word, signed_message};
use agora_protocol::v1::RemoteAccessOp;
use std::path::PathBuf;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn remote_access_v1_vectors_follow_the_documented_layout() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../schema/fixtures/signing/remote-access-v1.json");
    let doc: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("fixture")).expect("JSON");
    let cases = doc["cases"].as_array().expect("cases");
    assert!(cases.len() >= 4);
    for c in cases {
        let s = |k: &str| c[k].as_str().expect(k);
        let signed = signed_message(
            s("node_id"),
            s("operation"),
            u32::try_from(c["port"].as_u64().expect("port")).expect("u32"),
            c["expires_at_ms"].as_u64().expect("expires"),
            s("nonce"),
        );
        assert_eq!(hex(&signed), s("signed_hex"), "{}", s("name"));
    }
}

/// Text moved between neighbouring fields signs different bytes, and this domain is its own.
#[test]
fn moving_text_between_fields_changes_the_bytes_and_the_domain_is_its_own() {
    let n = "00000000000000000000000000000000";
    assert_ne!(
        signed_message("n1", "off", 0, 5, n),
        signed_message("n", "off", 10, 5, n)
    );
    assert_ne!(
        signed_message("n", "off", 5, 1, n),
        signed_message("n", "off", 51, 0, n)
    );
    assert_ne!(
        signed_message("n", "off", 0, 5, n),
        signed_message("n", "tailscale-on", 0, 5, n)
    );
    assert_ne!(
        signed_message("n", "off", 0, 5, n),
        agora_protocol::node_restart::signed_message("n", 5, n)
    );
    assert!(signed_message("n", "off", 0, 5, n).starts_with(b"agora-remote-access-v1\0"));
}

#[test]
fn only_the_two_operations_have_a_word() {
    assert_eq!(
        operation_word(RemoteAccessOp::TailscaleOn as i32),
        Some("tailscale-on")
    );
    assert_eq!(operation_word(RemoteAccessOp::Off as i32), Some("off"));
    assert_eq!(operation_word(RemoteAccessOp::Unspecified as i32), None);
    assert_eq!(operation_word(99), None);
}
