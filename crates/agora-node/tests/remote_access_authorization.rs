#![allow(clippy::unwrap_used, clippy::expect_used)]
//! ADR-0067 Amendment A3 (t-6760): the node's check of a `RemoteAccess` (`Grants::remote_access_action`) and its answer
//! (`remote_access::Service::answer`): a trusted device's signature over `agora-remote-access-v1`, bound to this node, the operation,
//! the port, the expiry and the nonce; at most 5 minutes ahead; a nonce used once, also across a restart; never a device limited to
//! projects; the node's policy `remote.from_window` can forbid it; the runner is reached only after all of that.
use agora_node::{
    approvals::{NodeApprovals, P256Verifier},
    grants::{Grants, SignedCommands},
    remote_access::{self, Ask, Runner, Service},
};
use agora_protocol::{remote_access::signed_message, v1, ErrorCode};
use ring::{
    rand::SystemRandom,
    signature::{self, KeyPair},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Mutex},
};

const NOW: u64 = 1_000_000;
const NONCE: [u8; 16] = [0x11; 16];

fn key() -> signature::EcdsaKeyPair {
    let rng = SystemRandom::new();
    let pk =
        signature::EcdsaKeyPair::generate_pkcs8(&signature::ECDSA_P256_SHA256_FIXED_SIGNING, &rng)
            .unwrap();
    signature::EcdsaKeyPair::from_pkcs8(
        &signature::ECDSA_P256_SHA256_FIXED_SIGNING,
        pk.as_ref(),
        &rng,
    )
    .unwrap()
}

