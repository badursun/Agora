//! ADR-0189 decision 2 (fork): the board calls an agent makes on a shared project while the hub cannot be reached, kept in order and
//! sent to the hub's board when it can be reached again.
//!
//! Only calls that note or report work are kept ([`QUEUED_TOOLS`]); a claim or a lease decides between machines and still fails closed.
//! A call is kept only when it surely never reached the hub (no link, or the link said `node.offline`: nothing was sent), so a replay
//! never makes a task twice. Each kept call gets a node-local id (`q-<n>`) the agent may name in a later kept call (an update or a
//! subtask of a task it created while away); the replay puts the hub's id in its place. Kept in `<data_dir>/sessions/board-outbox.json`
//! (owner-only, replaced whole by a rename) so a node restart keeps them.

use std::collections::{BTreeMap, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The board tools a node keeps while the hub is away.
pub(crate) const QUEUED_TOOLS: [&str; 4] = [
    "task_create",
    agora_mesh::mcp::SUBTASK_TOOL,
    agora_mesh::mcp::TASK_UPDATE_TOOL,
    "task_complete",
];

/// The most calls kept for one project.
pub(crate) const MAX_PER_PROJECT: usize = 64;

/// The outbox file's name, in the node's sessions folder.
pub(crate) const OUTBOX_FILE: &str = "board-outbox.json";

/// Its largest size read back.
const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;

/// One kept call.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Queued {
    pub local_id: String,
    pub agent: String,
    pub project: String,
    pub tool: String,
    /// The call's arguments, as the agent sent them (JSON).
    pub args: String,
}

#[derive(Default, Serialize, Deserialize)]
struct Kept {
    next: u64,
    rows: VecDeque<Queued>,
}

/// Why a call was not kept.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    /// [`MAX_PER_PROJECT`] calls of this project wait already.
    Full,
}

/// What a replayed call came to.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Replayed {
    /// The board took it; for a new task, the hub's id.
    Done(Option<String>),
    /// The board refused it (the task changed meanwhile); it is dropped.
    Refused(String),
    /// The hub could not be reached: it stays, with the ones after it.
    NotSent,
}

#[derive(Default)]
pub(crate) struct BoardOutbox {
    kept: Mutex<Kept>,
    file: Mutex<Option<PathBuf>>,
    replaying: AtomicBool,
}

impl BoardOutbox {
    /// Whether `tool` is one a node keeps while the hub is away.
    pub(crate) fn queues(tool: &str) -> bool {
        QUEUED_TOOLS.contains(&tool)
    }

