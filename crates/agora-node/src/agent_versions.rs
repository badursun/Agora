//! ADR-0181: the selected installed program and its update evidence, read only on demand.

use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, MutexGuard,
    },
    time::{Duration, Instant, UNIX_EPOCH},
};

use agora_adapters::manifest::UpdateSpec;
use agora_protocol::v1;
use serde::{Deserialize, Serialize};

use crate::{
    doctor::{self, Found},
    self_updates,
};

const HISTORY_FILE: &str = "agent-version-history.json";
pub(crate) const MAX_KINDS: usize = 128;
const MAX_HISTORY_BYTES: u64 = 256 * 1024;
const REFRESH_INTERVAL: Duration = Duration::from_secs(10);
const PROBE_TTL: Duration = Duration::from_secs(300);
const REFRESH_BUDGET: Duration = Duration::from_secs(8);

pub(crate) struct Candidate {
    pub kind: String,
    pub program: String,
    pub install_dirs: Vec<PathBuf>,
    pub update: Option<UpdateSpec>,
}

type CandidatesFn = dyn Fn() -> (Vec<Candidate>, Vec<String>) + Send + Sync;

#[derive(Clone, Default, Deserialize, Serialize)]
struct History {
    check: Option<Check>,
    update: Option<Update>,
}

#[derive(Clone, Deserialize, Serialize)]
struct Check {
    stamp: Option<String>,
    at_ms: u64,
    failed: bool,
    installed: Option<String>,
    latest: Option<String>,
}

#[derive(Clone, Deserialize, Serialize)]
struct Update {
    stamp: String,
    at_ms: u64,
    from: String,
    to: String,
}

#[derive(Eq, Hash, PartialEq)]
struct Probe {
    stamp: String,
    argv: Vec<String>,
    regex: String,
}

#[derive(Default)]
struct Snapshot {
    rows: Vec<v1::AgentVersionInfo>,
    at: Option<Instant>,
    refreshing: bool,
    revision: u64,
}

pub(crate) struct AgentVersions {
    home: PathBuf,
    data: PathBuf,
    candidates: Arc<CandidatesFn>,
    redact: Arc<self_updates::TextFn>,
    busy: Arc<AtomicBool>,
    snapshot: Mutex<Snapshot>,
    probes: Mutex<HashMap<Probe, (Instant, String)>>,
    history: Mutex<BTreeMap<String, History>>,
}

fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl AgentVersions {
    pub(crate) fn new(
        home: PathBuf,
        data: PathBuf,
        busy: Arc<AtomicBool>,
        candidates: Arc<CandidatesFn>,
        redact: Arc<self_updates::TextFn>,
    ) -> Self {
        let history: BTreeMap<String, History> = agora_platform::read_small_regular_file_no_follow(
            &data.join(HISTORY_FILE),
            MAX_HISTORY_BYTES,
        )
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
        Self {
            home,
            data,
            candidates,
            redact,
            busy,
            snapshot: Mutex::default(),
            probes: Mutex::default(),
            history: Mutex::new(
                history
                    .into_iter()
                    .filter(|(kind, _)| kind_valid(kind))
                    .take(MAX_KINDS)
                    .collect(),
            ),
        }
    }

    /// Take a cached snapshot immediately. No child process, manifest lookup or disk access on the command reader.
    pub(crate) fn list(self: &Arc<Self>) -> v1::AgentVersionsResult {
        let mut snapshot = lock(&self.snapshot);
        if !snapshot.refreshing
            && snapshot
                .at
                .is_none_or(|at| at.elapsed() >= REFRESH_INTERVAL)
        {
            let node = Arc::clone(self);
            let revision = snapshot.revision;
            snapshot.refreshing = std::thread::Builder::new()
                .name("agora-agent-versions".into())
                .spawn(move || node.refresh(revision))
                .is_ok();
        }
        v1::AgentVersionsResult {
            versions: snapshot.rows.clone(),
            refreshing: snapshot.refreshing,
        }
    }

    fn refresh(&self, revision: u64) {
        let start = Instant::now();
        let policy = crate::daemon::read_policy(&self.data.join(crate::daemon::POLICY_FILE));
        let allow_probe = self_updates::offered(&policy);
        let (candidates, scrub) = (self.candidates)();
        let mut probes = std::mem::take(&mut *lock(&self.probes));
        probes.retain(|_, (at, _)| at.elapsed() < PROBE_TTL);
        let rows: Vec<_> = candidates
            .into_iter()
            .take(MAX_KINDS)
            .filter_map(|kind| self.version(kind, &scrub, allow_probe, start, &mut probes))
            .collect();
        if probes.len() > MAX_KINDS * 2 {
            probes.clear();
        }
        let mut snapshot = lock(&self.snapshot);
        if snapshot.revision == revision {
            *lock(&self.probes) = probes;
            snapshot.rows = rows;
            snapshot.at = Some(Instant::now());
        }
        snapshot.refreshing = false;
    }

    fn version(
        &self,
        candidate: Candidate,
        scrub: &[String],
        allow_probe: bool,
        start: Instant,
        probes: &mut HashMap<Probe, (Instant, String)>,
    ) -> Option<v1::AgentVersionInfo> {
        use v1::AgentVersionSource::{Managed, Personal};
        let found = doctor::locate_with(&self.home, &candidate.program, &candidate.install_dirs)?;
        let (source, detected, stamp) = match found {
            Found::Agora(_, version) => (Managed, version, None),
            Found::You(path) => {
                let stamp = program_stamp(&path);
                let mut detected = String::new();
                if let (Some(spec), Some(stamp)) = (candidate.update.as_ref(), stamp.as_ref()) {
                    if allow_probe {
                        let key = Probe {
                            stamp: stamp.clone(),
                            argv: spec.version_argv(&candidate.program),
                            regex: spec.version_regex.clone(),
                        };
                        if let Some((_, value)) = probes.get(&key) {
                            detected.clone_from(value);
                        } else {
                            let budget = REFRESH_BUDGET.saturating_sub(start.elapsed());
                            if !budget.is_zero() && !self.busy.swap(true, Ordering::AcqRel) {
                                let _slot = ProbeSlot(&self.busy);
                                detected = self_updates::probe(
                                    &path,
                                    &key.argv,
                                    &self.data,
                                    scrub,
                                    budget.min(self_updates::PROBE_LIMIT),
                                )
                                .and_then(|out| spec.read_version(&out))
                                .and_then(|value| version_text(&(self.redact)(&value)))
                                .filter(|_| program_stamp(&path).as_ref() == Some(stamp))
                                .unwrap_or_default();
                                probes.insert(key, (Instant::now(), detected.clone()));
                            }
                        }
                    }
                }
                (Personal, detected, stamp)
            }
        };
        let row = v1::AgentVersionInfo {
            kind: candidate.kind,
            source: source as i32,
            detected_version: detected,
            check_supported: source == Personal
                && allow_probe
                && candidate
                    .update
                    .as_ref()
                    .is_some_and(|s| !s.check.is_empty()),
            last_check: None,
            last_update: None,
        };
        Some(with_history(row, stamp.as_deref(), &lock(&self.history)))
    }

    /// Called by the authorised updater's completion hook. A check never becomes an installed update.
    pub(crate) fn record(&self, event: &v1::AgentSelfUpdateFinished, executable: Option<&Path>) {
        if !kind_valid(&event.kind) {
            return;
        }
        let stamp = executable.and_then(program_stamp);
        let at_ms = crate::grants::now_ms();
        let from = version_text(&(self.redact)(&event.from_version));
        let to = version_text(&(self.redact)(&event.to_version));
        let mut history = lock(&self.history);
        let entry = history.entry(event.kind.clone()).or_default();
        if event.check {
            entry.check = Some(Check {
                stamp,
                at_ms,
                failed: !event.error_code.is_empty(),
                installed: from,
                latest: version_text(&(self.redact)(&event.latest_version)),
            });
        } else {
            // An attempted update invalidates an earlier check, even when it fails before the after-probe.
            entry.check = None;
            if let (Some(stamp), Some(to), true) = (stamp, to, event.error_code.is_empty()) {
                entry.update = Some(Update {
                    stamp,
                    at_ms,
                    from: from.unwrap_or_default(),
                    to,
                });
            }
        }
        if history.len() > MAX_KINDS {
            if let Some(oldest) = history
                .iter()
                .min_by_key(|(_, entry)| {
                    entry
                        .check
                        .as_ref()
                        .map_or(0, |row| row.at_ms)
                        .max(entry.update.as_ref().map_or(0, |row| row.at_ms))
                })
                .map(|(kind, _)| kind.clone())
            {
                history.remove(&oldest);
            }
        }
        if let Ok(bytes) = serde_json::to_vec(&*history) {
            let _ = agora_platform::write_private_durable(&self.data.join(HISTORY_FILE), &bytes);
        }
        drop(history);
        let mut snapshot = lock(&self.snapshot);
        lock(&self.probes).clear();
        snapshot.rows.retain(|row| row.kind != event.kind);
        snapshot.at = None;
        snapshot.revision = snapshot.revision.wrapping_add(1);
    }
}

