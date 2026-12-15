use agora_protocol::v1::{
    self, command_ok::Result as Answer, command_request::Command, AgentVersionSource,
};
use prost::Message;

#[test]
fn the_agent_versions_request_uses_its_own_wire_field() {
    let request = v1::CommandRequest {
        command: Some(Command::AgentVersions(v1::AgentVersions {})),
        ..Default::default()
    };
    let bytes = request.encode_to_vec();
    assert_eq!(bytes, [0xaa, 0x0e, 0x00]); // CommandRequest 229, length-delimited.
    assert_eq!(
        v1::CommandRequest::decode(bytes.as_slice()).ok(),
        Some(request)
    );
}

#[test]
fn the_agent_versions_answer_keeps_check_and_update_evidence_separate() {
    let ok = v1::CommandOk {
        result: Some(Answer::AgentVersions(v1::AgentVersionsResult {
            versions: vec![v1::AgentVersionInfo {
                kind: "codex".into(),
                source: AgentVersionSource::Personal as i32,
                detected_version: "0.176.0".into(),
                last_check: Some(v1::AgentVersionCheck {
                    at_ms: 20,
                    outcome: v1::AgentVersionCheckOutcome::Available as i32,
                    offered_version: "0.177.0".into(),
                }),
                last_update: Some(v1::AgentVersionUpdate {
                    at_ms: 10,
                    from_version: "0.175.0".into(),
                    to_version: "0.176.0".into(),
                }),
                check_supported: true,
            }],
            refreshing: false,
        })),
    };
    let bytes = ok.encode_to_vec();
    assert_eq!(&bytes[..2], &[0xea, 0x06]); // CommandOk 109, length-delimited.
    assert_eq!(v1::CommandOk::decode(bytes.as_slice()).ok(), Some(ok));
}