fn grants(key: &signature::EcdsaKeyPair) -> Grants {
    let mut v = P256Verifier::new();
    assert!(v.trust("browser", key.public_key().as_ref()));
    Grants::new(
        "node-a",
        Arc::new(NodeApprovals::new("node-a", Box::new(v))),
        SignedCommands::default(),
    )
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// A request for `node` signed by `key`, expiring `ahead` ms after [`NOW`].
fn ask(
    key: &signature::EcdsaKeyPair,
    node: &str,
    op: v1::RemoteAccessOp,
    port: u32,
    nonce: [u8; 16],
    ahead: u64,
) -> v1::RemoteAccess {
    let expires = NOW + ahead;
    let word = agora_protocol::remote_access::operation_word(op as i32).unwrap();
    let signature = key
        .sign(
            &SystemRandom::new(),
            &signed_message(node, word, port, expires, &hex(&nonce)),
        )
        .unwrap()
        .as_ref()
        .to_vec();
    v1::RemoteAccess {
        operation: op as i32,
        port,
        expires_at_ms: expires,
        nonce: nonce.to_vec(),
        signer_device_id: "browser".into(),
        signature,
    }
}

fn on(key: &signature::EcdsaKeyPair) -> v1::RemoteAccess {
    ask(
        key,
        "node-a",
        v1::RemoteAccessOp::TailscaleOn,
        8443,
        NONCE,
        60_000,
    )
}

fn refused(e: &agora_protocol::Error) -> bool {
    e.code == ErrorCode::DeviceSignatureInvalid
}

#[test]
fn a_signed_request_passes_once_and_its_nonce_holds_across_a_restart() {
    let key = key();
    let file =
        std::env::temp_dir().join(format!("remote-access-nonce-{}.json", std::process::id()));
    let _ = std::fs::remove_file(&file);
    let g = grants(&key).with_directory_nonce_file(file.clone());
    let r = on(&key);
    let a = g.remote_access_action(&r, NOW).unwrap();
    assert_eq!(
        (a.operation, a.port),
        (v1::RemoteAccessOp::TailscaleOn, 8443)
    );
    assert!(refused(&g.remote_access_action(&r, NOW).unwrap_err()));
    let restarted = grants(&key).with_directory_nonce_file(file.clone());
    assert!(refused(
        &restarted.remote_access_action(&r, NOW).unwrap_err()
    ));
    let _ = std::fs::remove_file(&file);
}

#[test]
fn every_signed_field_is_bound() {
    let key = key();
    let r = on(&key);
    for f in 0..6 {
        let mut b = r.clone();
        match f {
            0 => b.nonce = vec![0x22; 16],
            1 => b.expires_at_ms += 1,
            2 => b.signature[0] ^= 1,
            3 => b.signer_device_id = "another".into(),
            4 => b.port = 8444,
            _ => b.operation = v1::RemoteAccessOp::Off as i32,
        }
        let e = grants(&key).remote_access_action(&b, NOW).unwrap_err();
        // The off request with a port is a malformed one; every other change breaks the signature.
        assert!(
            refused(&e) || (f == 5 && e.code == ErrorCode::ProtocolInvalidMessage),
            "field {f}: {e:?}"
        );
    }
    // Signed for another node, or by a key the node does not trust.
    let other_node = ask(
        &key,
        "node-b",
        v1::RemoteAccessOp::TailscaleOn,
        8443,
        NONCE,
        60_000,
    );
    assert!(refused(
        &grants(&key)
            .remote_access_action(&other_node, NOW)
            .unwrap_err()
    ));
    let stranger = on(&self::key());
    assert!(refused(
        &grants(&key)
            .remote_access_action(&stranger, NOW)
            .unwrap_err()
    ));
}

#[test]
fn off_is_signed_with_port_zero_and_a_port_on_off_is_malformed() {
    let key = key();
    let off = ask(&key, "node-a", v1::RemoteAccessOp::Off, 0, NONCE, 60_000);
    let a = grants(&key).remote_access_action(&off, NOW).unwrap();
    assert_eq!((a.operation, a.port), (v1::RemoteAccessOp::Off, 0));
    let with_port = ask(
        &key,
        "node-a",
        v1::RemoteAccessOp::Off,
        8443,
        [0x33; 16],
        60_000,
    );
    assert_eq!(
        grants(&key)
            .remote_access_action(&with_port, NOW)
            .unwrap_err()
            .code,
        ErrorCode::ProtocolInvalidMessage
    );
}

#[test]
fn a_malformed_request_is_refused_before_its_signature() {
    let key = key();
    for f in 0..6 {
        let mut b = on(&key);
        match f {
            0 => b.nonce = vec![1; 15],
            1 => b.signer_device_id = String::new(),
            2 => b.signer_device_id = "a\0b".into(),
            3 => b.operation = v1::RemoteAccessOp::Unspecified as i32,
            4 => b.operation = 77,
            _ => b.port = 70_000,
        }
        let e = grants(&key).remote_access_action(&b, NOW).unwrap_err();
        assert!(
            refused(&e) || e.code == ErrorCode::ProtocolInvalidMessage,
            "case {f}: {e:?}"
        );
    }
}

#[test]
fn an_expired_or_far_off_request_is_refused() {
    let key = key();
    let late = on(&key);
    assert!(refused(
        &grants(&key)
            .remote_access_action(&late, NOW + 60_000)
            .unwrap_err()
    ));
    let far = ask(
        &key,
        "node-a",
        v1::RemoteAccessOp::TailscaleOn,
        0,
        NONCE,
        5 * 60_000 + 1,
    );
    assert!(refused(
        &grants(&key).remote_access_action(&far, NOW).unwrap_err()
    ));
    let edge = ask(
        &key,
        "node-a",
        v1::RemoteAccessOp::TailscaleOn,
        0,
        NONCE,
        5 * 60_000,
    );
    assert!(grants(&key).remote_access_action(&edge, NOW).is_ok());
}

#[test]
fn a_device_limited_to_projects_never_turns_a_way_in_on_or_off() {
    let key = key();
    let limited = grants(&key).with_limits(Arc::new(agora_node::limits::DeviceLimits::new(
        BTreeMap::from([("browser".into(), BTreeSet::from(["id:project".into()]))]),
    )));
    let e = limited.remote_access_action(&on(&key), NOW).unwrap_err();
    assert_eq!(e.code, ErrorCode::AuthForbidden);
    assert!(
        matches!(e.params.get("action"), Some(agora_protocol::ParamValue::Str(w)) if w == "remote_access")
    );
}

/// What the service does with the runner: nothing before the checks pass, and the policy first.
struct Spy(Mutex<Vec<Ask>>);

impl Runner for Spy {
    fn run(&self, ask: Ask) -> v1::RemoteAccessResult {
        self.0.lock().unwrap().push(ask);
        v1::RemoteAccessResult {
            address: "https://hub.tail1234.ts.net:8443".into(),
            port: u32::from(ask.port),
            ..Default::default()
        }
    }
}

#[test]
fn the_runner_runs_only_for_a_verified_request_and_never_when_the_policy_forbids_it() {
    // One test owns the process-wide runner slot.
    let key = key();
    let dir = std::env::temp_dir().join(format!("remote-access-svc-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let spy = Arc::new(Spy(Mutex::new(Vec::new())));
    remote_access::install(spy.clone());
    assert!(remote_access::offered_for(Some(&dir)));
    assert!(!remote_access::offered_for(None));
    let service = Service::new(Arc::new(grants(&key)), dir.clone(), "node-a".into());

    // A forged request reaches nothing.
    let mut forged = on(&key);
    forged.signature[0] ^= 1;
    assert!(refused(&service.answer(&forged, NOW).unwrap_err()));
    assert!(spy.0.lock().unwrap().is_empty());

    // A verified one runs once and the answer carries the operation.
    let r = on(&key);
    let done = service.answer(&r, NOW).unwrap();
    assert_eq!(done.operation, v1::RemoteAccessOp::TailscaleOn as i32);
    assert_eq!(done.address, "https://hub.tail1234.ts.net:8443");
    assert_eq!(spy.0.lock().unwrap().len(), 1);
    // A repeat of it does not run again.
    assert!(refused(&service.answer(&r, NOW).unwrap_err()));
    assert_eq!(spy.0.lock().unwrap().len(), 1);

    // The policy forbids it: the node does not offer it, and a request that arrives anyway is refused before its signature.
    std::fs::write(dir.join("policy"), "remote.from_window = off\n").unwrap();
    assert!(!remote_access::offered_for(Some(&dir)));
    let again = ask(
        &key,
        "node-a",
        v1::RemoteAccessOp::Off,
        0,
        [0x44; 16],
        60_000,
    );
    let e = service.answer(&again, NOW).unwrap_err();
    assert_eq!(e.code, ErrorCode::NodePolicyDenied);
    assert_eq!(spy.0.lock().unwrap().len(), 1);

    // The machine's own record has a line for the forged request, the one that ran, and its repeat.
    let log = std::fs::read_to_string(dir.join(remote_access::LOG_FILE)).unwrap();
    assert_eq!(log.lines().count(), 3, "{log}");
    assert!(
        log.contains("remote.access browser by=tailscale-on done"),
        "{log}"
    );
    assert!(log.contains("device.signature_invalid"), "{log}");

    // No runner installed: no capability and nothing runs.
    remote_access::uninstall();
    std::fs::remove_file(dir.join("policy")).unwrap();
    assert!(!remote_access::offered_for(Some(&dir)));
    assert_eq!(
        service.answer(&r, NOW).unwrap_err().code,
        ErrorCode::ProtocolCapabilityMissing
    );
    let _ = std::fs::remove_dir_all(&dir);
}