struct ProbeSlot<'a>(&'a AtomicBool);
impl Drop for ProbeSlot<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

fn with_history(
    mut row: v1::AgentVersionInfo,
    stamp: Option<&str>,
    history: &BTreeMap<String, History>,
) -> v1::AgentVersionInfo {
    use v1::AgentVersionCheckOutcome::{Available, Current, Failed, Unspecified};
    let Some(entry) = history.get(&row.kind) else {
        return row;
    };
    if row.source() != v1::AgentVersionSource::Personal {
        return row;
    }
    if let Some(check) = &entry.check {
        if (stamp.is_some() && check.stamp.as_deref() == stamp)
            || (check.stamp.is_none() && check.failed)
        {
            let (outcome, offered_version) = if check.failed {
                (Failed, String::new())
            } else if check.installed.as_deref() == Some(row.detected_version.as_str()) {
                match (check.latest.as_deref(), check.installed.as_deref()) {
                    (Some(latest), Some(installed)) if latest == installed => {
                        (Current, String::new())
                    }
                    (Some(latest), Some(_)) if version_text(latest).is_some() => {
                        (Available, latest.to_string())
                    }
                    _ => (Unspecified, String::new()),
                }
            } else {
                (Unspecified, String::new())
            };
            row.last_check = Some(v1::AgentVersionCheck {
                at_ms: check.at_ms,
                outcome: outcome as i32,
                offered_version,
            });
        }
    }
    if let Some(update) = entry.update.as_ref().filter(|update| {
        Some(update.stamp.as_str()) == stamp
            && (row.detected_version.is_empty() || update.to == row.detected_version)
    }) {
        if let Some(to_version) = version_text(&update.to) {
            row.last_update = Some(v1::AgentVersionUpdate {
                at_ms: update.at_ms,
                from_version: version_text(&update.from).unwrap_or_default(),
                to_version,
            });
        }
    }
    row
}

fn kind_valid(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

fn version_text(value: &str) -> Option<String> {
    let first = value
        .strip_prefix('v')
        .unwrap_or(value)
        .as_bytes()
        .first()?;
    (first.is_ascii_digit()
        && value.len() <= 64
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'+' | b'_')))
    .then(|| value.to_string())
}