    /// Reads what the last run kept from `file` and writes there from now on. A file that cannot be read is set aside (renamed).
    pub(crate) fn open(&self, file: PathBuf) -> std::io::Result<()> {
        use std::io::Read as _;
        match std::fs::File::open(&file) {
            Ok(f) => {
                let mut bytes = Vec::new();
                f.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes)?;
                match serde_json::from_slice::<Kept>(&bytes) {
                    Ok(kept) if (bytes.len() as u64) <= MAX_FILE_BYTES => {
                        *self.kept.lock().unwrap_or_else(|e| e.into_inner()) = kept;
                    }
                    _ => {
                        let mut aside = file.as_os_str().to_owned();
                        aside.push(".unreadable");
                        std::fs::rename(&file, PathBuf::from(aside))?;
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        *self.file.lock().unwrap_or_else(|e| e.into_inner()) = Some(file);
        Ok(())
    }

    fn persist(&self, kept: &Kept) {
        let Some(file) = self.file.lock().unwrap_or_else(|e| e.into_inner()).clone() else {
            return;
        };
        let Ok(bytes) = serde_json::to_vec(kept) else {
            return;
        };
        let mut tmp = file.as_os_str().to_owned();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        if std::fs::write(&tmp, bytes).is_ok() {
            let _ = agora_platform::restrict_to_owner(&tmp);
            if std::fs::rename(&tmp, &file).is_err() {
                crate::log_line!("board outbox: not written");
            }
        }
    }

    /// Keeps one call of `agent` on `project`; its node-local id.
    pub(crate) fn push(
        &self,
        agent: &str,
        project: &str,
        tool: &str,
        args: &Value,
    ) -> Result<String, Refused> {
        let mut kept = self.kept.lock().unwrap_or_else(|e| e.into_inner());
        if kept.rows.iter().filter(|q| q.project == project).count() >= MAX_PER_PROJECT {
            return Err(Refused::Full);
        }
        kept.next += 1;
        let local_id = format!("q-{}", kept.next);
        kept.rows.push_back(Queued {
            local_id: local_id.clone(),
            agent: agent.to_owned(),
            project: project.to_owned(),
            tool: tool.to_owned(),
            args: args.to_string(),
        });
        self.persist(&kept);
        Ok(local_id)
    }

    /// Whether no call waits.
    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// How many calls wait.
    pub(crate) fn len(&self) -> usize {
        self.kept
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .rows
            .len()
    }

    /// Sends the kept calls in order through `send` (one call, its answer), on the calling thread; one replay at a time (a second
    /// call returns at once with nothing done). Stops at the first call the hub could not be reached for, which stays with the ones
    /// after it. Each call that came to something is given to `told` (the call, what came of it). The local ids a kept call names
    /// (`task_id`, `parent_task_id`, `depends_on`) are swapped for the hub's ids the replay learned.
    pub(crate) fn replay(
        &self,
        mut send: impl FnMut(&Queued, &Value) -> Replayed,
        mut told: impl FnMut(&Queued, &Replayed),
    ) {
        if self.replaying.swap(true, Ordering::AcqRel) {
            return;
        }
        let mut ids: BTreeMap<String, String> = BTreeMap::new();
        loop {
            let Some(next) = self
                .kept
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .rows
                .front()
                .cloned()
            else {
                break;
            };
            let mut args: Value = serde_json::from_str(&next.args).unwrap_or(Value::Null);
            swap_ids(&mut args, &ids);
            let came = send(&next, &args);
            if came == Replayed::NotSent {
                break;
            }
            if let Replayed::Done(Some(real)) = &came {
                ids.insert(next.local_id.clone(), real.clone());
            }
            {
                let mut kept = self.kept.lock().unwrap_or_else(|e| e.into_inner());
                if kept.rows.front() == Some(&next) {
                    kept.rows.pop_front();
                }
                // Later kept calls name the hub's id from now on, also if this replay stops before them.
                for row in kept.rows.iter_mut() {
                    if let Ok(mut a) = serde_json::from_str::<Value>(&row.args) {
                        if swap_ids(&mut a, &ids) {
                            row.args = a.to_string();
                        }
                    }
                }
                self.persist(&kept);
            }
            told(&next, &came);
        }
        self.replaying.store(false, Ordering::Release);
    }
}

/// Puts the hub's id in place of each local one `args` names; whether any changed.
fn swap_ids(args: &mut Value, ids: &BTreeMap<String, String>) -> bool {
    let mut changed = false;
    for key in ["task_id", "parent_task_id"] {
        if let Some(real) = args
            .get(key)
            .and_then(Value::as_str)
            .and_then(|v| ids.get(v))
        {
            args[key] = Value::from(real.as_str());
            changed = true;
        }
    }
    if let Some(list) = args.get_mut("depends_on").and_then(Value::as_array_mut) {
        for v in list {
            if let Some(real) = v.as_str().and_then(|s| ids.get(s)) {
                *v = Value::from(real.as_str());
                changed = true;
            }
        }
    }
    changed
}

/// The hub's id of a task a `task_create` or `task_create_subtask` answer names.
pub(crate) fn created_id(result: &Value) -> Option<String> {
    agora_mesh::mcp::tool_result_value(result)?
        .get("task_id")?
        .as_str()
        .map(str::to_owned)
}

/// The words Agora tells an agent about its kept call: what came of it, by its local id.
pub(crate) fn notice_text(q: &Queued, came: &Replayed) -> String {
    match came {
        Replayed::Done(Some(id)) => format!(
            "The board is reachable again. Your {} ({}) was sent; its task id is {id}.",
            q.tool, q.local_id
        ),
        Replayed::Done(None) => format!(
            "The board is reachable again. Your {} ({}) was sent.",
            q.tool, q.local_id
        ),
        Replayed::Refused(code) => format!(
            "The board is reachable again, but it refused your {} ({}): {code}. Nothing was changed; look at task_list and try again.",
            q.tool, q.local_id
        ),
        Replayed::NotSent => String::new(),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn calls_kept_while_away_are_sent_in_order_with_the_hubs_ids() {
        let o = BoardOutbox::default();
        let a = o
            .push("n/a", "p", "task_create", &json!({"title": "one"}))
            .unwrap();
        o.push(
            "n/a",
            "p",
            agora_mesh::mcp::SUBTASK_TOOL,
            &json!({"parent_task_id": a, "title": "two"}),
        )
        .unwrap();
        o.push(
            "n/a",
            "p",
            "task_complete",
            &json!({"task_id": a, "summary": "x"}),
        )
        .unwrap();
        let mut sent = Vec::new();
        let mut told = Vec::new();
        let mut n = 0;
        o.replay(
            |q, args| {
                sent.push((q.tool.clone(), args.clone()));
                n += 1;
                match q.tool.as_str() {
                    "task_create" => Replayed::Done(Some(format!("t-{n}"))),
                    "task_complete" => Replayed::Refused("task.not_claimed".into()),
                    _ => Replayed::Done(Some(format!("t-{n}"))),
                }
            },
            |q, came| told.push(notice_text(q, came)),
        );
        assert_eq!(sent[0].1["title"], "one");
        assert_eq!(
            sent[1].1["parent_task_id"], "t-1",
            "the local id became the hub's"
        );
        assert_eq!(sent[2].1["task_id"], "t-1");
        assert_eq!(o.len(), 0, "a refused call is dropped");
        assert!(
            told[0].contains("t-1") && told[2].contains("refused"),
            "{told:?}"
        );
    }

    #[test]
    fn a_hub_still_away_keeps_the_call_and_the_ones_after_it() {
        let o = BoardOutbox::default();
        let a = o
            .push("n/a", "p", "task_create", &json!({"title": "one"}))
            .unwrap();
        o.push("n/a", "p", "task_update", &json!({"task_id": a}))
            .unwrap();
        let mut first = true;
        o.replay(
            |_, _| {
                if std::mem::take(&mut first) {
                    Replayed::Done(Some("t-9".into()))
                } else {
                    Replayed::NotSent
                }
            },
            |_, _| {},
        );
        assert_eq!(o.len(), 1);
        let left = o.kept.lock().unwrap().rows[0].clone();
        assert_eq!(
            serde_json::from_str::<Value>(&left.args).unwrap()["task_id"],
            "t-9"
        );
    }

    #[test]
    fn a_full_outbox_refuses_and_survives_a_restart() {
        let dir = std::env::temp_dir().join(format!("agora-outbox-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join(OUTBOX_FILE);
        let o = BoardOutbox::default();
        o.open(file.clone()).unwrap();
        for i in 0..MAX_PER_PROJECT {
            o.push("n/a", "p", "task_create", &json!({"title": i}))
                .unwrap();
        }
        assert_eq!(
            o.push("n/a", "p", "task_create", &json!({})),
            Err(Refused::Full)
        );
        assert!(
            o.push("n/a", "other", "task_create", &json!({})).is_ok(),
            "per project"
        );
        let again = BoardOutbox::default();
        again.open(file.clone()).unwrap();
        assert_eq!(again.len(), MAX_PER_PROJECT + 1);
        std::fs::write(&file, "nonsense").unwrap();
        let bad = BoardOutbox::default();
        bad.open(file.clone()).unwrap();
        assert_eq!(bad.len(), 0);
        assert!(dir.join(format!("{OUTBOX_FILE}.unreadable")).exists());
        assert!(BoardOutbox::queues("task_create") && !BoardOutbox::queues("task_claim"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
