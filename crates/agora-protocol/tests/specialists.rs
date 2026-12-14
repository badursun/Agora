//! ADR-0185. A specialist statement cannot be replayed as a broader v1 enable.
#![allow(clippy::unwrap_used)] // Test fixtures.
use agora_protocol::{
    flow::{message_of, specialist_message, FlowShape},
    v1::*,
};

fn pinned() -> SpecialistFlowEnable {
    SpecialistFlowEnable {
        expected_team_version: 6,
        statement: Some(FlowStatement {
            project_id: "p".into(),
            name: "test".into(),
            flow: vec![1],
            flow_sha256: vec![1; 32],
            bindings: vec![FlowRoleBinding {
                slot: "design".into(),
                to: Some(flow_role_binding::To::Agent(TeamAgentIdentity {
                    node_id: "n".into(),
                    agent_id: "a".into(),
                    first_run_id: vec![1; 16],
                })),
            }],
            team_version: 7,
            issued_at_ms: 1000,
            expires_at_ms: 3000,
            nonce: "a".repeat(32),
            signer_device_id: "device".into(),
            signature: vec![0; 64],
            ..Default::default()
        }),
        pins: vec![SpecialistFlowBinding {
            slot: "design".into(),
            role: Some(SpecialistRevision { id: 2, revision: 4 }),
            run_id: vec![3; 16],
        }],
    }
}

#[test]
fn the_signature_covers_the_exact_revision_slot_agent_and_run() {
    let mut e = pinned();
    let original = specialist_message(&e, 1000).unwrap();
    assert_ne!(original, message_of(e.statement.as_ref().unwrap()));
    e.pins[0].role.as_mut().unwrap().revision = 5;
    assert_ne!(original, specialist_message(&e, 1000).unwrap());
    e = pinned();
    e.pins[0].run_id[0] = 4;
    assert_ne!(original, specialist_message(&e, 1000).unwrap());
    e = pinned();
    e.statement.as_mut().unwrap().bindings[0].to =
        Some(flow_role_binding::To::Role(TeamRole::Developer as i32));
    assert_eq!(specialist_message(&e, 1000), Err(FlowShape::Invalid));
}

#[test]
fn refuses_missing_stale_future_or_unknown_pins_before_verification() {
    let invalid =
        |e: &SpecialistFlowEnable| assert_eq!(specialist_message(e, 1000), Err(FlowShape::Invalid));
    let mut e = pinned();
    e.pins.clear();
    invalid(&e);
    e = pinned();
    e.expected_team_version = 4;
    invalid(&e);
    e = pinned();
    e.pins[0].role.as_mut().unwrap().revision = 7;
    invalid(&e);
    e = pinned();
    e.pins[0].slot = "other".into();
    invalid(&e);
    e = pinned();
    e.pins[0].run_id.pop();
    invalid(&e);
    assert_eq!(specialist_message(&pinned(), 3000), Err(FlowShape::Expired));
}
