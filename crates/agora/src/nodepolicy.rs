//! Local file handling shared by commands that edit the machine's policy.

use std::{
    fs::{File, TryLockError},
    io,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use crate::{home, Opts};

pub(crate) const LOCK_FILE: &str = "policy.lock";

pub(crate) fn path(options: &Opts) -> PathBuf {
    options
        .data
        .clone()
        .unwrap_or_else(|| home().join("data"))
        .join(agora_node::daemon::POLICY_FILE)
}

/// Take this before reading a policy we may change. Dropping the handle releases it.
pub(crate) fn lock(policy: &Path) -> io::Result<File> {
    let dir = policy
        .parent()
        .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    agora_platform::ensure_private_dir(dir)?;
    let guard = agora_platform::open_lock_private(&dir.join(LOCK_FILE))?;
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        match guard.try_lock() {
            Ok(()) => return Ok(guard),
            Err(TryLockError::WouldBlock) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(TryLockError::WouldBlock) => return Err(io::Error::from(io::ErrorKind::TimedOut)),
            Err(TryLockError::Error(error)) => return Err(error),
        }
    }
}
