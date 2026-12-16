//! Fork (t-1797420158970111): the owner's intervals of the two notices Agora types into agents' terminals, set from the window on the
//! machine's page: the reminder to an agent that holds a claimed task and sits idle, and the leader's check-in. Kept in
//! `<data>/mesh-reminders.json` and taken over the node policy's `mesh.idle_reminder` and `mesh.leader_nudge`. Minutes, 0 for off.

use std::path::{Path, PathBuf};
use std::time::Duration;

use agora_protocol::v1;
use agora_protocol::{Error, ErrorCode};
use serde::{Deserialize, Serialize};

use crate::mesh_notice::Notices;

const FILE: &str = "mesh-reminders.json";
/// The longest interval, as the policy file allows it.
pub const MAX_MINUTES: u32 = 240;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Saved {
    idle_minutes: u32,
    leader_minutes: u32,
}

fn path(data: &Path) -> PathBuf {
    data.join(FILE)
}

fn minutes(d: Option<Duration>) -> u32 {
    d.map_or(0, |d| {
        u32::try_from(d.as_secs() / 60).unwrap_or(MAX_MINUTES)
    })
}

fn interval(m: u32) -> Option<Duration> {
    (m > 0).then(|| Duration::from_secs(u64::from(m) * 60))
}

/// The intervals in force now.
pub fn current(notices: &Notices, desk: Option<&crate::task_desk::Desk>) -> v1::MeshReminders {
    let n = notices.leader_nudge();
    v1::MeshReminders {
        idle_minutes: minutes(n.held_after),
        leader_minutes: minutes(n.every),
        claim_limit: desk.map_or(0, crate::task_desk::Desk::claim_limit),
        approval: desk.is_some_and(crate::task_desk::Desk::approval),
    }
}

/// At the node's start, after the policy: the window's saved intervals, when there are any.
pub fn apply_saved(data: &Path, notices: &Notices) {
    let Ok(bytes) = std::fs::read(path(data)) else {
        return;
    };
    match serde_json::from_slice::<Saved>(&bytes) {
        Ok(s) if s.idle_minutes <= MAX_MINUTES && s.leader_minutes <= MAX_MINUTES => {
            notices.set_held_reminder(interval(s.idle_minutes));
            notices.set_leader_nudge(interval(s.leader_minutes));
        }
        _ => crate::log_line!(
            "{}: not read; the policy's reminders stay",
            path(data).display()
        ),
    }
}

/// The owner's new intervals: kept, and in force at once.
pub fn set(
    data: Option<&Path>,
    notices: &Notices,
    desk: Option<&crate::task_desk::Desk>,
    r: &v1::MeshRemindersSet,
) -> Result<v1::MeshReminders, Error> {
    let invalid = |field: &str| Error::new(ErrorCode::ProtocolInvalidMessage).with("field", field);
    if r.idle_minutes > MAX_MINUTES {
        return Err(invalid("idle_minutes"));
    }
    if r.leader_minutes > MAX_MINUTES {
        return Err(invalid("leader_minutes"));
    }
    if r.claim_limit > crate::task_desk::MAX_CLAIM_LIMIT {
        return Err(invalid("claim_limit"));
    }
    if let Some(desk) = desk {
        desk.set_settings(r.claim_limit, r.approval)
            .map_err(|_| invalid("claim_limit"))?;
    }
    if let Some(data) = data {
        let saved = Saved {
            idle_minutes: r.idle_minutes,
            leader_minutes: r.leader_minutes,
        };
        let bytes = serde_json::to_vec(&saved).map_err(|_| invalid("reminders"))?;
        agora_platform::write_private_durable(&path(data), &bytes)
            .map_err(|_| Error::new(ErrorCode::Internal).with("field", "reminders"))?;
    }
    notices.set_held_reminder(interval(r.idle_minutes));
    notices.set_leader_nudge(interval(r.leader_minutes));
    crate::log_line!(
        "reminders: idle {} min, leader check-in {} min (0: off)",
        r.idle_minutes,
        r.leader_minutes
    );
    Ok(current(notices, desk))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)] // tests

    use super::*;

    #[test]
    fn the_owners_intervals_are_kept_and_in_force() {
        let dir = std::env::temp_dir().join(format!("agora-reminders-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let n = Notices::default();
        n.set_held_reminder(Some(crate::mesh_notice::HELD_IDLE));
        n.set_leader_nudge(Some(Duration::from_secs(600)));
        assert_eq!(
            current(&n, None),
            v1::MeshReminders {
                idle_minutes: 5,
                leader_minutes: 10,
                ..Default::default()
            }
        );
        let got = set(
            Some(&dir),
            &n,
            None,
            &v1::MeshRemindersSet {
                idle_minutes: 30,
                leader_minutes: 0,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            got,
            v1::MeshReminders {
                idle_minutes: 30,
                leader_minutes: 0,
                ..Default::default()
            }
        );
        assert!(n.leader_nudge().every.is_none());
        assert!(set(
            Some(&dir),
            &n,
            None,
            &v1::MeshRemindersSet {
                idle_minutes: 241,
                leader_minutes: 0,
                ..Default::default()
            }
        )
        .is_err());
        // A restarted node takes them over its policy.
        let again = Notices::default();
        again.set_leader_nudge(Some(Duration::from_secs(600)));
        apply_saved(&dir, &again);
        assert_eq!(
            current(&again, None),
            v1::MeshReminders {
                idle_minutes: 30,
                leader_minutes: 0,
                ..Default::default()
            }
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
