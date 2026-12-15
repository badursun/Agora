//! ADR-0187 (fork, 2026-12-16): the questions this machine's agents asked the person (`ask_person`), kept on the node so an agent
//! can list them again after its context was compacted or the node restarted (`my_questions`), and the person's answers to them.
//! Kept in `<data>/person-questions.json`, private to the node's user, written whole. A question is an agent's untrusted text: it is
//! cleaned and bounded here and shown as plain text.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

/// The file, in the node's data folder.
pub const FILE: &str = "person-questions.json";
/// At most this many open questions per agent.
pub const MAX_OPEN_PER_AGENT: usize = 20;
/// At most this many questions in all (open and answered); past it the oldest answered or withdrawn go first.
pub const MAX_ALL: usize = 500;
/// Answered and withdrawn questions are kept this long.
pub const KEEP_MS: u64 = 7 * 24 * 60 * 60 * 1000;
/// At most this many questions per agent in [`RATE_WINDOW_MS`].
pub const RATE: usize = 10;
pub const RATE_WINDOW_MS: u64 = 60 * 60 * 1000;
/// The longest question, reason and answer (bytes, cut at a character).
pub const MAX_QUESTION: usize = 2000;
pub const MAX_REASON: usize = 500;
pub const MAX_ANSWER: usize = 4000;

/// Where a question stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Open,
    Answered,
    Withdrawn,
}

impl State {
    pub fn word(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Answered => "answered",
            Self::Withdrawn => "withdrawn",
        }
    }
}

/// One question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    /// `q-<n>`, unique on this node.
    pub id: String,
    pub agent: String,
    pub project: String,
    /// The board card it is about (ADR-0187 decision 0); empty when the agent held none.
    #[serde(default)]
    pub task: String,
    pub question: String,
    pub reason: String,
    #[serde(default)]
    pub refs: Vec<String>,
    pub asked_at_ms: u64,
    pub state: State,
    #[serde(default)]
    pub answer: String,
    /// Who answered (`person:<id>`), empty until answered.
    #[serde(default)]
    pub answered_by: String,
    #[serde(default)]
    pub answered_at_ms: u64,
}

/// Why a question was not taken or not answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The question was empty after cleaning.
    Empty,
    /// The agent has [`MAX_OPEN_PER_AGENT`] open questions.
    TooManyOpen,
    /// More than [`RATE`] in [`RATE_WINDOW_MS`].
    RateLimited,
    /// No such question for that agent.
    NotFound,
    /// It was answered or withdrawn already.
    NotOpen,
}

impl Refusal {
    /// The stable error word for the tool's answer.
    pub fn code(self) -> &'static str {
        match self {
            Self::Empty => "question.empty",
            Self::TooManyOpen => "question.too_many_open",
            Self::RateLimited => "mesh.rate_limited",
            Self::NotFound => "question.not_found",
            Self::NotOpen => "question.not_open",
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
struct Saved {
    next: u64,
    questions: Vec<Question>,
}

/// Drops control and hidden characters (keeps newlines and tabs) and cuts at `max` bytes on a character boundary.
pub fn clean(text: &str, max: usize) -> String {
    let mut out = String::new();
    for c in text.trim().chars() {
        let hidden = c.is_control() && c != '\n' && c != '\t'
            || matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}');
        if hidden {
            continue;
        }
        if out.len() + c.len_utf8() > max {
            break;
        }
        out.push(c);
    }
    out
}

/// ADR-0187: a person's message that answers a question starts with its id (`q-5`, then `:`, a space or a new line); the id and the
/// rest, trimmed. `None` for any other message.
pub fn answer_in(body: &str) -> Option<(&str, &str)> {
    let body = body.trim_start();
    let digits = body.strip_prefix("q-")?;
    let n = digits.bytes().take_while(u8::is_ascii_digit).count();
    if n == 0 || n > 12 {
        return None;
    }
    let (id, rest) = body.split_at(2 + n);
    match rest.chars().next() {
        None => Some((id, "")),
        Some(c) if c == ':' || c.is_whitespace() => Some((id, rest.trim_start_matches(':').trim())),
        Some(_) => None,
    }
}

/// Who asks: the agent, its project and the board card the question is about.
#[derive(Debug, Clone, Copy)]
pub struct Asker<'a> {
    pub agent: &'a str,
    pub project: &'a str,
    pub task: &'a str,
}

