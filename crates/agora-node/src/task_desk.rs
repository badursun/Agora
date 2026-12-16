//! ADR-0194 (fork, 2026-12-16): what this node keeps beside the cards of its own board so the owner can follow them: a card that
//! waits on the owner and why, its closing checklist with the holder's, the reviewer's and the leader's marks, its conversation, and
//! its clock (how long it was open, held, waiting and in Review, and how often it came back). Kept in `<data>/task-desk.json`, never in
//! the board's store, so a node before this release reads its board as it always did.
//!
//! Everything here is advisory to the board: the board's own rules (claims, dependencies, Review) stay the broker's. What this adds
//! is a gate in front of two calls of the holder: `task_complete` waits for the checklist and the owner's approval, and `task_claim`
//! keeps to the owner's limit of cards an agent holds.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::person_questions::clean;

const FILE: &str = "task-desk.json";
/// A checklist's items, and an item's text in bytes.
pub const MAX_ITEMS: usize = 30;
pub const MAX_ITEM: usize = 200;
/// A card's conversation keeps its newest entries; each is cut at this many bytes.
pub const MAX_NOTES: usize = 200;
pub const MAX_NOTE: usize = 4096;
/// A wait's reason, and a proof of an item, in bytes.
pub const MAX_REASON: usize = 500;
pub const MAX_PROOF: usize = 300;
/// The report a holder gave with `task_complete`, kept while it waits for the owner.
pub const MAX_SUMMARY: usize = 4096;
pub const MAX_REFS: usize = 20;
/// Cards kept in all; past it the ones whose task left the board go first.
const MAX_CARDS: usize = 4096;
/// The largest claim limit the owner may set.
pub const MAX_CLAIM_LIMIT: u32 = 10;

