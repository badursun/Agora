//! ADR-0067 Amendment A3 (t-6760): turning Tailscale access on or off on the machine the hub runs on, from the owner's window.
//!
//! The node checks the request ([`crate::grants::Grants::remote_access_action`]: a trusted device's signature over
//! `agora-remote-access-v1`, this node's id, an expiry at most 5 minutes ahead, a nonce used once) and its own policy
//! (`remote.from_window`), then hands the operation to the [`Runner`] the `agora` program installed: the same code as
//! `agora remote tailscale --serve` and `agora remote off`. This crate cannot do that itself (the code lives in the program that also
//! reads the hub's folder), so without an installed runner the capability is not offered.

use std::path::Path;
use std::sync::{Arc, Mutex};

use agora_protocol::v1;
use agora_protocol::{Error, ErrorCode};

pub use agora_protocol::handshake::REMOTE_ACCESS_V1 as CAPABILITY;

/// `<data>/remote-access.log`: one line for each signed request this node checked (when, `remote.access`, the signing device, `by=` the
/// operation, and `done`, the refusal's code or the error's code). Best effort; nothing a hub sends can add a line.
pub const LOG_FILE: &str = "remote-access.log";

/// What one verified request asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ask {
    pub operation: v1::RemoteAccessOp,
    /// `0`: the default HTTPS port (and always for `off`).
    pub port: u16,
}

/// Runs a verified request on this machine. Never called for an unsigned, stale, repeated or forbidden request.
pub trait Runner: Send + Sync {
    fn run(&self, ask: Ask) -> v1::RemoteAccessResult;
}

static RUNNER: Mutex<Option<Arc<dyn Runner>>> = Mutex::new(None);

/// The program installs the runner once, before the node starts (tests install their own and clear it with [`uninstall`]).
pub fn install(runner: Arc<dyn Runner>) {
    *RUNNER.lock().unwrap_or_else(|e| e.into_inner()) = Some(runner);
}

pub fn uninstall() {
    *RUNNER.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

pub(crate) fn runner() -> Option<Arc<dyn Runner>> {
    RUNNER.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Whether this node offers `remote.access.v1`: a runner is installed and its policy in `data` does not forbid it (`remote.from_window`,
/// read at each dial, so an owner's `off` takes effect at the next connection and, for a request, at once).
pub fn offered_for(data: Option<&Path>) -> bool {
    runner().is_some()
        && data.is_some_and(|d| {
            !crate::daemon::read_policy(&d.join(crate::daemon::POLICY_FILE)).remote_from_window_off
        })
}

/// The node's side of one request: policy, signature, then the runner. `Err` for every refusal that changed nothing; a refusal of the
/// operation itself (no password, a port in use, ...) is an `Ok` result that names it (`RemoteAccessResult.refusal`).
pub struct Service {
    pub(crate) grants: Arc<crate::grants::Grants>,
    pub(crate) data_dir: std::path::PathBuf,
    pub(crate) node_id: String,
}

impl Service {
    pub fn new(
        grants: Arc<crate::grants::Grants>,
        data_dir: std::path::PathBuf,
        node_id: String,
    ) -> Self {
        Self {
            grants,
            data_dir,
            node_id,
        }
    }

    pub fn answer(&self, r: &v1::RemoteAccess, now: u64) -> Result<v1::RemoteAccessResult, Error> {
        let runner = runner().ok_or_else(|| {
            Error::new(ErrorCode::ProtocolCapabilityMissing).with("capability", CAPABILITY)
        })?;
        // The policy is read for each request, so an `off` written since the last dial holds at once. Said before the signature: it
        // reveals nothing a person who set it does not know.
        if crate::daemon::read_policy(&self.data_dir.join(crate::daemon::POLICY_FILE))
            .remote_from_window_off
        {
            return Err(Error::new(ErrorCode::NodePolicyDenied)
                .with("rule", "remote_from_window_off")
                .with("node_id", self.node_id.as_str()));
        }
        let log = self.data_dir.join(LOG_FILE);
        let word = agora_protocol::remote_access::operation_word(r.operation).unwrap_or("unknown");
        let ask = self.grants.remote_access_action(r, now).inspect_err(|e| {
            crate::device_trust::audit(
                &log,
                now,
                "remote.access",
                &r.signer_device_id,
                word,
                e.code.as_str(),
            );
        })?;
        let mut result = runner.run(ask);
        result.operation = ask.operation as i32;
        // The machine's own record of what a signed request did (the hub keeps its own row): the device, the operation, and how it ended.
        let outcome = if result.refusal.is_empty() {
            "done"
        } else {
            result.refusal.as_str()
        };
        crate::device_trust::audit(
            &log,
            now,
            "remote.access",
            &r.signer_device_id,
            word,
            outcome,
        );
        Ok(result)
    }
}
