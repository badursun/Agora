//! ADR-0135 decision 2 (t-6820, step 4): when the hub makes a replay checkpoint ([`crate::hub::replay_checkpoint`]).
//!
//! A thread of its own looks every [`TICK`] and makes one when the newest is [`EVERY_EVENTS`] events behind the log, or [`EVERY`] old
//! with anything new after it; never more often than [`MIN_GAP`]. A try that fails (a full disk) still counts as a try: when the newest is
//! under [`EVERY_EVENTS`] behind, the next one waits [`EVERY`], not [`MIN_GAP`]; when it is over, one try per gap. At a clean
//! stop the hub makes a last one if the newest is behind by a tail a start would not mind ([`STOP_TAIL_MAX`] events), so the next start
//! is short. A hub that is fenced (stepped down for another, or its lease lapsed: ADR-0086) makes none: the database beside it may be
//! another hub's by now. The fence is checked right before the write, not held across it: a hub superseded in that window can still write
//! one file, which a start refuses (its anchors do not match the other hub's log), so it costs nothing.
//!
//! The checkpoint is made from the log, not from the hub's live view ([`crate::hub::replay_checkpoint::make`]), so no live state gets
//! into it and a hub's own requests never wait on it.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::hub::replay_checkpoint;
use crate::hub::Hub;

/// How often the thread looks.
pub const TICK: Duration = Duration::from_secs(30);
/// A checkpoint is due this many events after the newest.
pub const EVERY_EVENTS: u64 = 50_000;
/// A checkpoint is due this long after the last try, if anything came in since.
pub const EVERY: Duration = Duration::from_secs(3600);
/// No two tries are nearer than this (the first one is not held back).
pub const MIN_GAP: Duration = Duration::from_secs(300);
/// At a stop, a checkpoint is made only when the newest is at most this many events behind: the tail replay is then about 100 ms.
pub const STOP_TAIL_MAX: u64 = 100_000;

/// How a file is written: the caller's private, atomic write (`agora_platform::write_private`; this crate has no platform code).
pub type Write = fn(&Path, &[u8]) -> std::io::Result<()>;

/// Whether a checkpoint is due: `held` is the position of the newest checkpoint (if any), `newest` the log's, `since_try` how long ago
/// the last try was (`None`: none yet).
pub fn due(held: Option<u64>, newest: u64, since_try: Option<Duration>) -> bool {
    if since_try.is_some_and(|d| d < MIN_GAP) {
        return false;
    }
    let behind = newest.saturating_sub(held.unwrap_or(0));
    behind >= EVERY_EVENTS || (behind > 0 && since_try.is_none_or(|d| d >= EVERY))
}

/// Makes a checkpoint now unless the hub is fenced: the position it holds, or `None` when none was made.
fn make_unless_fenced(hub: &Hub, db: &Path, write: Write) -> Option<u64> {
    if hub.fenced().is_some() {
        return None;
    }
    match replay_checkpoint::make(hub.store(), db, &write) {
        Ok(made) => made,
        Err(e) => {
            crate::log_line!("hub: replay checkpoint not made ({e})");
            None
        }
    }
}

/// One look: makes a checkpoint if one is due. `since_try` is when the last try was, set when this one tries.
pub fn look(
    hub: &Hub,
    db: &Path,
    write: Write,
    since_try: &mut Option<Instant>,
    now: Instant,
) -> Option<u64> {
    let newest = hub.store().last_pos().ok()?;
    let held = replay_checkpoint::held_position(db);
    if !due(
        held,
        newest,
        since_try.map(|t| now.saturating_duration_since(t)),
    ) || hub.fenced().is_some()
    {
        return None;
    }
    *since_try = Some(now);
    let made = make_unless_fenced(hub, db, write);
    if let Some(pos) = made {
        crate::log_line!("hub: replay checkpoint made at position {pos}");
    }
    made
}

