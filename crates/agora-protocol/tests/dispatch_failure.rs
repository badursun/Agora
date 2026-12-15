//! ADR-0155 Amendment A. Keep the published fixtures and add examples of a returned shared dispatch.
#![allow(clippy::unwrap_used)]
use agora_protocol::v1::{BoardCall, DispatchFailureReason, TaskHistoryEntry};
use prost::Message;
use prost_reflect::{DescriptorPool, DynamicMessage};
use std::path::Path;

#[test]
fn the_dispatch_reason_is_additive_on_both_legs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schema/fixtures");
    let pool = DescriptorPool::decode(agora_protocol::FILE_DESCRIPTOR_SET).unwrap();
    for (name, field, tag) in [
        ("BoardCall", "dispatch_failure_reason", 11),
        ("TaskHistoryEntry", "reason", 7),
    ] {
        let desc = pool
            .get_message_by_name(&format!("agora.v1.{name}"))
            .unwrap();
        let reason = desc.get_field_by_name(field).unwrap();
        assert_eq!(reason.number(), tag);
        let old = std::fs::read(root.join(format!("v1/agora.v1.{name}.bin"))).unwrap();
        let old = DynamicMessage::decode(desc.clone(), old.as_slice()).unwrap();
        assert!(!old.has_field(&reason));
        let base = root.join("dispatch-failure").join(name);
        let json = std::fs::read_to_string(base.with_extension("json")).unwrap();
        let mut reader = serde_json::Deserializer::from_str(&json);
        let value = DynamicMessage::deserialize(desc, &mut reader).unwrap();
        let bytes = value.encode_to_vec();
        let file = base.with_extension("bin");
        if std::env::var_os("AGORA_WRITE_FIXTURES").is_some() && !file.exists() {
            std::fs::write(&file, &bytes).unwrap();
        }
        assert_eq!(std::fs::read(file).unwrap(), bytes);
        let got = if name == "BoardCall" {
            BoardCall::decode(bytes.as_slice())
                .unwrap()
                .dispatch_failure_reason()
        } else {
            TaskHistoryEntry::decode(bytes.as_slice()).unwrap().reason()
        };
        assert_eq!(got, DispatchFailureReason::LeaderChanged);
    }
}
