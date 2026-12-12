//! ADR-0146's schema step (t-6185): `GitHubPreparedAction.receipt_suffix` (13), in `schema/fixtures/github-receipts/` as
//! `agora.v1.<Message>.<case>.json` plus `.bin`. The field is additive: the published message decodes with it empty.
//! A fixture is never edited, only added. To create the `.bin` of a new JSON fixture:
//! `AGORA_WRITE_FIXTURES=1 cargo test -p agora-protocol --test github_receipts`.
#![allow(clippy::expect_used)] // expect is allowed in tests

use std::path::PathBuf;

use agora_protocol::v1::GitHubPreparedAction;
use prost::Message;
use prost_reflect::{DescriptorPool, DynamicMessage};

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../schema/fixtures")
}

#[test]
fn a_prepared_action_from_before_receipts_has_no_suffix() {
    let legacy =
        std::fs::read(dir().join("v1/agora.v1.GitHubPreparedAction.bin")).expect("legacy fixture");
    let action = GitHubPreparedAction::decode(legacy.as_slice()).expect("decode legacy");
    assert!(action.receipt_suffix.is_empty());
    assert_eq!(action.encode_to_vec(), legacy);
}

#[test]
fn a_prepared_comment_carries_its_receipt_suffix_at_the_end_of_the_signed_text() {
    let path = dir().join("github-receipts/agora.v1.GitHubPreparedAction.pull_comment.json");
    let pool = DescriptorPool::decode(agora_protocol::FILE_DESCRIPTOR_SET).expect("descriptor set");
    let desc = pool
        .get_message_by_name("agora.v1.GitHubPreparedAction")
        .expect("message");
    let json = std::fs::read_to_string(&path).expect("read json");
    let mut de = serde_json::Deserializer::from_str(&json);
    let from_json = DynamicMessage::deserialize(desc.clone(), &mut de).expect("parse json");
    let bin_path = path.with_extension("bin");
    if std::env::var_os("AGORA_WRITE_FIXTURES").is_some() && !bin_path.exists() {
        std::fs::write(&bin_path, from_json.encode_to_vec()).expect("write bin");
    }
    let bin = std::fs::read(&bin_path).expect("read bin (run with AGORA_WRITE_FIXTURES=1)");
    assert_eq!(from_json.encode_to_vec(), bin, "JSON differs from binary");
    let decoded = DynamicMessage::decode(desc, bin.as_slice()).expect("decode bin");
    assert_eq!(decoded.encode_to_vec(), bin, "re-encode differs");

    let action = GitHubPreparedAction::decode(bin.as_slice()).expect("typed");
    assert_eq!(action.encode_to_vec(), bin, "typed re-encode differs");
    let text = action.input.as_ref().expect("input").text.as_str();
    assert_eq!(
        action.receipt_suffix,
        "\n\n<!-- agora:receipt:v1:00112233445566778899aabbccddeeff -->"
    );
    assert!(text.ends_with(&action.receipt_suffix));
    assert_eq!(
        action.action_id,
        [
            0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
            0xee, 0xff
        ]
    );
}