/// What a card waits for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WaitKind {
    /// The holder waits on the owner's look or word (`task_wait_person`).
    Person,
    /// The holder called `task_complete`; the report waits for the owner's approval.
    Approval,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wait {
    pub kind: WaitKind,
    pub reason: String,
    pub since_ms: u64,
    /// The holder that waits.
    pub agent: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub summary: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mark {
    pub by: String,
    pub at_ms: u64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub proof: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done: Option<Mark>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reviewer: Option<Mark>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leader: Option<Mark>,
}

impl Item {
    /// Every mark the card needs: done, the leader's, and the reviewer's when the team has a reviewer.
    pub fn complete(&self, reviewer_needed: bool) -> bool {
        self.done.is_some()
            && self.leader.is_some()
            && (!reviewer_needed || self.reviewer.is_some())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub at_ms: u64,
    /// `person`, `telegram`, or the agent's id.
    pub by: String,
    pub text: String,
}

/// A card's state as the clock counts it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    #[default]
    Open,
    Claimed,
    Waiting,
    Review,
    Done,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clock {
    pub phase: Phase,
    pub since_ms: u64,
    /// When the current claim started; 0 while nobody holds it.
    pub claimed_since_ms: u64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub owner: String,
    pub open_ms: u64,
    pub claimed_ms: u64,
    pub waiting_ms: u64,
    pub review_ms: u64,
    /// How often the card came back: rejected by the owner, returned from Review, or reopened.
    pub returns: u32,
}

impl Clock {
    fn add(&mut self, phase: Phase, ms: u64) {
        let slot = match phase {
            Phase::Open => &mut self.open_ms,
            Phase::Claimed => &mut self.claimed_ms,
            Phase::Waiting => &mut self.waiting_ms,
            Phase::Review => &mut self.review_ms,
            Phase::Done => return,
        };
        *slot = slot.saturating_add(ms);
    }

    /// Moves the clock to `phase` (held by `owner`) at `now`; whether anything changed.
    fn step(&mut self, phase: Phase, owner: &str, now: u64) -> bool {
        if self.since_ms == 0 {
            *self = Clock {
                phase,
                since_ms: now,
                owner: owner.to_string(),
                ..Clock::default()
            };
            if matches!(phase, Phase::Claimed | Phase::Waiting) {
                self.claimed_since_ms = now;
            }
            return true;
        }
        let held = |p: Phase| matches!(p, Phase::Claimed | Phase::Waiting);
        if self.phase == phase && self.owner == owner {
            return false;
        }
        self.add(self.phase, now.saturating_sub(self.since_ms));
        let came_back = matches!(self.phase, Phase::Review | Phase::Done | Phase::Waiting)
            && matches!(phase, Phase::Open)
            || matches!(self.phase, Phase::Review | Phase::Done) && held(phase);
        if came_back {
            self.returns = self.returns.saturating_add(1);
        }
        if held(phase) && (!held(self.phase) || self.owner != owner) {
            self.claimed_since_ms = now;
        } else if !held(phase) {
            self.claimed_since_ms = 0;
        }
        self.phase = phase;
        self.owner = owner.to_string();
        self.since_ms = now;
        true
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Card {
    pub project: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait: Option<Wait>,
    /// The owner approved the waiting report: the holder's next `task_complete` passes.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub approved: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checklist: Vec<Item>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<Note>,
    #[serde(default)]
    pub clock: Clock,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Saved {
    #[serde(default)]
    cards: BTreeMap<String, Card>,
    /// The most cards an agent holds at once (a waiting card does not count); 0 for no limit.
    #[serde(default)]
    claim_limit: u32,
    /// Every `task_complete` waits for the owner's approval, not only a card with a checklist.
    #[serde(default)]
    approval: bool,
}

/// A card's status on the board, as [`Desk::observe`] reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Open,
    Claimed,
    Review,
    Done,
}

/// One card of the board, as [`Desk::observe`] reads it.
#[derive(Debug, Clone)]
pub struct Seen<'a> {
    pub task: &'a str,
    pub project: &'a str,
    pub status: Status,
    pub owner: &'a str,
}

/// Why a call is refused, as a stable code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    NotHolder,
    NotFound,
    Invalid,
    ChecklistFull,
    NotAllowed,
    NotWaiting,
}

impl Refusal {
    pub fn code(self) -> &'static str {
        match self {
            Refusal::NotHolder => "task.not_holder",
            Refusal::NotFound => "task.not_found",
            Refusal::Invalid => "protocol.invalid_message",
            Refusal::ChecklistFull => "task.checklist_full",
            Refusal::NotAllowed => "task.not_allowed",
            Refusal::NotWaiting => "task.not_waiting",
        }
    }
}

/// What the holder's `task_complete` does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gate {
    /// It goes to the board as before.
    Pass,
    /// Refused: these items (1-based) are not complete yet.
    ChecklistOpen(Vec<usize>),
    /// Kept as a report that waits for the owner's approval.
    Waits,
    /// It already waits for the owner.
    AlreadyWaiting,
}

/// Which mark an agent sets on an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkAs {
    Done,
    Reviewer,
    Leader,
}

/// The owner's decision on a waiting card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decided {
    /// The holder that waited, to be told.
    pub agent: String,
    pub kind: WaitKind,
}

pub struct Desk {
    file: Option<PathBuf>,
    saved: Mutex<Saved>,
    /// Cards changed since the board last took them, for its window rows.
    dirty: Mutex<BTreeSet<String>>,
    /// When the board was last observed ([`Desk::observe_due`]).
    looked: Mutex<Option<std::time::Instant>>,
}

/// How often the supervision loop reads the board for the cards' clocks.
pub const OBSERVE_EVERY: std::time::Duration = std::time::Duration::from_secs(20);

impl Desk {
    pub fn in_memory() -> Self {
        Self {
            file: None,
            saved: Mutex::new(Saved::default()),
            dirty: Mutex::new(BTreeSet::new()),
            looked: Mutex::new(None),
        }
    }

