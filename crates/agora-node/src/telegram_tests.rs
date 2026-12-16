#![allow(clippy::unwrap_used, clippy::expect_used)] // tests

use super::*;
use crate::person_questions::Asker;

const TOKEN_A: &str = "123456:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
const OWNER: i64 = 4242;

/// The Bot API as the tests script it: each call is recorded, and answered by `answer` (200 with a new message id by default).
#[derive(Default)]
struct Fake {
    calls: Mutex<Vec<(String, Value)>>,
    status: Mutex<u16>,
    updates: Mutex<Vec<Value>>,
}

impl Api for Fake {
    fn call(
        &self,
        token: &str,
        method: &str,
        body: &Value,
        _: Duration,
    ) -> Result<(u16, Value), Unreachable> {
        assert_eq!(token, TOKEN_A);
        let mut calls = self.calls.lock().unwrap();
        calls.push((method.to_string(), body.clone()));
        let status = match *self.status.lock().unwrap() {
            0 => 200,
            s => s,
        };
        let result = if method == "getUpdates" {
            Value::Array(std::mem::take(&mut *self.updates.lock().unwrap()))
        } else {
            json!({"message_id": 100 + calls.len() as i64})
        };
        Ok((status, result))
    }
}

impl Fake {
    fn sent(&self) -> Vec<Value> {
        self.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|(m, _)| m == "sendMessage")
            .map(|(_, b)| b.clone())
            .collect()
    }
}

struct View {
    qs: Arc<Questions>,
    leaders: Vec<String>,
    answers: Mutex<Vec<(String, String, String)>>,
}

impl Node for View {
    fn questions(&self) -> Option<Arc<Questions>> {
        Some(Arc::clone(&self.qs))
    }
    fn leads(&self, agent: &str) -> bool {
        self.leaders.iter().any(|l| l == agent)
    }
    fn label(&self, _: &str) -> String {
        String::new()
    }
    fn answer(&self, person: &str, agent: &str, body: &str) -> Result<(), Error> {
        let (id, text) = crate::person_questions::answer_in(body).unwrap();
        self.qs.answer(agent, id, person, text, 5).unwrap();
        self.answers
            .lock()
            .unwrap()
            .push((person.into(), agent.into(), body.into()));
        Ok(())
    }
}

struct Setup {
    t: Telegram,
    api: Arc<Fake>,
    view: Arc<View>,
    _dir: Dir,
}

/// A folder of its own under the system's temporary folder, removed at the end.
struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn setup(name: &str) -> Setup {
    let dir = std::env::temp_dir().join(format!("agora-telegram-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let api = Arc::new(Fake::default());
    let view = Arc::new(View {
        qs: Arc::new(Questions::in_memory()),
        leaders: vec!["lead".into()],
        answers: Mutex::default(),
    });
    let t = Telegram::new(
        Some(&dir),
        "minipc",
        Arc::clone(&api) as Arc<dyn Api>,
        Arc::clone(&view) as Arc<dyn Node>,
        Arc::new(AtomicBool::new(false)),
    );
    t.set(&on(TOKEN_A)).unwrap();
    Setup {
        t,
        api,
        view,
        _dir: Dir(dir),
    }
}

fn on(token: &str) -> v1::TelegramSettingsSet {
    v1::TelegramSettingsSet {
        enabled: true,
        bot_token: token.into(),
        owner_user_id: OWNER,
        language: "en".into(),
        authorization: None,
    }
}

fn ask(qs: &Questions, agent: &str, text: &str) -> Question {
    qs.ask(
        Asker {
            agent,
            project: "shop",
            task: "t-1",
        },
        text,
        "to pick the port",
        &[],
        1,
    )
    .unwrap()
}

fn reply(from: i64, chat_type: &str, to: Option<i64>, text: &str) -> Value {
    let mut m = json!({
        "message_id": 900,
        "from": {"id": from},
        "chat": {"id": from, "type": chat_type},
        "text": text,
    });
    if let Some(to) = to {
        m["reply_to_message"] = json!({"message_id": to});
    }
    json!({"update_id": 7, "message": m})
}

#[test]
fn a_token_has_the_bot_api_shape() {
    assert!(token_ok(TOKEN_A));
    assert!(!token_ok("123456"));
    assert!(!token_ok("abc:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"));
    assert!(!token_ok("123:short"));
    assert!(!token_ok("123:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA/A"));
}

#[test]
fn the_signed_digest_binds_the_token_and_the_user() {
    let base = set_digest(&on(TOKEN_A));
    // The same value the window's `telegramDigest` gives (apps/web/src/net/directory.test.ts).
    assert_eq!(
        base,
        "55a17a0ca0e39e4e48ad908494f571fddbb5b5eed689699cf95e5d56fc921629"
    );
    assert_ne!(
        base,
        set_digest(&on("999:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"))
    );
    assert_ne!(
        base,
        set_digest(&v1::TelegramSettingsSet {
            owner_user_id: 1,
            ..on(TOKEN_A)
        })
    );
    assert_ne!(
        base,
        set_digest(&v1::TelegramSettingsSet {
            enabled: false,
            ..on(TOKEN_A)
        })
    );
    assert_ne!(base, set_digest(&on("")));
}

#[test]
fn the_settings_never_carry_the_token_and_an_empty_one_keeps_it() {
    let s = setup("settings");
    let got = s.t.settings();
    assert!(got.token_set);
    assert_eq!(got.token_hint, "AAAA");
    assert_eq!(got.owner_user_id, OWNER);
    assert!(!format!("{got:?}").contains(TOKEN_A));
    s.t.set(&on("")).unwrap();
    assert!(s.t.settings().token_set);
    assert!(s.t.set(&on("nope")).is_err());
    assert!(s
        .t
        .set(&v1::TelegramSettingsSet {
            owner_user_id: 0,
            ..on("")
        })
        .is_err());
    let file = std::fs::read_to_string(s._dir.0.join(FILE)).unwrap();
    assert!(!file.contains(TOKEN_A));
}

#[test]
fn only_open_questions_of_leaders_go_out_and_each_once() {
    let s = setup("send");
    let q = ask(&s.view.qs, "lead", "Which port?");
    ask(&s.view.qs, "dev", "Not a leader's");
    assert!(s.t.send_round());
    assert!(s.t.send_round());
    let sent = s.api.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0]["chat_id"], OWNER);
    let text = sent[0]["text"].as_str().unwrap();
    assert!(text.contains("Which port?") && text.contains("minipc") && text.contains("t-1"));
    assert!(text.ends_with("Reply to this message to answer."));
    assert_eq!(s.t.lock().saved.sent[0].question, q.id);
}

