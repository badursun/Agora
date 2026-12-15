//! t-6758 (ADR-0067 Amendment A5.2): golden fixtures for allow-and-trust in one press (`BrowserPairRequest.device` 2,
//! `PairRequested.device` 8, `PairApprove.endorsement` 3) in `schema/fixtures/pair-device/` as `agora.v1.<Message>.<case>.json` plus `.bin`. A fixture is never edited, only added. To create the
//! `.bin` of a new JSON fixture: `AGORA_WRITE_FIXTURES=1 cargo test -p agora-protocol --test pair_device`.
#![allow(clippy::expect_used)] // expect is allowed in tests

use std::path::PathBuf;

use agora_protocol::v1;
use prost::Message;
use prost_reflect::{DescriptorPool, DynamicMessage};

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../schema/fixtures/pair-device")
}

fn typed_reencode(message: &str, bin: &[u8]) -> Vec<u8> {
    fn re<M: Message + Default>(bin: &[u8]) -> Vec<u8> {
        M::decode(bin).expect("typed decode").encode_to_vec()
    }
    match message {
        "agora.v1.BrowserPairRequest" => re::<v1::BrowserPairRequest>(bin),
        "agora.v1.PairRequested" => re::<v1::PairRequested>(bin),
        "agora.v1.PairApprove" => re::<v1::PairApprove>(bin),
        other => panic!("no typed decoder for {other}"),
    }
}

#[test]
fn the_pair_device_fixtures_round_trip_and_decode_in_the_typed_message() {
    let pool = DescriptorPool::decode(agora_protocol::FILE_DESCRIPTOR_SET).expect("descriptor set");
    let write = std::env::var_os("AGORA_WRITE_FIXTURES").is_some();
    let mut seen = 0;
    for entry in std::fs::read_dir(dir()).expect("read dir") {
        let path = entry.expect("entry").path();
        let file = path
            .file_name()
            .expect("name")
            .to_string_lossy()
            .into_owned();
        if !file.starts_with("agora.v1.") || !file.ends_with(".json") {
            continue;
        }
        seen += 1;
        let message = file.split('.').take(3).collect::<Vec<_>>().join(".");
        let desc = pool.get_message_by_name(&message).expect("message");
        let json = std::fs::read_to_string(&path).expect("read json");
        let mut de = serde_json::Deserializer::from_str(&json);
        let from_json = DynamicMessage::deserialize(desc.clone(), &mut de).expect("parse json");
        let bin_path = path.with_extension("bin");
        if write && !bin_path.exists() {
            std::fs::write(&bin_path, from_json.encode_to_vec()).expect("write bin");
        }
        let bin = std::fs::read(&bin_path).expect("read bin (run with AGORA_WRITE_FIXTURES=1)");
        assert_eq!(
            from_json.encode_to_vec(),
            bin,
            "{path:?}: JSON differs from binary"
        );
        let decoded = DynamicMessage::decode(desc.clone(), bin.as_slice()).expect("decode bin");
        assert_eq!(decoded.encode_to_vec(), bin, "{path:?}: re-encode differs");
        assert_eq!(
            typed_reencode(&message, &bin),
            bin,
            "{path:?}: typed re-encode differs"
        );
    }
    assert_eq!(seen, 3, "one fixture per case");
}

fn bin(name: &str) -> Vec<u8> {
    std::fs::read(dir().join(name)).expect("read bin")
}

#[test]
fn the_typed_messages_carry_the_device_and_the_endorsement() {
    let request = v1::BrowserPairRequest::decode(
        bin("agora.v1.BrowserPairRequest.with_device.bin").as_slice(),
    )
    .expect("request");
    let device = request.device.expect("device");
    assert_eq!(device.device_id, "web-3fa9c1");
    assert_eq!(device.public_key.len(), 65);
    let card = v1::PairRequested::decode(bin("agora.v1.PairRequested.with_device.bin").as_slice())
        .expect("card");
    assert_eq!(card.device.expect("device"), device);
    let approve =
        v1::PairApprove::decode(bin("agora.v1.PairApprove.with_endorsement.bin").as_slice())
            .expect("approve");
    let endorsement = approve.endorsement.expect("endorsement");
    assert_eq!(endorsement.device_id, device.device_id);
    assert_eq!(endorsement.public_key, device.public_key);
}

/// Messages written before the fields (the published fixtures) read the fields as absent: sign-in only.
#[test]
fn older_messages_read_no_device_and_no_endorsement() {
    let request = v1::BrowserPairRequest::decode(
        include_bytes!("../../../schema/fixtures/v1/agora.v1.BrowserPairRequest.bin").as_slice(),
    )
    .expect("request");
    assert!(request.device.is_none());
    let card = v1::PairRequested::decode(
        include_bytes!("../../../schema/fixtures/v1/agora.v1.PairRequested.bin").as_slice(),
    )
    .expect("card");
    assert!(card.device.is_none());
    let approve = v1::PairApprove::decode(
        include_bytes!("../../../schema/fixtures/v1/agora.v1.PairApprove.bin").as_slice(),
    )
    .expect("approve");
    assert!(approve.endorsement.is_none());
}

/// The numbers the decision gives: a field moved would break every peer of another version.
#[test]
fn the_fields_have_their_numbers() {
    let pool = DescriptorPool::decode(agora_protocol::FILE_DESCRIPTOR_SET).expect("descriptor set");
    for (message, field, number) in [
        ("agora.v1.BrowserPairRequest", "device", 2),
        ("agora.v1.PairRequested", "device", 8),
        ("agora.v1.PairApprove", "endorsement", 3),
    ] {
        let f = pool
            .get_message_by_name(message)
            .expect("message")
            .get_field_by_name(field)
            .expect("field");
        assert_eq!(f.number(), number, "{message}.{field}");
    }
}