    /// Reads `<data>/task-desk.json`; a missing or unreadable file is an empty desk (said in the log).
    pub fn open(data_dir: &Path) -> Self {
        let file = data_dir.join(FILE);
        let saved = match std::fs::read(&file) {
            Ok(bytes) => serde_json::from_slice::<Saved>(&bytes).unwrap_or_else(|e| {
                crate::log_line!(
                    "{}: not read ({e}); the cards' desk starts empty",
                    file.display()
                );
                Saved::default()
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Saved::default(),
            Err(e) => {
                crate::log_line!(
                    "{}: not read ({e}); the cards' desk starts empty",
                    file.display()
                );
                Saved::default()
            }
        };
        Self {
            file: Some(file),
            saved: Mutex::new(saved),
            dirty: Mutex::new(BTreeSet::new()),
            looked: Mutex::new(None),
        }
    }

    fn s(&self) -> std::sync::MutexGuard<'_, Saved> {
        self.saved.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn save(&self, s: &Saved, task: Option<&str>) {
        if let Some(task) = task {
            self.dirty
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(task.to_string());
        }
        let Some(file) = &self.file else {
            return;
        };
        match serde_json::to_vec(s) {
            Ok(bytes) => {
                if let Err(e) = agora_platform::write_private_durable(file, &bytes) {
                    crate::log_line!("{}: not written ({e})", file.display());
                }
            }
            Err(e) => crate::log_line!("{}: not written ({e})", file.display()),
        }
    }

    /// Whether the board is to be read now (at most every [`OBSERVE_EVERY`]); marks it read.
    pub fn observe_due(&self) -> bool {
        let mut looked = self.looked.lock().unwrap_or_else(|e| e.into_inner());
        let now = std::time::Instant::now();
        if looked.is_some_and(|at| now.duration_since(at) < OBSERVE_EVERY) {
            return false;
        }
        *looked = Some(now);
        true
    }

    /// The cards changed since this was last asked, for the board's window rows.
    pub fn take_dirty(&self) -> BTreeSet<String> {
        std::mem::take(&mut *self.dirty.lock().unwrap_or_else(|e| e.into_inner()))
    }

    pub fn card(&self, task: &str) -> Option<Card> {
        self.s().cards.get(task).cloned()
    }

    /// Every card that waits on the owner, oldest wait first.
    pub fn waiting(&self) -> Vec<(String, Card)> {
        let mut out: Vec<(String, Card)> = self
            .s()
            .cards
            .iter()
            .filter(|(_, c)| c.wait.is_some())
            .map(|(t, c)| (t.clone(), c.clone()))
            .collect();
        out.sort_by_key(|(_, c)| c.wait.as_ref().map_or(0, |w| w.since_ms));
        out
    }

    pub fn is_waiting(&self, task: &str) -> bool {
        self.s().cards.get(task).is_some_and(|c| c.wait.is_some())
    }

    pub fn claim_limit(&self) -> u32 {
        self.s().claim_limit
    }

    pub fn approval(&self) -> bool {
        self.s().approval
    }

    /// The owner's settings: the claim limit (0 off, at most [`MAX_CLAIM_LIMIT`]) and whether every completion waits for approval.
    pub fn set_settings(&self, claim_limit: u32, approval: bool) -> Result<(), Refusal> {
        if claim_limit > MAX_CLAIM_LIMIT {
            return Err(Refusal::Invalid);
        }
        let mut s = self.s();
        s.claim_limit = claim_limit;
        s.approval = approval;
        self.save(&s, None);
        Ok(())
    }

    /// Takes the board as it is now: each card's clock follows its status, a card no longer held stops waiting, and cards whose task
    /// left the board are dropped. `asked` holds the cards with an open question to the person (they wait too).
    pub fn observe(&self, board: &[Seen<'_>], asked: &BTreeSet<String>, now: u64) {
        let mut s = self.s();
        let mut changed = Vec::new();
        for seen in board {
            let card = s
                .cards
                .entry(seen.task.to_string())
                .or_insert_with(|| Card {
                    project: seen.project.to_string(),
                    ..Card::default()
                });
            let mut touched = false;
            // A wait ends when its holder no longer holds the card (completed elsewhere, released, taken back).
            if card
                .wait
                .as_ref()
                .is_some_and(|w| seen.status != Status::Claimed || w.agent != seen.owner)
            {
                card.wait = None;
                touched = true;
            }
            if seen.status != Status::Claimed && card.approved {
                card.approved = false;
                touched = true;
            }
            let phase = match seen.status {
                Status::Open => Phase::Open,
                Status::Claimed if card.wait.is_some() || asked.contains(seen.task) => {
                    Phase::Waiting
                }
                Status::Claimed => Phase::Claimed,
                Status::Review => Phase::Review,
                Status::Done => Phase::Done,
            };
            touched |= card.clock.step(phase, seen.owner, now);
            if touched {
                changed.push(seen.task.to_string());
            }
        }
        let present: BTreeSet<&str> = board.iter().map(|b| b.task).collect();
        let before = s.cards.len();
        s.cards.retain(|t, _| present.contains(t.as_str()));
        while s.cards.len() > MAX_CARDS {
            let Some(oldest) = s.cards.keys().next().cloned() else {
                break;
            };
            s.cards.remove(&oldest);
        }
        if !changed.is_empty() || s.cards.len() != before {
            self.dirty
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .extend(changed);
            self.save(&s, None);
        }
    }

    /// The holder `agent` says its card waits on the owner (`reason`), or (`reason` None) that it goes on.
    pub fn wait_person(
        &self,
        agent: &str,
        task: &str,
        project: &str,
        holder: Option<&str>,
        reason: Option<&str>,
        now: u64,
    ) -> Result<(), Refusal> {
        if holder != Some(agent) {
            return Err(Refusal::NotHolder);
        }
        let mut s = self.s();
        let card = s.cards.entry(task.to_string()).or_insert_with(|| Card {
            project: project.to_string(),
            ..Card::default()
        });
        match reason {
            Some(reason) => {
                let reason = clean(reason, MAX_REASON);
                if reason.is_empty() {
                    return Err(Refusal::Invalid);
                }
                card.wait = Some(Wait {
                    kind: WaitKind::Person,
                    reason,
                    since_ms: now,
                    agent: agent.to_string(),
                    summary: String::new(),
                    refs: Vec::new(),
                });
                card.clock.step(Phase::Waiting, agent, now);
            }
            None => {
                if card.wait.take().is_none() {
                    return Err(Refusal::NotWaiting);
                }
                card.clock.step(Phase::Claimed, agent, now);
            }
        }
        self.save(&s, Some(task));
        Ok(())
    }

    /// The holder's `task_complete` on `task`. `reviewer_needed`: the team has a reviewer.
    #[allow(clippy::too_many_arguments)] // the report and the team, each its own value
    pub fn gate_complete(
        &self,
        agent: &str,
        task: &str,
        project: &str,
        summary: &str,
        refs: &[String],
        reviewer_needed: bool,
        now: u64,
    ) -> Gate {
        let mut s = self.s();
        let approval = s.approval;
        let card = s.cards.entry(task.to_string()).or_insert_with(|| Card {
            project: project.to_string(),
            ..Card::default()
        });
        let open: Vec<usize> = card
            .checklist
            .iter()
            .enumerate()
            .filter(|(_, i)| !i.complete(reviewer_needed))
            .map(|(n, _)| n + 1)
            .collect();
        if !open.is_empty() {
            return Gate::ChecklistOpen(open);
        }
        if card.approved {
            card.approved = false;
            self.save(&s, Some(task));
            return Gate::Pass;
        }
        if !approval && card.checklist.is_empty() {
            return Gate::Pass;
        }
        if card
            .wait
            .as_ref()
            .is_some_and(|w| w.kind == WaitKind::Approval && w.agent == agent)
        {
            return Gate::AlreadyWaiting;
        }
        card.wait = Some(Wait {
            kind: WaitKind::Approval,
            reason: String::new(),
            since_ms: now,
            agent: agent.to_string(),
            summary: clean(summary, MAX_SUMMARY),
            refs: refs
                .iter()
                .take(MAX_REFS)
                .map(|r| clean(r, MAX_PROOF))
                .filter(|r| !r.is_empty())
                .collect(),
        });
        card.clock.step(Phase::Waiting, agent, now);
        self.save(&s, Some(task));
        Gate::Waits
    }

    /// The owner decides on a waiting card: approve (the holder's next `task_complete` passes) or reject with `reason` (the card goes
    /// back to its holder, counted as a return). Both end the wait and are written in the card's conversation.
    pub fn decide(
        &self,
        task: &str,
        approve: bool,
        reason: &str,
        by: &str,
        now: u64,
    ) -> Result<Decided, Refusal> {
        let mut s = self.s();
        let card = s.cards.get_mut(task).ok_or(Refusal::NotWaiting)?;
        let wait = card.wait.take().ok_or(Refusal::NotWaiting)?;
        let reason = clean(reason, MAX_REASON);
        let text = match (approve, reason.is_empty()) {
            (true, true) => "Approved".to_string(),
            (true, false) => format!("Approved: {reason}"),
            (false, true) => "Rejected".to_string(),
            (false, false) => format!("Rejected: {reason}"),
        };
        push_note(card, by, &text, now);
        card.approved = approve && wait.kind == WaitKind::Approval;
        card.clock.step(Phase::Claimed, &wait.agent, now);
        if !approve {
            card.clock.returns = card.clock.returns.saturating_add(1);
        }
        self.save(&s, Some(task));
        Ok(Decided {
            agent: wait.agent,
            kind: wait.kind,
        })
    }

    /// A note in the card's conversation, from `by` (`person`, `telegram` or an agent).
    pub fn note(
        &self,
        task: &str,
        project: &str,
        by: &str,
        text: &str,
        now: u64,
    ) -> Result<Note, Refusal> {
        let text = clean(text, MAX_NOTE);
        if text.is_empty() {
            return Err(Refusal::Invalid);
        }
        let mut s = self.s();
        let card = s.cards.entry(task.to_string()).or_insert_with(|| Card {
            project: project.to_string(),
            ..Card::default()
        });
        let note = push_note(card, by, &text, now);
        self.save(&s, Some(task));
        Ok(note)
    }

    /// Adds items to the checklist (the owner, the project's leader, or the card's creator).
    pub fn add_items(&self, task: &str, project: &str, texts: &[String]) -> Result<usize, Refusal> {
        let texts: Vec<String> = texts
            .iter()
            .map(|t| clean(t, MAX_ITEM))
            .filter(|t| !t.is_empty())
            .collect();
        if texts.is_empty() {
            return Err(Refusal::Invalid);
        }
        let mut s = self.s();
        let card = s.cards.entry(task.to_string()).or_insert_with(|| Card {
            project: project.to_string(),
            ..Card::default()
        });
        if card.checklist.len() + texts.len() > MAX_ITEMS {
            return Err(Refusal::ChecklistFull);
        }
        card.checklist.extend(texts.into_iter().map(|text| Item {
            text,
            done: None,
            reviewer: None,
            leader: None,
        }));
        let n = card.checklist.len();
        self.save(&s, Some(task));
        Ok(n)
    }

    /// Removes the 1-based `item` (the owner or the leader).
    pub fn remove_item(&self, task: &str, item: usize) -> Result<(), Refusal> {
        let mut s = self.s();
        let card = s.cards.get_mut(task).ok_or(Refusal::NotFound)?;
        if item == 0 || item > card.checklist.len() {
            return Err(Refusal::NotFound);
        }
        card.checklist.remove(item - 1);
        self.save(&s, Some(task));
        Ok(())
    }

    /// Sets (or with `undo` clears) a mark on the 1-based `item`. The caller checked that `by` may set it.
    #[allow(clippy::too_many_arguments)] // the act and who did it, each its own value
    pub fn mark(
        &self,
        task: &str,
        item: usize,
        as_: MarkAs,
        by: &str,
        proof: &str,
        undo: bool,
        now: u64,
    ) -> Result<Item, Refusal> {
        let mut s = self.s();
        let card = s.cards.get_mut(task).ok_or(Refusal::NotFound)?;
        let it = item
            .checked_sub(1)
            .and_then(|i| card.checklist.get_mut(i))
            .ok_or(Refusal::NotFound)?;
        let slot = match as_ {
            MarkAs::Done => &mut it.done,
            MarkAs::Reviewer => &mut it.reviewer,
            MarkAs::Leader => &mut it.leader,
        };
        *slot = (!undo).then(|| Mark {
            by: by.to_string(),
            at_ms: now,
            proof: clean(proof, MAX_PROOF),
        });
        let out = it.clone();
        self.save(&s, Some(task));
        Ok(out)
    }

    /// Whether `agent` may take one more card, holding `held` (its claimed cards) now.
    pub fn may_claim(&self, held: &[String]) -> bool {
        let s = self.s();
        if s.claim_limit == 0 {
            return true;
        }
        let counted = held
            .iter()
            .filter(|t| !s.cards.get(t.as_str()).is_some_and(|c| c.wait.is_some()))
            .count();
        counted < s.claim_limit as usize
    }
}

/// ADR-0194: what the owner's device signs for a `TaskDeskAct`: the lowercase hex SHA-256 of the v3 signed list of the project, the
/// task, the act's name and its text.
pub fn act_digest(project: &str, task: &str, act: &str, text: &str) -> String {
    let data = crate::directory::signed_list(&[
        project.to_string(),
        task.to_string(),
        act.to_string(),
        text.to_string(),
    ]);
    ring::digest::digest(&ring::digest::SHA256, data.as_bytes())
        .as_ref()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A `TaskDeskAct`'s name and signed text.
pub fn act_words(a: &agora_protocol::v1::TaskDeskAct) -> Option<(&'static str, String)> {
    use agora_protocol::v1::task_desk_act::Act;
    Some(match a.act.as_ref()? {
        Act::Decide(d) => (
            if d.approve { "approve" } else { "reject" },
            d.reason.clone(),
        ),
        Act::Note(n) => ("note", n.clone()),
        Act::AddItems(i) => ("add", i.items.join("\n")),
        Act::RemoveItem(n) => ("remove", n.to_string()),
    })
}

/// The card's desk for the window's row.
pub fn public(card: &Card, reviewer_needed: bool) -> agora_protocol::v1::TaskDesk {
    use agora_protocol::v1 as p;
    let mark = |m: &Option<Mark>| {
        m.as_ref().map(|m| p::TaskDeskMark {
            by: m.by.clone(),
            at_ms: m.at_ms,
            proof: m.proof.clone(),
        })
    };
    let c = &card.clock;
    p::TaskDesk {
        wait: card.wait.as_ref().map(|w| p::TaskDeskWait {
            approval: w.kind == WaitKind::Approval,
            reason: w.reason.clone(),
            since_ms: w.since_ms,
            agent_id: w.agent.clone(),
            summary: w.summary.clone(),
            refs: w.refs.clone(),
        }),
        checklist: card
            .checklist
            .iter()
            .map(|i| p::TaskDeskItem {
                text: i.text.clone(),
                done: mark(&i.done),
                reviewer: mark(&i.reviewer),
                leader: mark(&i.leader),
            })
            .collect(),
        notes: card
            .notes
            .iter()
            .rev()
            .take(30)
            .rev()
            .map(|n| p::TaskDeskNote {
                at_ms: n.at_ms,
                by: n.by.clone(),
                text: n.text.clone(),
            })
            .collect(),
        clock: Some(p::TaskDeskClock {
            claimed_since_ms: c.claimed_since_ms,
            open_ms: c.open_ms,
            claimed_ms: c.claimed_ms,
            waiting_ms: c.waiting_ms,
            review_ms: c.review_ms,
            returns: c.returns,
            phase_since_ms: c.since_ms,
        }),
        approved: card.approved,
        reviewer_needed,
    }
}

fn push_note(card: &mut Card, by: &str, text: &str, now: u64) -> Note {
    let note = Note {
        at_ms: now,
        by: by.to_string(),
        text: text.to_string(),
    };
    card.notes.push(note.clone());
    if card.notes.len() > MAX_NOTES {
        let extra = card.notes.len() - MAX_NOTES;
        card.notes.drain(..extra);
    }
    note
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)] // tests

    use super::*;

    fn seen<'a>(task: &'a str, status: Status, owner: &'a str) -> Seen<'a> {
        Seen {
            task,
            project: "p",
            status,
            owner,
        }
    }

    #[test]
    fn the_clock_counts_each_phase_and_the_returns() {
        let d = Desk::in_memory();
        let none = BTreeSet::new();
        d.observe(&[seen("t-1", Status::Open, "")], &none, 1_000);
        d.observe(&[seen("t-1", Status::Claimed, "a1")], &none, 4_000);
        d.wait_person(
            "a1",
            "t-1",
            "p",
            Some("a1"),
            Some("look at the demo"),
            10_000,
        )
        .unwrap();
        assert!(d.is_waiting("t-1"));
        d.observe(&[seen("t-1", Status::Claimed, "a1")], &none, 12_000);
        let c = d.card("t-1").unwrap();
        assert_eq!(
            (
                c.clock.open_ms,
                c.clock.claimed_ms,
                c.clock.phase,
                c.clock.claimed_since_ms
            ),
            (3_000, 6_000, Phase::Waiting, 4_000)
        );
        d.observe(&[seen("t-1", Status::Done, "a1")], &none, 20_000);
        let c = d.card("t-1").unwrap();
        assert_eq!((c.clock.waiting_ms, c.clock.claimed_since_ms), (10_000, 0));
        assert!(c.wait.is_none(), "a done card waits no more");
        d.observe(&[seen("t-1", Status::Open, "")], &none, 30_000);
        assert_eq!(d.card("t-1").unwrap().clock.returns, 1);
        d.observe(&[], &none, 31_000);
        assert!(d.card("t-1").is_none(), "a card off the board is dropped");
    }

    #[test]
    fn an_open_question_counts_as_waiting() {
        let d = Desk::in_memory();
        let asked: BTreeSet<String> = ["t-2".to_string()].into();
        d.observe(&[seen("t-2", Status::Claimed, "a1")], &asked, 1);
        assert_eq!(d.card("t-2").unwrap().clock.phase, Phase::Waiting);
    }

    #[test]
    fn only_the_holder_waits_and_resumes() {
        let d = Desk::in_memory();
        assert_eq!(
            d.wait_person("a2", "t-1", "p", Some("a1"), Some("x"), 1),
            Err(Refusal::NotHolder)
        );
        assert_eq!(
            d.wait_person("a1", "t-1", "p", Some("a1"), None, 1),
            Err(Refusal::NotWaiting)
        );
        d.wait_person("a1", "t-1", "p", Some("a1"), Some("x"), 1)
            .unwrap();
        d.wait_person("a1", "t-1", "p", Some("a1"), None, 2)
            .unwrap();
        assert!(!d.is_waiting("t-1"));
    }

    #[test]
    fn completion_waits_for_the_checklist_and_the_owner() {
        let d = Desk::in_memory();
        assert_eq!(
            d.gate_complete("a1", "t-1", "p", "s", &[], false, 1),
            Gate::Pass,
            "no checklist, no approval: as before"
        );
        d.add_items("t-1", "p", &["tests pass".into(), "docs".into()])
            .unwrap();
        assert_eq!(
            d.gate_complete("a1", "t-1", "p", "s", &[], true, 2),
            Gate::ChecklistOpen(vec![1, 2])
        );
        for i in 1..=2 {
            d.mark("t-1", i, MarkAs::Done, "a1", "abc123", false, 3)
                .unwrap();
            d.mark("t-1", i, MarkAs::Leader, "lead", "", false, 3)
                .unwrap();
        }
        assert_eq!(
            d.gate_complete("a1", "t-1", "p", "s", &[], true, 4),
            Gate::ChecklistOpen(vec![1, 2]),
            "the reviewer's marks too"
        );
        assert_eq!(
            d.gate_complete("a1", "t-1", "p", "done it", &["abc".into()], false, 5),
            Gate::Waits
        );
        assert_eq!(
            d.gate_complete("a1", "t-1", "p", "s", &[], false, 6),
            Gate::AlreadyWaiting
        );
        assert_eq!(d.waiting()[0].1.wait.as_ref().unwrap().summary, "done it");
        let back = d
            .decide("t-1", false, "the light theme is off", "telegram", 7)
            .unwrap();
        assert_eq!(
            back,
            Decided {
                agent: "a1".into(),
                kind: WaitKind::Approval
            }
        );
        let c = d.card("t-1").unwrap();
        assert_eq!(
            (c.clock.returns, c.notes.last().unwrap().text.as_str()),
            (1, "Rejected: the light theme is off")
        );
        assert_eq!(
            d.gate_complete("a1", "t-1", "p", "s", &[], false, 8),
            Gate::Waits
        );
        d.decide("t-1", true, "", "person", 9).unwrap();
        assert_eq!(
            d.gate_complete("a1", "t-1", "p", "s", &[], false, 10),
            Gate::Pass
        );
    }

    #[test]
    fn the_owners_approval_setting_holds_every_completion() {
        let d = Desk::in_memory();
        d.set_settings(2, true).unwrap();
        assert_eq!(
            d.gate_complete("a1", "t-9", "p", "s", &[], false, 1),
            Gate::Waits
        );
        assert_eq!(d.set_settings(11, false), Err(Refusal::Invalid));
    }

    #[test]
    fn the_claim_limit_leaves_out_waiting_cards() {
        let d = Desk::in_memory();
        assert!(
            d.may_claim(&["t-1".into(), "t-2".into(), "t-3".into()]),
            "no limit by default"
        );
        d.set_settings(2, false).unwrap();
        assert!(d.may_claim(&["t-1".into()]));
        assert!(!d.may_claim(&["t-1".into(), "t-2".into()]));
        d.wait_person("a1", "t-2", "p", Some("a1"), Some("demo"), 1)
            .unwrap();
        assert!(d.may_claim(&["t-1".into(), "t-2".into()]));
    }

    #[test]
    fn notes_and_items_are_bounded_and_kept_on_disk() {
        let dir = std::env::temp_dir().join(format!("agora-desk-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let d = Desk::open(&dir);
        for n in 0..(MAX_NOTES + 5) {
            d.note("t-1", "p", "person", &format!("n{n}"), n as u64)
                .unwrap();
        }
        assert_eq!(
            d.note("t-1", "p", "person", " \u{202E} ", 1),
            Err(Refusal::Invalid)
        );
        let many: Vec<String> = (0..=MAX_ITEMS).map(|n| format!("i{n}")).collect();
        assert_eq!(d.add_items("t-1", "p", &many), Err(Refusal::ChecklistFull));
        d.add_items("t-1", "p", &many[..2]).unwrap();
        d.remove_item("t-1", 1).unwrap();
        let again = Desk::open(&dir);
        let c = again.card("t-1").unwrap();
        assert_eq!(
            (
                c.notes.len(),
                c.notes[0].text.as_str(),
                c.checklist[0].text.as_str()
            ),
            (MAX_NOTES, "n5", "i1")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