#[test]
fn a_question_closed_elsewhere_gets_one_note() {
    let s = setup("closed");
    let q = ask(&s.view.qs, "lead", "Which port?");
    s.t.send_round();
    s.view
        .qs
        .answer("lead", &q.id, "person:p", "53100", 3)
        .unwrap();
    s.t.send_round();
    s.t.send_round();
    let sent = s.api.sent();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[1]["text"], "Answered in Agora.");
    assert_eq!(sent[1]["reply_parameters"]["message_id"], 101);
    assert!(s.t.lock().saved.sent.is_empty());
}

#[test]
fn the_owners_reply_answers_the_question() {
    let s = setup("answer");
    let q = ask(&s.view.qs, "lead", "Which port?");
    s.t.send_round();
    s.api
        .updates
        .lock()
        .unwrap()
        .push(reply(OWNER, "private", Some(101), "53100"));
    assert!(s.t.poll_round(0));
    let answers = s.view.answers.lock().unwrap().clone();
    assert_eq!(
        answers,
        vec![(
            format!("person:telegram-{OWNER}"),
            "lead".into(),
            format!("{}: 53100", q.id)
        )]
    );
    assert_eq!(s.t.lock().saved.offset, 8);
    assert_eq!(s.api.sent().last().unwrap()["text"], "Sent to lead.");
    // Answered from Telegram: no "answered in Agora" note afterwards.
    s.t.send_round();
    assert_eq!(s.api.sent().len(), 2);
}

#[test]
fn anyone_else_is_ignored_and_the_owner_gets_a_hint() {
    let s = setup("others");
    ask(&s.view.qs, "lead", "Which port?");
    s.t.send_round();
    s.api.updates.lock().unwrap().extend([
        reply(1, "private", Some(101), "hijack"),
        reply(OWNER, "group", Some(101), "in a group"),
    ]);
    s.t.poll_round(0);
    assert!(s.view.answers.lock().unwrap().is_empty());
    assert_eq!(s.api.sent().len(), 1);
    s.api
        .updates
        .lock()
        .unwrap()
        .push(reply(OWNER, "private", Some(55), "to nothing"));
    s.t.poll_round(0);
    assert!(s.view.answers.lock().unwrap().is_empty());
    assert!(s.api.sent().last().unwrap()["text"]
        .as_str()
        .unwrap()
        .starts_with("Reply to a question"));
}

#[test]
fn a_refused_token_stops_the_bridge_until_the_settings_change() {
    let s = setup("refused");
    ask(&s.view.qs, "lead", "Which port?");
    *s.api.status.lock().unwrap() = 401;
    assert!(!s.t.send_round());
    assert_eq!(s.t.settings().state, TelegramState::TokenRefused as i32);
    let calls = s.api.calls.lock().unwrap().len();
    s.t.send_round();
    s.t.poll_round(0);
    assert_eq!(s.api.calls.lock().unwrap().len(), calls);
    *s.api.status.lock().unwrap() = 0;
    s.t.set(&on(TOKEN_A)).unwrap();
    assert!(s.t.send_round());
    assert_eq!(s.t.settings().state, TelegramState::Working as i32);
}

#[test]
fn off_sends_nothing() {
    let s = setup("off");
    s.t.set(&v1::TelegramSettingsSet {
        enabled: false,
        ..on("")
    })
    .unwrap();
    ask(&s.view.qs, "lead", "Which port?");
    s.t.send_round();
    s.t.poll_round(0);
    assert!(s.api.calls.lock().unwrap().is_empty());
    assert_eq!(s.t.settings().state, TelegramState::Off as i32);
}
