//! ADR-0135 (t-6820, step 4): the replay checkpoint's files are made through the program's private write: owner-only on Unix.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;
use std::time::Instant;

use agora_hub::hub::Hub;
use agora_hub::store::{EventStore as _, SqliteStore};
use agora_protocol::v1::Event;
use prost::Message as _;

fn private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    agora_platform::write_private(path, bytes)
}

#[test]
fn a_replay_checkpoint_is_made_in_files_only_the_owner_reads() {
    let dir = std::env::temp_dir().join(format!("agora-replay-files-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let db = dir.join("hub.db");
    let store = SqliteStore::open(&db).unwrap();
    for seq in 1..=3 {
        let e = Event {
            producer_id: "n1".into(),
            seq,
            ..Default::default()
        };
        store.append("n1", seq, 0, &e.encode_to_vec()).unwrap();
    }
    let hub = Hub::open(store).unwrap();
    let mut since = None;
    let made = agora_hub::replay_watch::look(&hub, &db, private, &mut since, Instant::now());
    assert_eq!(made, Some(3));
    let mut name = db.file_name().unwrap().to_os_string();
    name.push(".replay.0");
    let slot = db.with_file_name(name);
    assert!(slot.is_file(), "the checkpoint is beside the database");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = std::fs::metadata(&slot).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "owner only");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
