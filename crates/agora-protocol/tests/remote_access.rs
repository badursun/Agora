//! t-6760 (ADR-0067 Amendment A3): golden fixtures for Tailscale access from the window (`CommandRequest.remote_access` 230,
//! `CommandOk.remote_access` 110: the messages `RemoteAccess` and `RemoteAccessResult`) in `schema/fixtures/remote-access/` as `agora.v1.<Message>.<case>.json` plus `.bin`. A fixture is never edited, only added. To create the
//! `.bin` of a new JSON fixture: `AGORA_WRITE_FIXTURES=1 cargo test -p agora-protocol --test remote_access`.
#![allow(clippy::expect_used)] // expect is allowed in tests

use std::path::PathBuf;

use agora_protocol::v1;
use prost::Message;
use prost_reflect::{DescriptorPool, DynamicMessage};

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../schema/fixtures/remote-access")
}

fn typed_reencode(message: &str, bin: &[u8]) -> Vec<u8> {
    fn re<M: Message + Default>(bin: &[u8]) -> Vec<u8> {
        M::decode(bin).expect("typed decode").encode_to_vec()
    }
    match message {
        "agora.v1.RemoteAccess" => re::<v1::RemoteAccess>(bin),
        "agora.v1.RemoteAccessResult" => re::<v1::RemoteAccessResult>(bin),
        other => panic!("no typed decoder for {other}"),
    }
}

#[test]
fn the_remote_access_fixtures_round_trip_and_decode_in_the_typed_message() {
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
    assert_eq!(seen, 4, "one fixture per case");
}

fn bin(name: &str) -> Vec<u8> {
    std::fs::read(dir().join(name)).expect("read bin")
}

#[test]
fn the_request_and_its_answer_ride_their_own_oneof_fields() {
    use agora_protocol::v1::{command_ok::Result as Answer, command_request::Command};
    let request = v1::CommandRequest {
        command: Some(Command::RemoteAccess(
            v1::RemoteAccess::decode(bin("agora.v1.RemoteAccess.tailscale_on.bin").as_slice())
                .expect("request"),
        )),
        ..Default::default()
    };
    let bytes = request.encode_to_vec();
    // Field 230, length-delimited: tag (230 << 3) | 2 = 1842 = 0xb2 0x0e.
    assert_eq!(&bytes[..2], &[0xb2, 0x0e]);
    assert_eq!(
        v1::CommandRequest::decode(bytes.as_slice()).ok(),
        Some(request)
    );
    let ok = v1::CommandOk {
        result: Some(Answer::RemoteAccess(
            v1::RemoteAccessResult::decode(
                bin("agora.v1.RemoteAccessResult.refused.bin").as_slice(),
            )
            .expect("answer"),
        )),
    };
    let bytes = ok.encode_to_vec();
    // Field 110, length-delimited: (110 << 3) | 2 = 882 = 0xf2 0x06.
    assert_eq!(&bytes[..2], &[0xf2, 0x06]);
    assert_eq!(v1::CommandOk::decode(bytes.as_slice()).ok(), Some(ok));
}

#[test]
fn the_typed_messages_carry_the_signed_fields() {
    let on = v1::RemoteAccess::decode(bin("agora.v1.RemoteAccess.tailscale_on.bin").as_slice())
        .expect("on");
    assert_eq!(on.operation, v1::RemoteAccessOp::TailscaleOn as i32);
    assert_eq!(on.port, 8443);
    assert_eq!((on.nonce.len(), on.signature.len()), (16, 64));
    let off =
        v1::RemoteAccess::decode(bin("agora.v1.RemoteAccess.off.bin").as_slice()).expect("off");
    assert_eq!(
        (off.operation, off.port),
        (v1::RemoteAccessOp::Off as i32, 0)
    );
    let refused =
        v1::RemoteAccessResult::decode(bin("agora.v1.RemoteAccessResult.refused.bin").as_slice())
            .expect("refused");
    assert_eq!(refused.refusal, "remote.serve_port_in_use");
    assert_eq!(refused.refusal_param, "8443");
}

/// The numbers the decision gives: a field moved would break every peer of another version.
#[test]
fn the_fields_have_their_numbers() {
    let pool = DescriptorPool::decode(agora_protocol::FILE_DESCRIPTOR_SET).expect("descriptor set");
    for (message, field, number) in [
        ("agora.v1.CommandRequest", "remote_access", 230),
        ("agora.v1.CommandOk", "remote_access", 110),
        ("agora.v1.RemoteAccess", "signature", 6),
        ("agora.v1.RemoteAccessResult", "refusal_param", 5),
    ] {
        let f = pool
            .get_message_by_name(message)
            .expect("message")
            .get_field_by_name(field)
            .expect("field");
        assert_eq!(f.number(), number, "{message}.{field}");
    }
}

#[test]
fn the_capability_is_named_and_the_refusal_code_has_its_word() {
    assert_eq!(
        agora_protocol::handshake::REMOTE_ACCESS_V1,
        "remote.access.v1"
    );
    assert!(agora_protocol::handshake::NAMED.contains(&"remote.access.v1"));
    assert_eq!(
        agora_protocol::ErrorCode::RemoteNotHubMachine.as_str(),
        "remote.not_hub_machine"
    );
}