/// Record only a fingerprint. The executable's path and file details stay on the node.
fn program_stamp(path: &Path) -> Option<String> {
    let path = path.canonicalize().ok()?;
    let meta = path.metadata().ok()?;
    if !meta.is_file() {
        return None;
    }
    let modified = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    let created = meta
        .created()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok());
    let mut stamp = ring::digest::Context::new(&ring::digest::SHA256);
    stamp.update(path.as_os_str().as_encoded_bytes());
    stamp.update(&meta.len().to_be_bytes());
    stamp.update(&modified.as_nanos().to_be_bytes());
    if let Some(created) = created {
        stamp.update(&created.as_nanos().to_be_bytes());
    }
    Some(crate::device_trust::hex(stamp.finish().as_ref()))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::fs;

    struct Scratch(PathBuf);
    impl Scratch {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "agora-agent-versions-{}-{name}",
                std::process::id()
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn store(data: &Path) -> AgentVersions {
        AgentVersions::new(
            data.to_path_buf(),
            data.to_path_buf(),
            Arc::new(AtomicBool::new(false)),
            Arc::new(|| (Vec::new(), Vec::new())),
            Arc::new(str::to_string),
        )
    }

    fn row(version: &str) -> v1::AgentVersionInfo {
        v1::AgentVersionInfo {
            kind: "codex".into(),
            source: v1::AgentVersionSource::Personal as i32,
            detected_version: version.into(),
            ..Default::default()
        }
    }

    #[test]
    fn history_survives_restart_but_evidence_belongs_to_the_program_it_measured() {
        let data = Scratch::new("restart");
        let executable = data.path().join("codex");
        fs::write(&executable, "an updated program").unwrap();
        let service = store(data.path());
        let kind = "codex".to_string();
        service.record(
            &v1::AgentSelfUpdateFinished {
                kind: kind.clone(),
                from_version: "1.0.0".into(),
                to_version: "1.0.1".into(),
                ..Default::default()
            },
            Some(&executable),
        );
        service.record(
            &v1::AgentSelfUpdateFinished {
                kind: kind.clone(),
                check: true,
                from_version: "1.0.1".into(),
                to_version: "1.0.1".into(),
                latest_version: "1.0.2".into(),
                ..Default::default()
            },
            Some(&executable),
        );
        let reopened = store(data.path());
        let first = program_stamp(&executable).unwrap();
        let evidence = with_history(row("1.0.1"), Some(&first), &lock(&reopened.history));
        let check = evidence.last_check.unwrap();
        assert_eq!(check.outcome(), v1::AgentVersionCheckOutcome::Available);
        assert_eq!(check.offered_version, "1.0.2");
        assert_eq!(evidence.last_update.unwrap().from_version, "1.0.0");
        let opaque = with_history(row(""), Some(&first), &lock(&reopened.history));
        assert_eq!(
            opaque.last_check.unwrap().outcome(),
            v1::AgentVersionCheckOutcome::Unspecified
        );

        fs::write(&executable, "a different and longer program").unwrap();
        let replacement = program_stamp(&executable).unwrap();
        assert_ne!(replacement, first);
        let evidence = with_history(row("1.0.2"), Some(&replacement), &lock(&reopened.history));
        assert!(evidence.last_check.is_none());
        assert!(evidence.last_update.is_none());
    }

    #[test]
    fn a_failed_check_never_makes_the_version_current_or_records_an_update() {
        let data = Scratch::new("failed");
        let service = store(data.path());
        service.record(
            &v1::AgentSelfUpdateFinished {
                kind: "codex".into(),
                check: true,
                from_version: "1.0.0".into(),
                latest_version: "1.0.0".into(),
                error_code: "agent.update.failed".into(),
                ..Default::default()
            },
            None,
        );
        let evidence = with_history(row("1.0.0"), Some("stamp"), &lock(&service.history));
        let check = evidence.last_check.unwrap();
        assert_eq!(check.outcome(), v1::AgentVersionCheckOutcome::Failed);
        assert!(check.offered_version.is_empty());
        assert!(evidence.last_update.is_none());
    }

    #[cfg(unix)]
    #[test]
    fn probes_are_shared_while_the_program_is_unchanged_including_failures() {
        use std::os::unix::fs::PermissionsExt;

        let data = Scratch::new("cache");
        let executable = data.path().join("probe");
        let calls = data.path().join("calls");
        let replace = |body: &str| {
            fs::write(
                &executable,
                format!("#!/bin/sh\nprintf x >> calls\n{body}\n"),
            )
            .unwrap();
            fs::set_permissions(&executable, fs::Permissions::from_mode(0o700)).unwrap();
        };
        let service = store(data.path());
        let candidate = || Candidate {
            kind: "codex".into(),
            program: executable.to_str().unwrap().into(),
            install_dirs: Vec::new(),
            update: Some(serde_json::from_str(r#"{"command":["probe","update"]}"#).unwrap()),
        };
        let mut probes = HashMap::new();
        let mut read = || {
            service
                .version(candidate(), &[], true, Instant::now(), &mut probes)
                .unwrap()
                .detected_version
        };

        replace("printf '1.0.0\\n'");
        assert_eq!(read(), "1.0.0");
        assert_eq!(read(), "1.0.0");
        assert_eq!(fs::read_to_string(&calls).unwrap(), "x");
        replace("exit 91");
        assert!(read().is_empty());
        assert!(read().is_empty());
        assert_eq!(fs::read_to_string(&calls).unwrap(), "xx");
    }

    #[test]
    fn a_cold_read_starts_one_worker_and_returns_while_probe_inputs_are_unavailable() {
        use std::{sync::mpsc, thread};
        let data = Scratch::new("cold-read");
        let (entered, wait) = mpsc::channel();
        let (release, block) = mpsc::channel();
        let block = Mutex::new(block);
        let service = Arc::new(AgentVersions::new(
            data.path().to_path_buf(),
            data.path().to_path_buf(),
            Arc::new(AtomicBool::new(false)),
            Arc::new(move || {
                entered.send(()).unwrap();
                lock(&block).recv().unwrap();
                (Vec::new(), Vec::new())
            }),
            Arc::new(str::to_string),
        ));
        assert!(service.list().refreshing);
        wait.recv_timeout(Duration::from_secs(2)).unwrap();
        assert!(service.list().refreshing);
        assert!(wait.try_recv().is_err());
        release.send(()).unwrap();
        let limit = Instant::now() + Duration::from_secs(2);
        while service.list().refreshing {
            assert!(Instant::now() < limit);
            thread::sleep(Duration::from_millis(5));
        }
    }
}
