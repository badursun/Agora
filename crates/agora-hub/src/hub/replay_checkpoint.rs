//! The replay checkpoint (ADR-0135 decision 2, t-6820): the durable projection at a committed position, kept beside the hub's database
//! so a start can read it and replay only the events after it. This file writes and reads the bytes; the schedule and the restore at
//! start are other steps.
//!
//! Two files next to the database (`<db>.replay.0` and `<db>.replay.1`) hold the latest two. They are not in the database, so they are
//! never fed to a standby, exported, or counted in its schema (the database keeps its version and an older hub still opens it); a
//! checkpoint is only a cache of the log, and a copy of the database without them just replays. A new checkpoint is written to a
//! temporary file and renamed over the slot that holds the older one (or an empty or unreadable one), so the latest stays until the
//! new one is whole. A checkpoint is used only if it is whole and from this very build:
//!
//! - the magic and format, and the build's version string (a checkpoint written by an older or newer build is ignored, so no layout
//!   change can be read by the wrong code; the first start after an update replays the whole log, as it does today);
//! - a sha-256 over its body;
//! - the position still holds the event the checkpoint was taken at (its payload hash), and no later position is claimed than the
//!   log has. A log that was swapped or cut back under it is refused.
//!
//! Anything else is not an error: [`read`] says `None` and the caller replays (the older slot first).
#![allow(dead_code)]

use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use super::task_history::History;
use crate::projection::snap::{Reader, Snap};
use crate::projection::View;
use crate::store::{EventStore, StoreError};

const MAGIC: &[u8] = b"agora-checkpoint\0";
const FORMAT: u32 = 1;
const SLOTS: [&str; 2] = ["replay.0", "replay.1"];
/// The build that wrote it: a checkpoint of another build is not read.
const BUILD: &str = env!("CARGO_PKG_VERSION");

/// How a slot is written: the caller's private, atomic write.
pub(super) type Put<'a> = &'a dyn Fn(&Path, &[u8]) -> std::io::Result<()>;

/// A checkpoint as [`read`] gives it back.
pub(super) struct Restored {
    pub(super) view: View,
    pub(super) history: History,
    /// The position of the last event folded in.
    pub(super) pos: u64,
}

fn digest(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// The payload hash of the event at `pos`, or `None` if the log has no event there.
fn event_hash(store: &impl EventStore, pos: u64) -> Result<Option<[u8; 32]>, StoreError> {
    let Some(before) = pos.checked_sub(1) else {
        return Ok(None);
    };
    Ok(store
        .events_after(before, 1)?
        .into_iter()
        .next()
        .filter(|e| e.pos == pos)
        .map(|e| digest(&e.payload)))
}

fn encode(view: &View, history: &History, pos: u64, at_event: [u8; 32]) -> Vec<u8> {
    let mut body = Vec::new();
    view.put(&mut body);
    history.put(&mut body);
    let mut out = Vec::with_capacity(body.len() + 160);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&FORMAT.to_le_bytes());
    out.extend_from_slice(&(BUILD.len() as u32).to_le_bytes());
    out.extend_from_slice(BUILD.as_bytes());
    out.extend_from_slice(&pos.to_le_bytes());
    out.extend_from_slice(&at_event);
    out.extend_from_slice(&(body.len() as u64).to_le_bytes());
    out.extend_from_slice(&digest(&body));
    out.extend_from_slice(&body);
    out
}

