//! ADR-0086 Amendment E (t-6793, S8): what the vote on UDP 7446 needs of the operating system, checked on the machine that runs it, with
//! no Agora process: the port can be bound on every IPv4 address; a datagram sent to this machine's own LAN address (not loopback)
//! and one sent to the limited broadcast address reach that socket; and the IPv6 group `ff02::7446` can be joined on an interface.
//! These are the parts the process drills (`takeover_auto_drill.rs`) cannot show, because they run on loopback ports of one host: a
//! Windows firewall that blocks inbound UDP, macOS's Local Network permission, a Wi-Fi that drops broadcast, a host that has IPv6
//! switched off. A refused one says which, in words, and nothing else of the machine is touched.
//!
//! Every test is `#[ignore]`d: it binds a fixed port that a running hub's discovery, a standby's vote listener or a second copy of this
//! test would hold. Run it on the machine alone, by name, with no Agora hub or standby running there (the tests say so when the port is
//! held and skip):
//! `cargo test -p agora --test vote_port_os -- --ignored --test-threads=1 --nocapture`
//! WHITE and the Mac run it before the maintainer's takeover drill (docs/reviews/2026-12-10-takeover-drill-runbook.md); a failing line
//! there is a firewall or permission to fix first, not a bug of the vote.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};
use std::time::Duration;

/// The vote's port (ADR-0086 Amendment E): the discovery port, 7446. On a machine where something holds it (a hub's discovery, a
/// standby) `AGORA_VOTE_OS_PORT` names another port to run the same checks on, which proves the machine's network and nothing about
/// 7446 itself: the real run on WHITE and the Mac leaves it unset.
fn port() -> u16 {
    std::env::var("AGORA_VOTE_OS_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(agora_hub::discovery::DISCOVERY_PORT)
}

/// The socket on the vote's port, or `None` with the reason said (the port is held by something that runs here).
fn bind_vote_port() -> Option<UdpSocket> {
    let p = port();
    match UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port())) {
        Ok(s) => {
            s.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            Some(s)
        }
        Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
            eprintln!(
                "skipped: UDP {p} is held on this machine (a hub, a standby or a second copy of this test): stop it and run again"
            );
            None
        }
        Err(e) => panic!(
            "UDP {p} cannot be bound on every IPv4 address: {e}. A firewall or a permission refuses it."
        ),
    }
}

/// This machine's own IPv4 addresses that are up, not loopback and not link-local: the ones a LAN peer would send to.
fn lan_addresses() -> Vec<Ipv4Addr> {
    agora_platform::interface_addresses()
        .unwrap_or_default()
        .into_iter()
        .filter(|a| a.up && !a.loopback)
        .filter_map(|a| match a.ip {
            IpAddr::V4(ip) if !ip.is_link_local() && !ip.is_unspecified() => Some(ip),
            _ => None,
        })
        .collect()
}

/// Sends `payload` from a socket of its own to `to` and reads it back on `listener`.
fn arrives(listener: &UdpSocket, to: SocketAddr, payload: &[u8]) -> Result<SocketAddr, String> {
    let sender = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).map_err(|e| format!("bind: {e}"))?;
    sender
        .set_broadcast(true)
        .map_err(|e| format!("broadcast: {e}"))?;
    sender
        .send_to(payload, to)
        .map_err(|e| format!("send to {to}: {e}"))?;
    let mut buf = [0u8; 64];
    match listener.recv_from(&mut buf) {
        Ok((n, from)) if &buf[..n] == payload => Ok(from),
        Ok((n, from)) => Err(format!("{n} bytes from {from} that are not the ones sent")),
        Err(e) => Err(format!("nothing arrived within 3 s ({e})")),
    }
}

#[test]
#[ignore = "binds UDP 7446 on this machine; run alone, by name"]
fn the_vote_port_binds_on_every_address_and_takes_a_datagram_at_this_machines_own_address() {
    let p = port();
    let Some(listener) = bind_vote_port() else {
        return;
    };
    let lan = lan_addresses();
    if lan.is_empty() {
        eprintln!("skipped: this machine has no LAN address that is up (no network)");
        return;
    }
    for ip in lan {
        let got = arrives(
            &listener,
            SocketAddr::from((ip, port())),
            b"agora-vote-os-unicast",
        );
        assert!(
            got.is_ok(),
            "a datagram to this machine's own address {ip}:{p} did not arrive: {got:?}. A firewall rule for inbound UDP {p} \
             (Windows) or the Local Network permission (macOS) is the usual cause."
        );
        eprintln!("unicast to {ip}:{p} arrived from {}", got.unwrap());
    }
}

#[test]
#[ignore = "binds UDP 7446 on this machine; run alone, by name"]
fn a_limited_broadcast_reaches_the_vote_port_of_this_machine() {
    let p = port();
    let Some(listener) = bind_vote_port() else {
        return;
    };
    if lan_addresses().is_empty() {
        eprintln!("skipped: this machine has no LAN address that is up (no network)");
        return;
    }
    let got = arrives(
        &listener,
        SocketAddr::from((Ipv4Addr::BROADCAST, port())),
        b"agora-vote-os-broadcast",
    );
    assert!(
        got.is_ok(),
        "a limited broadcast to 255.255.255.255:{p} did not reach this machine's own socket: {got:?}. The candidate's request goes \
         out that way (and to each network's directed broadcast), so this machine's own vote would not hear it either; on Windows a \
         firewall rule, on macOS the Local Network permission, on some Wi-Fi a router that drops broadcast."
    );
    eprintln!("broadcast arrived from {}", got.unwrap());
}

#[test]
#[ignore = "binds UDP 7446 on this machine; run alone, by name"]
fn the_vote_group_can_be_joined_on_an_ipv6_interface() {
    let p = port();
    let interfaces: Vec<u32> = agora_platform::interface_addresses()
        .unwrap_or_default()
        .into_iter()
        .filter(|a| a.up && !a.loopback && matches!(a.ip, IpAddr::V6(_)))
        .map(|a| a.index)
        .filter(|i| *i != 0)
        .collect::<std::collections::BTreeSet<u32>>()
        .into_iter()
        .collect();
    if interfaces.is_empty() {
        eprintln!("skipped: no IPv6 interface is up here (IPv6 off or no network)");
        return;
    }
    let socket = match UdpSocket::bind((Ipv6Addr::UNSPECIFIED, port())) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
            eprintln!("skipped: UDP {p} is held on this machine; stop what holds it and run again");
            return;
        }
        Err(e) => panic!("UDP {p} cannot be bound on every IPv6 address: {e}"),
    };
    let mut joined = 0;
    for index in interfaces {
        match socket.join_multicast_v6(&agora_hub::discovery::GROUP6, index) {
            Ok(()) => joined += 1,
            Err(e) => eprintln!(
                "interface {index}: the group {} was not joined: {e}",
                agora_hub::discovery::GROUP6
            ),
        }
    }
    assert!(
        joined > 0,
        "the vote's IPv6 group ff02::7446 was joined on no interface: IPv4 votes still work, so this only costs the IPv6 path"
    );
    eprintln!("joined the group on {joined} interface(s)");
}