/// The node's questions.
pub struct Questions {
    file: Option<PathBuf>,
    saved: Mutex<Saved>,
    /// Told of every question asked, answered or withdrawn (the node's `PersonQuestionChanged`).
    changed: Mutex<Option<Changed>>,
}

/// What is told of a changed question.
pub type Changed = Box<dyn Fn(&Question) + Send + Sync>;

impl Questions {
    /// In memory only (tests).
    pub fn in_memory() -> Self {
        Self {
            file: None,
            saved: Mutex::new(Saved::default()),
            changed: Mutex::new(None),
        }
    }

    /// Reads `<data>/person-questions.json`. A missing file is no question; one that cannot be read is no question too, said in the
    /// node's log.
    pub fn open(data_dir: &Path) -> Self {
        let file = data_dir.join(FILE);
        let saved = match std::fs::read(&file) {
            Ok(bytes) => serde_json::from_slice::<Saved>(&bytes).unwrap_or_else(|e| {
                crate::log_line!("{}: not read ({e}); no question kept", file.display());
                Saved::default()
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Saved::default(),
            Err(e) => {
                crate::log_line!("{}: not read ({e}); no question kept", file.display());
                Saved::default()
            }
        };
        Self {
            file: Some(file),
            saved: Mutex::new(saved),
            changed: Mutex::new(None),
        }
    }

    /// Sets who is told of each change.
    pub fn on_change(&self, changed: Changed) {
        *self.changed.lock().unwrap_or_else(|e| e.into_inner()) = Some(changed);
    }

    fn tell(&self, q: &Question) {
        if let Some(f) = &*self.changed.lock().unwrap_or_else(|e| e.into_inner()) {
            f(q);
        }
    }

    fn save(&self, s: &Saved) {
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

    /// Drops answered and withdrawn questions older than [`KEEP_MS`], then the oldest of them past [`MAX_ALL`].
    fn prune(s: &mut Saved, now_ms: u64) {
        s.questions.retain(|q| {
            q.state == State::Open
                || now_ms.saturating_sub(q.answered_at_ms.max(q.asked_at_ms)) < KEEP_MS
        });
        while s.questions.len() > MAX_ALL {
            let Some(i) = s.questions.iter().position(|q| q.state != State::Open) else {
                break;
            };
            s.questions.remove(i);
        }
    }

    /// `who` (an agent and its project) asks the person. Returns the kept question.
    pub fn ask(
        &self,
        who: Asker<'_>,
        question: &str,
        reason: &str,
        refs: &[String],
        now_ms: u64,
    ) -> Result<Question, Refusal> {
        let Asker {
            agent,
            project,
            task,
        } = who;
        let question = clean(question, MAX_QUESTION);
        if question.is_empty() {
            return Err(Refusal::Empty);
        }
        let mut s = self.saved.lock().unwrap_or_else(|e| e.into_inner());
        Self::prune(&mut s, now_ms);
        let mine = s.questions.iter().filter(|q| q.agent == agent);
        if mine.clone().filter(|q| q.state == State::Open).count() >= MAX_OPEN_PER_AGENT {
            return Err(Refusal::TooManyOpen);
        }
        if mine
            .filter(|q| now_ms.saturating_sub(q.asked_at_ms) < RATE_WINDOW_MS)
            .count()
            >= RATE
        {
            return Err(Refusal::RateLimited);
        }
        s.next += 1;
        let q = Question {
            id: format!("q-{}", s.next),
            agent: agent.to_string(),
            project: project.to_string(),
            task: clean(task, 64),
            question,
            reason: clean(reason, MAX_REASON),
            refs: refs
                .iter()
                .take(8)
                .map(|r| clean(r, 200))
                .filter(|r| !r.is_empty())
                .collect(),
            asked_at_ms: now_ms,
            state: State::Open,
            answer: String::new(),
            answered_by: String::new(),
            answered_at_ms: 0,
        };
        s.questions.push(q.clone());
        self.save(&s);
        drop(s);
        self.tell(&q);
        Ok(q)
    }

    /// The person `by` answers `id`, a question of `agent`.
    pub fn answer(
        &self,
        agent: &str,
        id: &str,
        by: &str,
        answer: &str,
        now_ms: u64,
    ) -> Result<Question, Refusal> {
        self.close(
            agent,
            id,
            State::Answered,
            by,
            &clean(answer, MAX_ANSWER),
            now_ms,
        )
    }

    /// `agent` withdraws its own open question `id` (it found the answer itself).
    pub fn withdraw(&self, agent: &str, id: &str, now_ms: u64) -> Result<Question, Refusal> {
        self.close(agent, id, State::Withdrawn, "", "", now_ms)
    }

    fn close(
        &self,
        agent: &str,
        id: &str,
        to: State,
        by: &str,
        answer: &str,
        now_ms: u64,
    ) -> Result<Question, Refusal> {
        let mut s = self.saved.lock().unwrap_or_else(|e| e.into_inner());
        let q = s
            .questions
            .iter_mut()
            .find(|q| q.id == id && q.agent == agent)
            .ok_or(Refusal::NotFound)?;
        if q.state != State::Open {
            return Err(Refusal::NotOpen);
        }
        q.state = to;
        q.answer = answer.to_string();
        q.answered_by = by.to_string();
        q.answered_at_ms = now_ms;
        let q = q.clone();
        self.save(&s);
        drop(s);
        self.tell(&q);
        Ok(q)
    }

    /// `agent`'s questions, oldest first; only those in `state` when given.
    pub fn of(&self, agent: &str, state: Option<State>) -> Vec<Question> {
        let s = self.saved.lock().unwrap_or_else(|e| e.into_inner());
        s.questions
            .iter()
            .filter(|q| q.agent == agent && state.is_none_or(|w| q.state == w))
            .cloned()
            .collect()
    }

    /// Every open question on this node, oldest first (the window's Waiting for you list).
    pub fn open_all(&self) -> Vec<Question> {
        let s = self.saved.lock().unwrap_or_else(|e| e.into_inner());
        s.questions
            .iter()
            .filter(|q| q.state == State::Open)
            .cloned()
            .collect()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)] // unwrap and expect are allowed in tests
mod tests {
    use super::*;

    #[test]
    fn a_question_is_cleaned_kept_answered_once_and_listed_by_its_agent() {
        let qs = Questions::in_memory();
        assert_eq!(
            qs.ask(
                Asker {
                    agent: "agent-1",
                    project: "p",
                    task: ""
                },
                " \u{202E}  ",
                "",
                &[],
                0
            )
            .unwrap_err(),
            Refusal::Empty
        );
        let q = qs
            .ask(
                Asker {
                    agent: "agent-1",
                    project: "p",
                    task: "",
                },
                "Which port?\u{0007}",
                "the preview needs one",
                &["t-1".into()],
                10,
            )
            .unwrap();
        assert_eq!(
            (q.id.as_str(), q.question.as_str(), q.state),
            ("q-1", "Which port?", State::Open)
        );
        assert_eq!(qs.of("agent-2", None), []);
        assert_eq!(
            qs.answer("agent-2", "q-1", "person:x", "53100", 20)
                .unwrap_err(),
            Refusal::NotFound
        );
        let a = qs
            .answer("agent-1", "q-1", "person:x", "53100", 20)
            .unwrap();
        assert_eq!(
            (a.state, a.answer.as_str(), a.answered_at_ms),
            (State::Answered, "53100", 20)
        );
        assert_eq!(
            qs.answer("agent-1", "q-1", "person:x", "again", 30)
                .unwrap_err(),
            Refusal::NotOpen
        );
        assert_eq!(qs.of("agent-1", Some(State::Open)), []);
        assert_eq!(qs.of("agent-1", Some(State::Answered)).len(), 1);
        assert!(qs.open_all().is_empty());
    }

    #[test]
    fn an_agent_is_bounded_by_rate_and_open_questions() {
        let qs = Questions::in_memory();
        for i in 0..RATE {
            qs.ask(
                Asker {
                    agent: "a",
                    project: "p",
                    task: "",
                },
                &format!("q{i}"),
                "",
                &[],
                i as u64,
            )
            .unwrap();
        }
        assert_eq!(
            qs.ask(
                Asker {
                    agent: "a",
                    project: "p",
                    task: ""
                },
                "one more",
                "",
                &[],
                100
            )
            .unwrap_err(),
            Refusal::RateLimited
        );
        assert!(qs
            .ask(
                Asker {
                    agent: "b",
                    project: "p",
                    task: ""
                },
                "another agent",
                "",
                &[],
                100
            )
            .is_ok());
        let later = RATE_WINDOW_MS + 100;
        for i in 0..MAX_OPEN_PER_AGENT - RATE {
            qs.ask(
                Asker {
                    agent: "a",
                    project: "p",
                    task: "",
                },
                &format!("r{i}"),
                "",
                &[],
                later + i as u64,
            )
            .unwrap();
        }
        assert_eq!(
            qs.ask(
                Asker {
                    agent: "a",
                    project: "p",
                    task: ""
                },
                "too many",
                "",
                &[],
                3 * RATE_WINDOW_MS
            )
            .unwrap_err(),
            Refusal::TooManyOpen
        );
        qs.withdraw("a", "q-1", 3 * RATE_WINDOW_MS).unwrap();
        assert!(qs
            .ask(
                Asker {
                    agent: "a",
                    project: "p",
                    task: ""
                },
                "room again",
                "",
                &[],
                3 * RATE_WINDOW_MS + 1
            )
            .is_ok());
    }

    #[test]
    fn answered_questions_go_after_a_week_and_the_file_keeps_them_across_a_restart() {
        let dir = std::env::temp_dir().join(format!("agora-pq-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let qs = Questions::open(&dir);
        qs.ask(
            Asker {
                agent: "a",
                project: "p",
                task: "",
            },
            "kept?",
            "why",
            &[],
            0,
        )
        .unwrap();
        qs.ask(
            Asker {
                agent: "a",
                project: "p",
                task: "",
            },
            "answered",
            "",
            &[],
            1,
        )
        .unwrap();
        qs.answer("a", "q-2", "person:x", "yes", 2).unwrap();
        let again = Questions::open(&dir);
        assert_eq!(again.of("a", None).len(), 2);
        assert_eq!(again.of("a", Some(State::Open))[0].reason, "why");
        again
            .ask(
                Asker {
                    agent: "a",
                    project: "p",
                    task: "",
                },
                "a week on",
                "",
                &[],
                KEEP_MS + 10,
            )
            .unwrap();
        let ids: Vec<String> = again.of("a", None).into_iter().map(|q| q.id).collect();
        assert_eq!(
            ids,
            ["q-1", "q-3"],
            "the answered one went, the open one stays"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_answer_is_found_by_the_id_it_starts_with() {
        assert_eq!(answer_in("q-5: use 53100"), Some(("q-5", "use 53100")));
        assert_eq!(answer_in("  q-12\nyes"), Some(("q-12", "yes")));
        assert_eq!(answer_in("q-7"), Some(("q-7", "")));
        assert_eq!(answer_in("q-7x yes"), None);
        assert_eq!(answer_in("q- yes"), None);
        assert_eq!(answer_in("see q-5"), None);
    }

    #[test]
    fn long_text_is_cut_at_a_character() {
        let s = "ş".repeat(MAX_QUESTION);
        let c = clean(&s, MAX_QUESTION);
        assert!(c.len() <= MAX_QUESTION && c.chars().all(|ch| ch == 'ş'));
    }
}
