//! F2799 (ADR-0086), over a real TLS connection: what a hub that stepped down, or whose enforced lease lapsed, does with a machine that
//! connects with a certificate, and how long the old CA's machines stay on after a takeover. The cases that need no TLS are in
//! `tests.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use crate::store::EventStore;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use tokio::net::{TcpListener, TcpStream};

struct Tokens;

impl ClientAuth for Tokens {
    fn check(&self, _token: &str) -> bool {
        false
    }
}

struct Rig {
    addr: std::net::SocketAddr,
    trust: crate::ca::Ca,
    hub: Arc<Hub>,
    cert: String,
    key: String,
}

const HOUR: u64 = 60 * 60 * 1000;

/// A TLS hub with machine `box` enrolled two hours ago.
async fn rig() -> Rig {
    let ca = crate::ca::Ca::generate("hub ca").unwrap();
    let (server_cert, server_key) = ca.issue_server(&["localhost".to_string()]).unwrap();
    let acceptor =
        crate::tls::acceptor_with(&server_cert, &server_key, ca.cert_pem(), true).unwrap();
    let trust = crate::ca::Ca::from_pem(ca.cert_pem(), &ca.key_pem()).unwrap();
    let hub = Arc::new(Hub::open(SqliteStore::open_in_memory().unwrap()).unwrap());
    let at = now_ms() - 2 * HOUR;
    let mut e = Enrollment::new(hub.store());
    let code = e.create_code(at).unwrap();
    let (key, csr) = crate::ca::new_device_request().unwrap();
    let issued = e.redeem(&ca, &code, "box", &csr, at).unwrap();
    let state = Arc::new(ServerState {
        hub: Arc::clone(&hub),
        support: Support {
            generations: vec![1],
            capabilities: vec![],
            required: vec![],
        },
        ca: Some(ca),
        lockout: Arc::new(Lockout::new()),
        auth: Box::new(Tokens),
        assets: None,
        sessions: None,
    });
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(run(l, state, Some(acceptor)));
    Rig {
        addr,
        trust,
        hub,
        cert: issued.cert_pem,
        key,
    }
}

fn connector(trust: &crate::ca::Ca, cert: &str, key: &str) -> tokio_rustls::TlsConnector {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let mut roots = rustls::RootCertStore::empty();
    for c in CertificateDer::pem_slice_iter(trust.cert_pem().as_bytes()) {
        roots.add(c.unwrap()).unwrap();
    }
    let cfg = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_client_auth_cert(
            CertificateDer::pem_slice_iter(cert.as_bytes())
                .collect::<Result<Vec<_>, _>>()
                .unwrap(),
            PrivateKeyDer::from_pem_slice(key.as_bytes()).unwrap(),
        )
        .unwrap();
    tokio_rustls::TlsConnector::from(Arc::new(cfg))
}

/// The machine connects with its certificate and asks its one question; whatever comes back (or the close) ends the wait.
async fn connect_and_ask(r: &Rig) {
    let tcp = TcpStream::connect(r.addr).await.unwrap();
    let name = rustls::pki_types::ServerName::try_from("localhost").unwrap();
    let tls = connector(&r.trust, &r.cert, &r.key)
        .connect(name, tcp)
        .await
        .unwrap();
    let mut c = agora_protocol::ws::connect(tls, &format!("wss://localhost:{}/", r.addr.port()))
        .await
        .unwrap();
    let _ = c
        .send(&frame(
            STREAM_COMMANDS,
            0,
            v1::CommandRequest {
                request_id: "q".into(),
                command: Some(command_request::Command::DeviceList(v1::DeviceList {})),
                ..Default::default()
            }
            .encode_to_vec(),
        ))
        .await;
    let _ = tokio::time::timeout(Duration::from_secs(10), c.recv()).await;
}

/// When the hub first saw a machine connect with its certificate (`first_seen_ms`), `None` before it did.
fn first_seen(hub: &Hub) -> Option<i64> {
    hub.store()
        .lock()
        .unwrap()
        .query_row(
            "SELECT first_seen_ms FROM devices WHERE node_id = 'box'",
            [],
            |r| r.get::<_, Option<i64>>(0),
        )
        .unwrap()
}

/// F2799 (14b): a hub that is not the hub notes no certificate of a connecting machine: noting starts the week after which the
/// machine's older certificates are revoked, and a fenced hub is no one to start it. Control: an ordinary hub notes it.
#[tokio::test]
async fn a_fenced_hub_notes_no_certificate_of_a_connecting_machine() {
    let open = rig().await;
    assert_eq!(first_seen(&open.hub), None);
    connect_and_ask(&open).await;
    assert!(first_seen(&open.hub).is_some(), "the control noted nothing");
    let fenced = rig().await;
    fenced.hub.lease_gate().set(true, false);
    assert!(
        fenced.hub.lease_lapsed(),
        "the fixture's lease did not lapse"
    );
    connect_and_ask(&fenced).await;
    assert_eq!(
        first_seen(&fenced.hub),
        None,
        "a hub whose lease lapsed noted the machine's certificate"
    );
}

