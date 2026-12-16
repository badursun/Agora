//! ADR-0194 (fork): the desk tools (`task_wait_person`, `task_note`, `task_checklist`) and the desk's gate in front of the holder's
//! `task_complete` and `task_claim`, for a project whose cards this node's own board writes. The node answers them itself.

use std::sync::Mutex;

use agora_core::team::Role;
use agora_mesh::broker::Mesh;
use agora_protocol::jsonrpc::Message;
use serde_json::{json, Value};

use crate::task_desk::{Card, Desk, Gate, MarkAs};

use super::local_board::LocalBoards;
use agora_mesh::mcp::McpConnection;

/// Who in the project's team may set what.
struct Team {
    leader: Option<String>,
    reviewers: Vec<String>,
}

fn team_of(boards: &Mutex<Option<LocalBoards>>, project: &str) -> Team {
    let boards = boards.lock().unwrap_or_else(|e| e.into_inner());
    let mut out = Team {
        leader: None,
        reviewers: Vec::new(),
    };
    if let Some(team) = boards.as_ref().map(|b| b.team(project)) {
        for (id, m) in team.members() {
            match m.role {
                Role::Leader => out.leader = Some(id.agent.as_str().to_string()),
                Role::Reviewer => out.reviewers.push(id.agent.as_str().to_string()),
                _ => {}
            }
        }
    }
    out
}

/// The card's desk as the tools show it.
pub(super) fn shown(task: &str, card: &Card, now: u64) -> Value {
    let mark = |m: &Option<crate::task_desk::Mark>| {
        m.as_ref()
            .map(|m| json!({"by": m.by, "at_ms": m.at_ms, "proof": m.proof}))
    };
    let c = &card.clock;
    json!({
        "task_id": task,
        "waiting": card.wait.as_ref().map(|w| json!({
            "kind": match w.kind { crate::task_desk::WaitKind::Person => "person", crate::task_desk::WaitKind::Approval => "approval" },
            "reason": w.reason, "since_ms": w.since_ms, "agent": w.agent,
        })),
        "approved": card.approved,
        "checklist": card.checklist.iter().enumerate().map(|(n, i)| json!({
            "item": n + 1, "text": i.text, "done": mark(&i.done), "reviewer": mark(&i.reviewer), "leader": mark(&i.leader),
        })).collect::<Vec<_>>(),
        "notes": card.notes.iter().rev().take(30).rev().map(|n| json!({"at_ms": n.at_ms, "by": n.by, "text": n.text})).collect::<Vec<_>>(),
        "clock": {
            "phase": format!("{:?}", c.phase).to_lowercase(),
            "held_for_ms": if c.claimed_since_ms > 0 { now.saturating_sub(c.claimed_since_ms) } else { 0 },
            "open_ms": c.open_ms, "claimed_ms": c.claimed_ms, "waiting_ms": c.waiting_ms, "review_ms": c.review_ms,
            "returns": c.returns,
        },
    })
}