/// Looks on a thread of its own for as long as the process runs.
pub fn spawn(hub: Arc<Hub>, db: PathBuf, write: Write) {
    let _ = std::thread::Builder::new()
        .name("agora-replay-checkpoint".into())
        .spawn(move || {
            let mut since_try = None;
            loop {
                std::thread::sleep(TICK);
                look(&hub, &db, write, &mut since_try, Instant::now());
            }
        });
}

/// At a clean stop: a last checkpoint when the newest is behind by a tail of at most [`STOP_TAIL_MAX`] events (and by anything), and
/// the hub is not fenced. A longer tail is left to the scheduled one: a stop never waits on a long replay. The caller bounds the wait with a 1 s timeout; a write already running is cut at the runtime's
/// shutdown (about 2 s at most), and the older file stays.
pub fn at_stop(hub: &Hub, db: &Path, write: Write) -> Option<u64> {
    let newest = hub.store().last_pos().ok()?;
    let behind = newest.saturating_sub(replay_checkpoint::held_position(db).unwrap_or(0));
    if behind == 0 || behind > STOP_TAIL_MAX {
        return None;
    }
    make_unless_fenced(hub, db, write)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::store::{EventStore as _, SqliteStore};
    use agora_protocol::v1::{Event, HubRecord};
    use prost::Message as _;

    fn plain(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
        std::fs::write(path, bytes)
    }

    fn folder(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("agora-replay-watch-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn append(store: &SqliteStore, producer: &str, seq: u64) {
        let e = Event {
            producer_id: producer.into(),
            seq,
            ..Default::default()
        };
        store.append(producer, seq, 0, &e.encode_to_vec()).unwrap();
    }

    #[test]
    fn a_checkpoint_is_due_by_events_by_age_and_never_inside_the_gap() {
        let long = EVERY + Duration::from_secs(1);
        let gap = Duration::from_secs(10);
        // Nothing new: never.
        assert!(!due(Some(10), 10, None));
        assert!(!due(Some(10), 10, Some(long)));
        // New events: the first try is not held back; later tries wait for the age.
        assert!(due(None, 5, None));
        assert!(!due(Some(10), 11, Some(gap + MIN_GAP)));
        assert!(due(Some(10), 11, Some(long)));
        // Many new events: due as soon as the gap is over, not before.
        assert!(due(Some(10), 10 + EVERY_EVENTS, Some(MIN_GAP)));
        assert!(!due(Some(10), 10 + EVERY_EVENTS, Some(gap)));
        // A hub with no checkpoint and a long log makes one at its first look.
        assert!(due(None, 600_000, None));
    }

    #[test]
    fn a_look_makes_a_checkpoint_once_and_a_stop_makes_a_last_one() {
        let dir = folder("look");
        let db = dir.join("hub.db");
        let store = SqliteStore::open(&db).unwrap();
        append(&store, "n1", 1);
        append(&store, "n1", 2);
        let hub = Hub::open(store).unwrap();
        let mut since = None;
        let now = Instant::now();
        assert_eq!(look(&hub, &db, plain, &mut since, now), Some(2));
        assert_eq!(replay_checkpoint::held_position(&db), Some(2));
        // The next look is inside the gap, and nothing is new anyway.
        assert_eq!(
            look(&hub, &db, plain, &mut since, now + Duration::from_secs(60)),
            None
        );
        // New events, then a stop: a last one is made at once, without waiting for the age.
        append(hub.store(), "n1", 3);
        assert_eq!(at_stop(&hub, &db, plain), Some(3));
        assert_eq!(replay_checkpoint::held_position(&db), Some(3));
        // Nothing new: nothing made.
        assert_eq!(at_stop(&hub, &db, plain), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_fenced_hub_makes_no_checkpoint() {
        let dir = folder("fenced");
        let db = dir.join("hub.db");
        let store = SqliteStore::open(&db).unwrap();
        append(&store, "n1", 1);
        let record = HubRecord {
            epoch: 3,
            ..Default::default()
        };
        store
            .set_setting(crate::hub_record::SUPERSEDED_KEY, &record.encode_to_vec())
            .unwrap();
        let hub = Hub::open(store).unwrap();
        assert!(hub.fenced().is_some(), "the hub stepped down");
        let mut since = None;
        assert_eq!(look(&hub, &db, plain, &mut since, Instant::now()), None);
        assert_eq!(at_stop(&hub, &db, plain), None);
        assert_eq!(replay_checkpoint::held_position(&db), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_failing_write_is_a_log_line_not_a_panic_and_waits_for_the_gap() {
        let dir = folder("failing");
        let db = dir.join("hub.db");
        let store = SqliteStore::open(&db).unwrap();
        append(&store, "n1", 1);
        let hub = Hub::open(store).unwrap();
        let mut since = None;
        let now = Instant::now();
        fn refuse(_: &Path, _: &[u8]) -> std::io::Result<()> {
            Err(std::io::Error::other("disk full"))
        }
        assert_eq!(look(&hub, &db, refuse, &mut since, now), None);
        assert!(since.is_some(), "the try is counted");
        assert_eq!(
            look(&hub, &db, plain, &mut since, now + Duration::from_secs(1)),
            None,
            "inside the gap"
        );
        assert_eq!(
            look(&hub, &db, plain, &mut since, now + MIN_GAP + EVERY),
            Some(1)
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// On a copy of a real log (`AGORA_MEASURE_DB`): how long a stop's last checkpoint takes, with the newest checkpoint 1000, 50 000
    /// and (over the limit, so none) 200 000 events behind, and the first one a hub with none makes. Run alone, in a quiet window.
    #[test]
    #[ignore]
    fn zz_real_log_what_a_stop_and_a_first_checkpoint_cost() {
        let src = PathBuf::from(std::env::var("AGORA_MEASURE_DB").unwrap());
        let dir = folder("real");
        let db = dir.join("hub.db");
        for ext in ["", "-wal", "-shm"] {
            let from = PathBuf::from(format!("{}{ext}", src.display()));
            if from.exists() {
                std::fs::copy(&from, PathBuf::from(format!("{}{ext}", db.display()))).unwrap();
            }
        }
        let hub = Hub::open(SqliteStore::open(&db).unwrap()).unwrap();
        let newest = hub.store().last_pos().unwrap();
        let t = Instant::now();
        let first = make_unless_fenced(&hub, &db, plain);
        println!("MEASURE first checkpoint of a hub with none (whole log replay and write): {} ms, at {first:?}", t.elapsed().as_millis());
        let slots = |keep: u64| {
            // A checkpoint `keep` events behind the newest, made by a head copy of the log: here, a hub at that position.
            let head_dir = folder("real-head");
            let head = head_dir.join("hub.db");
            for ext in ["", "-wal", "-shm"] {
                let from = PathBuf::from(format!("{}{ext}", src.display()));
                if from.exists() {
                    std::fs::copy(&from, PathBuf::from(format!("{}{ext}", head.display())))
                        .unwrap();
                }
            }
            let store = SqliteStore::open(&head).unwrap();
            store
                .lock()
                .unwrap()
                .execute(
                    "DELETE FROM events WHERE pos > ?1",
                    [i64::try_from(newest - keep).unwrap()],
                )
                .unwrap();
            replay_checkpoint::make(&store, &db, &plain).unwrap();
            let _ = std::fs::remove_dir_all(&head_dir);
        };
        for behind in [1_000u64, 50_000, 200_000] {
            for slot in ["replay.0", "replay.1"] {
                let mut name = db.file_name().unwrap().to_os_string();
                name.push(format!(".{slot}"));
                let _ = std::fs::remove_file(db.with_file_name(name));
            }
            slots(behind);
            let t = Instant::now();
            let made = at_stop(&hub, &db, plain);
            println!("MEASURE a stop with the newest checkpoint {behind} events behind: {} ms, made {made:?}", t.elapsed().as_millis());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// On a copy of a real log (`AGORA_MEASURE_DB`): how long a store write waits while a checkpoint is being made (the whole log, the worst
    /// case, and a 50 000-event tail), against the same writes with nothing running. A writer thread appends one event a millisecond and
    /// times each. Run alone, in a quiet window.
    #[test]
    #[ignore]
    fn zz_real_log_what_a_concurrent_write_waits_while_a_checkpoint_is_made() {
        let src = PathBuf::from(std::env::var("AGORA_MEASURE_DB").unwrap());
        let dir = folder("waits");
        let db = dir.join("hub.db");
        for ext in ["", "-wal", "-shm"] {
            let from = PathBuf::from(format!("{}{ext}", src.display()));
            if from.exists() {
                std::fs::copy(&from, PathBuf::from(format!("{}{ext}", db.display()))).unwrap();
            }
        }
        let hub = Arc::new(Hub::open(SqliteStore::open(&db).unwrap()).unwrap());
        let writer = |hub: Arc<Hub>,
                      seq: Arc<std::sync::atomic::AtomicU64>,
                      stop: Arc<std::sync::atomic::AtomicBool>| {
            std::thread::spawn(move || {
                let mut waits = Vec::new();
                while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                    let n = seq.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let e = Event {
                        producer_id: "measure-writer".into(),
                        seq: n,
                        ..Default::default()
                    };
                    let t = Instant::now();
                    hub.store()
                        .append("measure-writer", n, 0, &e.encode_to_vec())
                        .unwrap();
                    waits.push(t.elapsed().as_secs_f64() * 1000.0);
                    std::thread::sleep(Duration::from_millis(1));
                }
                waits
            })
        };
        let report = |label: &str, mut w: Vec<f64>| {
            w.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let p99 = w[(w.len() * 99 / 100).min(w.len() - 1)];
            println!(
                "MEASURE {label}: {} writes, p99 {p99:.2} ms, max {:.2} ms",
                w.len(),
                w[w.len() - 1]
            );
        };
        let seq = Arc::new(std::sync::atomic::AtomicU64::new(1));
        // Nothing running: the baseline.
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let handle = writer(Arc::clone(&hub), Arc::clone(&seq), Arc::clone(&stop));
        std::thread::sleep(Duration::from_secs(2));
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        report("no checkpoint running", handle.join().unwrap());
        // The whole log (no checkpoint yet), then a 50 000-event tail.
        for (label, behind) in [
            ("a checkpoint over the whole log", None),
            ("a checkpoint over a 50 000-event tail", Some(50_000u64)),
        ] {
            if let Some(behind) = behind {
                for slot in ["replay.0", "replay.1"] {
                    let mut name = db.file_name().unwrap().to_os_string();
                    name.push(format!(".{slot}"));
                    let _ = std::fs::remove_file(db.with_file_name(name));
                }
                // A checkpoint 50 000 events behind: made on an earlier state of the log, here by replaying the log up to there.
                let early = folder("waits-early");
                let early_db = early.join("hub.db");
                for ext in ["", "-wal", "-shm"] {
                    let from = PathBuf::from(format!("{}{ext}", src.display()));
                    if from.exists() {
                        std::fs::copy(&from, PathBuf::from(format!("{}{ext}", early_db.display())))
                            .unwrap();
                    }
                }
                let early_store = SqliteStore::open(&early_db).unwrap();
                let cut = hub.store().last_pos().unwrap() - behind - 10; // the writer added a few events above the copy's end
                early_store
                    .lock()
                    .unwrap()
                    .execute(
                        "DELETE FROM events WHERE pos > ?1",
                        [i64::try_from(cut).unwrap()],
                    )
                    .unwrap();
                replay_checkpoint::make(&early_store, &db, &plain).unwrap();
                let _ = std::fs::remove_dir_all(&early);
            }
            let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
            let handle = writer(Arc::clone(&hub), Arc::clone(&seq), Arc::clone(&stop));
            std::thread::sleep(Duration::from_millis(300));
            let t = Instant::now();
            let made = make_unless_fenced(&hub, &db, plain);
            let took = t.elapsed();
            std::thread::sleep(Duration::from_millis(300));
            stop.store(true, std::sync::atomic::Ordering::Relaxed);
            let w = handle.join().unwrap();
            println!("MEASURE {label}: made {made:?} in {} ms", took.as_millis());
            report(&format!("writes during the whole run of {label}"), w);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