/// A hub of a new CA that took over from an old one just now, with machine `box` enrolled by the old CA two hours before: its
/// certificate is one of the CA before the takeover, taken as a known (serial, key) pair for [`crate::hub_record::OLD_CA_TRUST_MS`].
async fn rig_after_takeover() -> Rig {
    let old = crate::ca::Ca::generate("old ca").unwrap();
    let new = crate::ca::Ca::generate("new ca").unwrap();
    let (server_cert, server_key) = new.issue_server(&["localhost".to_string()]).unwrap();
    // The acceptor trusts both, as the hub's does for a while after a takeover.
    let both = format!("{}{}", new.cert_pem(), old.cert_pem());
    let acceptor = crate::tls::acceptor_with(&server_cert, &server_key, &both, true).unwrap();
    let trust = crate::ca::Ca::from_pem(new.cert_pem(), &new.key_pem()).unwrap();
    let hub = Arc::new(Hub::open(SqliteStore::open_in_memory().unwrap()).unwrap());
    let at = now_ms() - 2 * HOUR;
    let mut e = Enrollment::new(hub.store());
    let code = e.create_code(at).unwrap();
    let (key, csr) = crate::ca::new_device_request().unwrap();
    let issued = e.redeem(&old, &code, "box", &csr, at).unwrap();
    hub.store()
        .set_setting(
            crate::hub_record::PREVIOUS_CA_KEY,
            old.cert_pem().as_bytes(),
        )
        .unwrap();
    hub.store()
        .set_setting(
            crate::hub_record::TAKEOVER_AT_KEY,
            now_ms().to_string().as_bytes(),
        )
        .unwrap();
    let state = Arc::new(ServerState {
        hub: Arc::clone(&hub),
        support: Support {
            generations: vec![1],
            capabilities: vec![],
            required: vec![],
        },
        ca: Some(new),
        lockout: Arc::new(Lockout::new()),
        auth: Box::new(Tokens),
        assets: None,
        sessions: None,
    });
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(run(l, state, Some(acceptor)));
    Rig {
        addr,
        trust,
        hub,
        cert: issued.cert_pem,
        key,
    }
}

/// F2799 (14b): a machine of the CA before a takeover that is connected when the window of [`crate::hub_record::OLD_CA_TRUST_MS`]
/// ends is dropped then, not only refused at its next connect. Control: it stays connected while the window holds.
#[tokio::test]
async fn an_open_connection_of_the_old_ca_ends_with_the_takeover_window() {
    let r = rig_after_takeover().await;
    let tcp = TcpStream::connect(r.addr).await.unwrap();
    let name = rustls::pki_types::ServerName::try_from("localhost").unwrap();
    let tls = connector(&r.trust, &r.cert, &r.key)
        .connect(name, tcp)
        .await
        .unwrap();
    let mut c = agora_protocol::ws::connect(tls, &format!("wss://localhost:{}/", r.addr.port()))
        .await
        .unwrap();
    c.send(&frame(
        agora_protocol::frame::STREAM_CONTROL,
        agora_protocol::frame::kinds::HELLO,
        v1::Hello {
            role: v1::Role::Node as i32,
            protocol_generations: vec![1],
            ..Default::default()
        }
        .encode_to_vec(),
    ))
    .await
    .unwrap();
    // The hub answers the Hello: the machine is on.
    let first = tokio::time::timeout(Duration::from_secs(10), c.recv())
        .await
        .expect("the hub's answer")
        .unwrap();
    assert!(
        first.is_some(),
        "the old CA's machine was not taken in the window"
    );
    // Control: the window holds, and the connection stays (several checks of a second go by).
    let held = tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            match c.recv().await {
                Ok(Some(_)) => continue,
                other => return other.is_ok(),
            }
        }
    })
    .await;
    assert!(held.is_err(), "the connection ended inside the window");
    // The window ends (the takeover was 91 days ago): the open connection is ended.
    r.hub
        .store()
        .set_setting(
            crate::hub_record::TAKEOVER_AT_KEY,
            (now_ms() - crate::hub_record::OLD_CA_TRUST_MS - HOUR)
                .to_string()
                .as_bytes(),
        )
        .unwrap();
    let ended = tokio::time::timeout(Duration::from_secs(20), async {
        loop {
            match c.recv().await {
                Ok(Some(_)) => continue,
                _ => return,
            }
        }
    })
    .await;
    assert!(
        ended.is_ok(),
        "a machine of the old CA stayed connected after the takeover window ended"
    );
}