/// The answer to a desk tool, or the gate's answer to `task_complete` or `task_claim`; `None` when the line is none of them, or the
/// gate lets it go on to the board. `project` is the caller's project when this node's own board writes it.
pub(super) fn desk_reply(
    conn: &McpConnection,
    line: &str,
    mesh: &Mutex<Mesh>,
    boards: &Mutex<Option<LocalBoards>>,
    desk: &Desk,
    project: &str,
    now: u64,
) -> Option<Message> {
    use agora_mesh::mcp::{TASK_CHECKLIST_TOOL, TASK_NOTE_TOOL, TASK_WAIT_PERSON_TOOL};
    if !conn.initialized() {
        return None;
    }
    let Ok(Message::Request { id, method, params }) = agora_protocol::jsonrpc::parse_line(line)
    else {
        return None;
    };
    if method != "tools/call" {
        return None;
    }
    let name = params.get("name").and_then(Value::as_str)?;
    if !matches!(
        name,
        TASK_WAIT_PERSON_TOOL
            | TASK_NOTE_TOOL
            | TASK_CHECKLIST_TOOL
            | "task_complete"
            | "task_claim"
    ) {
        return None;
    }
    let args = params.get("arguments").cloned().unwrap_or(json!({}));
    let text = |k: &str| args.get(k).and_then(Value::as_str);
    let agent = conn.agent().clone();
    let ok = |v: Value| {
        Some(Message::Response {
            id: id.clone(),
            result: agora_mesh::mcp::ok_tool_result(&v),
        })
    };
    let refused =
        |code: &str, params: Value| ok(json!({"error": {"code": code, "params": params}}));
    let invalid = || {
        Some(Message::ErrorResponse {
            id: id.clone(),
            code: agora_mesh::mcp::invalid_params_error(),
            data: None,
        })
    };

    let (task, holder, creator, held) = {
        let m = mesh.lock().unwrap_or_else(|e| e.into_inner());
        let task = text("task_id")
            .map(str::to_string)
            .or_else(|| m.claimed_task_id(&agent))
            .unwrap_or_default();
        let holder = m
            .task_holder(project, &task)
            .map(|a| a.as_str().to_string());
        let creator = m
            .task_creator(project, &task)
            .map(|a| a.as_str().to_string());
        (task, holder, creator, m.claimed_task_ids(&agent))
    };
    let me = agent.as_str();
    match name {
        "task_claim" => {
            if desk.may_claim(&held) {
                return None;
            }
            refused(
                "task.claim_limit",
                json!({"limit": desk.claim_limit(), "held": held}),
            )
        }
        "task_complete" => {
            if holder.as_deref() != Some(me) {
                return None; // the board answers it as it always did
            }
            let summary = text("summary").unwrap_or_default();
            let refs: Vec<String> = args
                .get("refs")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            let team = team_of(boards, project);
            match desk.gate_complete(
                me,
                &task,
                project,
                summary,
                &refs,
                !team.reviewers.is_empty(),
                now,
            ) {
                Gate::Pass => None,
                Gate::ChecklistOpen(items) => {
                    refused("task.checklist_open", json!({"items": items}))
                }
                Gate::Waits | Gate::AlreadyWaiting => {
                    crate::log_line!("desk: {} waits for the owner's approval of {task}", me);
                    ok(json!({
                        "task_id": task, "waiting_for_approval": true,
                        "note": "Kept as your report; the card now waits for the person's approval (window or Telegram). You keep it. When they approve, a message tells you: call task_complete again and it is done. If they reject it, the message says why: go on with it.",
                    }))
                }
            }
        }
        TASK_WAIT_PERSON_TOOL => {
            if task.is_empty() {
                return invalid();
            }
            let resume = args.get("resume").and_then(Value::as_bool).unwrap_or(false);
            let reason = if resume {
                None
            } else {
                Some(text("reason").unwrap_or_default())
            };
            match desk.wait_person(me, &task, project, holder.as_deref(), reason, now) {
                Ok(()) => ok(json!({"task_id": task, "waiting": !resume})),
                Err(r) => refused(r.code(), json!({})),
            }
        }
        TASK_NOTE_TOOL => {
            if task.is_empty() {
                return invalid();
            }
            if let Some(note) = text("text") {
                return match desk.note(&task, project, me, note, now) {
                    Ok(n) => ok(json!({"task_id": task, "at_ms": n.at_ms})),
                    Err(r) => refused(r.code(), json!({})),
                };
            }
            ok(shown(&task, &desk.card(&task).unwrap_or_default(), now))
        }
        _ => {
            // task_checklist
            if task.is_empty() {
                return invalid();
            }
            let team = team_of(boards, project);
            let is_leader = team.leader.as_deref() == Some(me);
            if let Some(add) = args.get("add").and_then(Value::as_array) {
                if !is_leader && creator.as_deref() != Some(me) {
                    return refused(
                        "task.not_allowed",
                        json!({"who": "the leader or the card's creator"}),
                    );
                }
                let items: Vec<String> = add
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect();
                if let Err(r) = desk.add_items(&task, project, &items) {
                    return refused(r.code(), json!({}));
                }
            } else if let Some(n) = args.get("remove").and_then(Value::as_u64) {
                if !is_leader {
                    return refused("task.not_allowed", json!({"who": "the leader"}));
                }
                if let Err(r) = desk.remove_item(&task, usize::try_from(n).unwrap_or(0)) {
                    return refused(r.code(), json!({}));
                }
            } else if let Some(n) = args.get("mark").and_then(Value::as_u64) {
                let as_ = match text("as") {
                    Some("done") => MarkAs::Done,
                    Some("reviewer") => MarkAs::Reviewer,
                    Some("leader") => MarkAs::Leader,
                    _ => return invalid(),
                };
                let allowed = match as_ {
                    MarkAs::Done => holder.as_deref() == Some(me),
                    MarkAs::Reviewer => {
                        team.reviewers.iter().any(|r| r == me) && holder.as_deref() != Some(me)
                    }
                    MarkAs::Leader => is_leader,
                };
                if !allowed {
                    let who = match as_ {
                        MarkAs::Done => "the card's holder",
                        MarkAs::Reviewer => "a reviewer that does not hold the card",
                        MarkAs::Leader => "the leader",
                    };
                    return refused("task.not_allowed", json!({"who": who}));
                }
                let undo = args.get("undo").and_then(Value::as_bool).unwrap_or(false);
                if let Err(r) = desk.mark(
                    &task,
                    usize::try_from(n).unwrap_or(0),
                    as_,
                    me,
                    text("proof").unwrap_or_default(),
                    undo,
                    now,
                ) {
                    return refused(r.code(), json!({}));
                }
            }
            ok(shown(&task, &desk.card(&task).unwrap_or_default(), now))
        }
    }
}

/// Whether `agent` is told the owner's decision on its waiting card: the message the holder gets.
pub(crate) fn decision_text(task: &str, approved: bool, approval: bool, reason: &str) -> String {
    match (approved, approval) {
        (true, true) => format!("[Agora] The person approved your report on {task}. Call task_complete on it again now: it is done then."),
        (true, false) => format!("[Agora] The person looked at {task} and says go on.{}", if reason.is_empty() { String::new() } else { format!(" They wrote: {reason}") }),
        (false, _) => format!("[Agora] The person rejected {task}: {}. Go on with it; call task_complete again when it is ready.", if reason.is_empty() { "no reason given" } else { reason }),
    }
}