/// A checkpoint's bytes cut into what they say, checked against themselves only (not against the log).
fn decode(bytes: &[u8]) -> Option<(Restored, [u8; 32])> {
    let rest = bytes.strip_prefix(MAGIC)?;
    let (format, rest) = rest.split_first_chunk::<4>()?;
    if u32::from_le_bytes(*format) != FORMAT {
        return None;
    }
    let (build_len, rest) = rest.split_first_chunk::<4>()?;
    let build_len = usize::try_from(u32::from_le_bytes(*build_len)).ok()?;
    let (build, rest) = rest.split_at_checked(build_len)?;
    if build != BUILD.as_bytes() {
        return None;
    }
    let (pos, rest) = rest.split_first_chunk::<8>()?;
    let (at_event, rest) = rest.split_first_chunk::<32>()?;
    let (body_len, rest) = rest.split_first_chunk::<8>()?;
    let (body_sum, body) = rest.split_first_chunk::<32>()?;
    if u64::from_le_bytes(*body_len) != body.len() as u64 || digest(body) != *body_sum {
        return None;
    }
    let mut r = Reader { bytes: body };
    let view = View::get(&mut r)?;
    let history = History::get(&mut r)?;
    r.bytes.is_empty().then_some(())?;
    Some((
        Restored {
            view,
            history,
            pos: u64::from_le_bytes(*pos),
        },
        *at_event,
    ))
}

/// The file of `slot` beside the database at `db`.
fn slot_path(db: &Path, slot: &str) -> PathBuf {
    let mut name = db.file_name().unwrap_or_default().to_os_string();
    name.push(".");
    name.push(slot);
    db.with_file_name(name)
}

/// The checkpoint a slot holds, if whole and still true of the log.
fn read_slot(
    store: &impl EventStore,
    db: &Path,
    slot: &str,
) -> Result<Option<Restored>, StoreError> {
    let bytes = match std::fs::read(slot_path(db, slot)) {
        Ok(bytes) => bytes,
        // Missing, unreadable, a directory: nothing to restore from here.
        Err(_) => return Ok(None),
    };
    let Some((restored, at_event)) = decode(&bytes) else {
        return Ok(None);
    };
    Ok((event_hash(store, restored.pos)? == Some(at_event)).then_some(restored))
}

/// Keeps `view` and `history`, as of `pos`, beside the database at `db`, in the slot that holds the older checkpoint. `pos` must be the
/// last position folded into both. Nothing is kept if the log has no event at `pos`. `put` is the caller's private, atomic write
/// (`agora_platform::write_private`: `0600` on Unix, a protected ACL on Windows, a temporary file renamed over the slot, no handle
/// held after it; this crate has no platform code), so a failed write leaves the slots as they were.
pub(super) fn write(
    store: &impl EventStore,
    db: &Path,
    view: &View,
    history: &History,
    pos: u64,
    put: Put,
) -> Result<bool, StoreError> {
    let Some(at_event) = event_hash(store, pos)? else {
        return Ok(false);
    };
    // The slot to overwrite: an empty or unreadable one, else the one with the smaller position (the older checkpoint).
    let held = [
        read_slot(store, db, SLOTS[0])?.map(|r| r.pos),
        read_slot(store, db, SLOTS[1])?.map(|r| r.pos),
    ];
    let target = match held {
        [None, _] => SLOTS[0],
        [_, None] => SLOTS[1],
        [Some(a), Some(b)] if a <= b => SLOTS[0],
        _ => SLOTS[1],
    };
    put(
        &slot_path(db, target),
        &encode(view, history, pos, at_event),
    )
    .map_err(|e| StoreError(format!("replay checkpoint: {e}")))?;
    Ok(true)
}

/// The newest checkpoint that is whole and true of the log, or `None` (replay everything).
pub(super) fn read(store: &impl EventStore, db: &Path) -> Result<Option<Restored>, StoreError> {
    let mut best: Option<Restored> = None;
    for slot in SLOTS {
        if let Some(r) = read_slot(store, db, slot)? {
            if best.as_ref().is_none_or(|b| r.pos > b.pos) {
                best = Some(r);
            }
        }
    }
    Ok(best)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::projection::tests::{ev, started, state};
    use crate::store::SqliteStore;
    use agora_protocol::v1::{AgentState, Event};
    use prost::Message as _;

    /// A folder of its own for a test's slots, removed at the end.
    struct Dir(PathBuf);
    impl Dir {
        fn new(name: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("agora-replay-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
        fn db(&self) -> PathBuf {
            self.0.join("hub.db")
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn log(n: u64) -> (SqliteStore, View) {
        let store = SqliteStore::open_in_memory().unwrap();
        let mut view = View::default();
        let first = ev("n1", 1, started("a"));
        store.append("n1", 1, 0, &first.encode_to_vec()).unwrap();
        view.apply_at(1, &first);
        for seq in 2..=n {
            let e = ev("n1", seq, state("a", AgentState::Working, true));
            store.append("n1", seq, 0, &e.encode_to_vec()).unwrap();
            view.apply_at(seq, &e);
        }
        (store, view)
    }

    /// What a test writes with: a temporary file renamed over the slot, as `agora_platform::write_private` does (without its mode).
    fn plain(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
        let mut name = path.file_name().unwrap().to_os_string();
        name.push(".tmp");
        let temp = path.with_file_name(name);
        std::fs::write(&temp, bytes)?;
        std::fs::rename(&temp, path)
    }

    fn slot_pos(store: &SqliteStore, db: &Path, slot: &str) -> Option<u64> {
        read_slot(store, db, slot).unwrap().map(|r| r.pos)
    }

    #[test]
    fn a_checkpoint_reads_back_what_was_written() {
        let dir = Dir::new("roundtrip");
        let (store, view) = log(5);
        assert!(read(&store, &dir.db()).unwrap().is_none(), "none yet");
        assert!(write(&store, &dir.db(), &view, &History::default(), 5, &plain).unwrap());
        let back = read(&store, &dir.db()).unwrap().expect("one");
        assert_eq!(back.pos, 5);
        assert!(back.view == view);
        assert!(back.history == History::default());
    }

    #[test]
    fn the_latest_two_are_kept_and_the_newest_wins() {
        let dir = Dir::new("two");
        let (store, view) = log(9);
        for pos in [3, 6, 9] {
            assert!(write(&store, &dir.db(), &view, &History::default(), pos, &plain).unwrap());
        }
        // 3 was overwritten by 9; 6 and 9 remain, and no temporary file is left.
        let mut held: Vec<u64> = SLOTS
            .iter()
            .map(|s| slot_pos(&store, &dir.db(), s).unwrap())
            .collect();
        held.sort_unstable();
        assert_eq!(held, [6, 9]);
        assert_eq!(read(&store, &dir.db()).unwrap().unwrap().pos, 9);
        assert_eq!(std::fs::read_dir(&dir.0).unwrap().count(), 2);
    }

    #[test]
    fn a_damaged_newest_falls_back_to_the_older_and_both_damaged_to_nothing() {
        let dir = Dir::new("damaged");
        let db = dir.db();
        let (store, view) = log(9);
        write(&store, &db, &view, &History::default(), 4, &plain).unwrap();
        write(&store, &db, &view, &History::default(), 8, &plain).unwrap();
        let newest = SLOTS
            .iter()
            .find(|s| slot_pos(&store, &db, s) == Some(8))
            .unwrap();
        let mut bytes = std::fs::read(slot_path(&db, newest)).unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 0xff; // a flipped bit in the body: the sum no longer matches
        std::fs::write(slot_path(&db, newest), &bytes).unwrap();
        assert_eq!(read(&store, &db).unwrap().unwrap().pos, 4);
        let other = SLOTS.iter().find(|s| *s != newest).unwrap();
        std::fs::write(slot_path(&db, other), b"not a checkpoint").unwrap();
        assert!(read(&store, &db).unwrap().is_none());
        // A damaged slot is the one that is written next, so the good state heals.
        assert!(write(&store, &db, &view, &History::default(), 9, &plain).unwrap());
        assert_eq!(read(&store, &db).unwrap().unwrap().pos, 9);
    }

    #[test]
    fn a_checkpoint_of_another_build_or_format_or_cut_is_not_read() {
        let dir = Dir::new("other");
        let (store, view) = log(6);
        write(&store, &dir.db(), &view, &History::default(), 6, &plain).unwrap();
        let good = std::fs::read(slot_path(&dir.db(), SLOTS[0])).unwrap();
        assert!(decode(&good).is_some());
        // Another build: a byte of the version string differs.
        let mut other_build = good.clone();
        other_build[MAGIC.len() + 8] ^= 1;
        assert!(decode(&other_build).is_none());
        // Another format.
        let mut other_format = good.clone();
        other_format[MAGIC.len()] ^= 1;
        assert!(decode(&other_format).is_none());
        // Every cut of it, and bytes added.
        for cut in 0..good.len() {
            assert!(decode(&good[..cut]).is_none(), "{cut}");
        }
        let mut more = good.clone();
        more.push(0);
        assert!(decode(&more).is_none());
    }

    #[test]
    fn a_checkpoint_of_another_log_is_refused() {
        let dir = Dir::new("swapped");
        let (store, view) = log(6);
        write(&store, &dir.db(), &view, &History::default(), 6, &plain).unwrap();
        // The same position in a log with another event there (a swapped file) and a log cut shorter than the position.
        let swapped = SqliteStore::open_in_memory().unwrap();
        for seq in 1..=6 {
            let e = ev("n1", seq, state("b", AgentState::Idle, true));
            swapped.append("n1", seq, 0, &e.encode_to_vec()).unwrap();
        }
        let (short, _) = log(4);
        for other in [&swapped, &short] {
            assert!(read(other, &dir.db()).unwrap().is_none());
        }
        assert!(
            !write(&short, &dir.db(), &view, &History::default(), 6, &plain).unwrap(),
            "no event there, nothing kept"
        );
    }

    #[test]
    fn a_failed_write_keeps_what_was_there() {
        let dir = Dir::new("failed");
        let (store, view) = log(6);
        write(&store, &dir.db(), &view, &History::default(), 3, &plain).unwrap();
        // The folder is gone: the write fails, says so, and leaves nothing behind.
        let gone = dir.0.join("missing").join("hub.db");
        assert!(write(&store, &gone, &view, &History::default(), 6, &plain).is_err());
        // A writer that fails (a rename that cannot replace a slot another handle holds): the error is returned, the slot is as it was.
        let refuses = |_: &Path, _: &[u8]| Err(std::io::Error::other("held open"));
        assert!(write(&store, &dir.db(), &view, &History::default(), 6, &refuses).is_err());
        assert_eq!(read(&store, &dir.db()).unwrap().unwrap().pos, 3);
    }

    #[test]
    fn a_task_history_survives_the_checkpoint() {
        use agora_protocol::v1::event::Body;
        use agora_protocol::v1::{TaskHistoryEntry, TaskHistoryRecorded};
        let dir = Dir::new("history");
        let (store, view) = log(3);
        let mut history = History::default();
        let record = Event {
            producer_id: crate::ca::RESERVED_HUB_ID.into(),
            body: Some(Body::TaskHistoryRecorded(TaskHistoryRecorded {
                project_id: "p".into(),
                task_id: "t-1".into(),
                entry: Some(TaskHistoryEntry::default()),
            })),
            ..Default::default()
        };
        history.apply(&record);
        assert!(history != History::default());
        write(&store, &dir.db(), &view, &history, 3, &plain).unwrap();
        assert!(read(&store, &dir.db()).unwrap().unwrap().history == history);
    }

    /// The layout guard: a checkpoint is read only by the build that wrote it (the build string), but main builds between two releases
    /// share one. This fails when a view struct gains, loses or reorders a field: bump [`FORMAT`] with the new golden value, so an
    /// old checkpoint of the same version string is never read as the new layout.
    #[test]
    fn the_layout_of_a_filled_view_is_the_one_format_names() {
        let (_, view) = log(3);
        assert!(!view.agents.is_empty(), "the view holds an agent");
        let mut body = Vec::new();
        view.put(&mut body);
        History::default().put(&mut body);
        let sum: String = digest(&body).iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(
            (FORMAT, sum.as_str()),
            (
                1,
                "1ee05776d66ea57c4075a3cff04973b46d3c8246209f19cf28614821eddd468b"
            ),
            "the view's layout changed: bump FORMAT and set the new sum"
        );
    }
}
