//! ADR-0193 (fork): this machine's Telegram bridge for its leaders' questions to the owner.
//!
//! The owner gives the machine a bot of its own (its token in the node's secret store as [`TOKEN`]) and their own Telegram user id. The
//! node then sends every open `ask_person` question of an agent that leads its project to the owner's private chat with the bot, and a
//! reply to such a message from that user answers the question, as the window's answer does. Nothing here needs the hub. The token is
//! never logged, never put in an event and never sent back to a window: only whether one is set and its last four characters.
//!
//! Two threads: one sends (new questions, and a note on those closed elsewhere), waking every [`SEND_EVERY`]; one long-polls
//! `getUpdates` ([`POLL_SECONDS`]). Both sleep while the bridge is off. A refused token (401) stops the bridge until the settings change;
//! an unreachable Telegram is retried with a backoff of up to [`MAX_BACKOFF`].

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use agora_i18n::{Arg, Catalog};
use agora_protocol::v1::{self, TelegramState};
use agora_protocol::{Error, ErrorCode};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::credentials::{Secret, SecretStore};
use crate::person_questions::{Question, Questions, State};

/// The bot token's name in the node's secret store (`agora node secret set TELEGRAM_BOT_TOKEN` sets it too).
pub const TOKEN: &str = "TELEGRAM_BOT_TOKEN";
/// The capability a node that runs the bridge offers.
pub const CAPABILITY: &str = agora_protocol::handshake::TELEGRAM_V1;
const FILE: &str = "telegram.json";
const API: &str = "https://api.telegram.org";
const POLL_SECONDS: u64 = 50;
const SEND_EVERY: Duration = Duration::from_secs(2);
const MAX_BACKOFF: Duration = Duration::from_secs(5 * 60);
/// Telegram takes at most 4096 characters; kept a little under for the cut mark.
const MAX_TEXT: usize = 4000;
/// Messages for questions are kept at most this many (the oldest closed ones go first).
const MAX_SENT: usize = 500;

/// One message the bot sent for a question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Sent {
    question: String,
    agent: String,
    message: i64,
}

/// ADR-0194 (fork): one message the bot sent for a card that waits on the owner (`since_ms` tells one wait from the next).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct DeskSent {
    task: String,
    since_ms: u64,
    message: i64,
    /// The message that asked for the reason of a rejection, when the owner pressed Reject.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ask: Option<i64>,
}

/// ADR-0194 (fork): a card of the node's own board that waits on the owner, as the bridge sends it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Waiting {
    pub task: String,
    pub project: String,
    pub title: String,
    pub agent: String,
    pub approval: bool,
    pub reason: String,
    pub summary: String,
    pub since_ms: u64,
    pub held_for_ms: u64,
    /// Items as `(text, done, reviewer, leader)`.
    pub checklist: Vec<(String, bool, bool, bool)>,
}

/// What `telegram.json` keeps. Never the token.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Saved {
    #[serde(default)]
    enabled: bool,
    #[serde(default)]
    owner_user_id: i64,
    #[serde(default)]
    language: String,
    /// The next `getUpdates` offset.
    #[serde(default)]
    offset: i64,
    #[serde(default)]
    sent: Vec<Sent>,
    /// ADR-0194 (fork).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    desk: Vec<DeskSent>,
}

/// Telegram did not answer (no connection, a timeout, a body that could not be read).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unreachable;

/// One call to the Bot API: the HTTP status and, for a 2xx, the `result`.
pub trait Api: Send + Sync {
    fn call(
        &self,
        token: &str,
        method: &str,
        body: &Value,
        wait: Duration,
    ) -> Result<(u16, Value), Unreachable>;
}

/// The real Bot API over HTTPS with the system's root certificates, no proxy, no redirect. The client is made once, at the first call.
#[derive(Default)]
pub struct Https(std::sync::OnceLock<ureq::Agent>);

impl Https {
    fn agent(&self) -> &ureq::Agent {
        self.0.get_or_init(|| {
            use ureq::tls::{Certificate, RootCerts, TlsConfig};
            let roots: RootCerts = rustls_native_certs::load_native_certs()
                .certs
                .iter()
                .map(|cert| Certificate::from_der(cert.as_ref()).to_owned())
                .into();
            let tls = TlsConfig::builder()
                .root_certs(roots)
                .unversioned_rustls_crypto_provider(Arc::new(
                    rustls::crypto::ring::default_provider(),
                ))
                .build();
            ureq::Agent::config_builder()
                .tls_config(tls)
                .https_only(true)
                .proxy(None)
                .max_redirects(0)
                .http_status_as_error(false)
                .build()
                .into()
        })
    }
}

impl Api for Https {
    fn call(
        &self,
        token: &str,
        method: &str,
        body: &Value,
        wait: Duration,
    ) -> Result<(u16, Value), Unreachable> {
        // The token is in the path: an error is never formatted, so it never reaches a log.
        let url = format!("{API}/bot{token}/{method}");
        let mut response = self
            .agent()
            .post(url.as_str())
            .config()
            .timeout_global(Some(wait))
            .build()
            .header("Content-Type", "application/json")
            .send(body.to_string())
            .map_err(|_| Unreachable)?;
        let status = response.status().as_u16();
        let bytes = response
            .body_mut()
            .with_config()
            .limit(1024 * 1024)
            .read_to_vec()
            .map_err(|_| Unreachable)?;
        let value: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        Ok((status, value.get("result").cloned().unwrap_or(Value::Null)))
    }
}

/// What the bridge reads of the node: its questions, which agent leads its project, and how a person's message reaches an agent.
pub trait Node: Send + Sync {
    fn questions(&self) -> Option<Arc<Questions>>;
    /// Whether `agent` (registered with `project`) is its project's bound leader on this node.
    fn leads(&self, agent: &str) -> bool;
    fn label(&self, agent: &str) -> String;
    /// Hands the owner's answer to `agent` as a person's message `q-N: …`, which answers the question and wakes the agent.
    fn answer(&self, person: &str, agent: &str, body: &str) -> Result<(), Error>;
    /// Whether the node stopped: the bridge's threads end.
    fn gone(&self) -> bool {
        false
    }
    /// ADR-0194 (fork): the cards of the node's own board that wait on the owner.
    fn waiting(&self) -> Vec<Waiting> {
        Vec::new()
    }
    /// ADR-0194 (fork): the owner approves or rejects a waiting card, or writes on it (`decide` None).
    fn desk(&self, _task: &str, _decide: Option<bool>, _text: &str) -> Result<(), Error> {
        Err(Error::new(ErrorCode::TaskNotFound))
    }
}

struct Inner {
    saved: Saved,
    state: TelegramState,
    /// Set by a change of the settings: the loops pick the new ones up at once.
    generation: u64,
}

pub struct Telegram {
    file: Option<PathBuf>,
    secrets: Option<SecretStore>,
    node_id: String,
    inner: Mutex<Inner>,
    wake: Condvar,
    api: Arc<dyn Api>,
    node: Arc<dyn Node>,
    stop: Arc<AtomicBool>,
}

fn invalid(field: &str) -> Error {
    Error::new(ErrorCode::ProtocolInvalidMessage).with("field", field)
}

/// A bot token's shape: `<digits>:<at least 30 of A-Z a-z 0-9 _ ->`.
pub fn token_ok(t: &str) -> bool {
    let Some((id, rest)) = t.split_once(':') else {
        return false;
    };
    !id.is_empty()
        && id.len() <= 20
        && id.bytes().all(|b| b.is_ascii_digit())
        && (30..=100).contains(&rest.len())
        && rest
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// The lowercase hex SHA-256 the owner's device signs as a `TelegramSettingsSet`'s kind (ADR-0193 decision 3).
pub fn set_digest(s: &v1::TelegramSettingsSet) -> String {
    let token = if s.bot_token.is_empty() {
        String::new()
    } else {
        hex(ring::digest::digest(&ring::digest::SHA256, s.bot_token.as_bytes()).as_ref())
    };
    let data = crate::directory::signed_list(&[
        if s.enabled { "1" } else { "0" }.to_string(),
        s.owner_user_id.to_string(),
        s.language.clone(),
        token,
    ]);
    hex(ring::digest::digest(&ring::digest::SHA256, data.as_bytes()).as_ref())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// `text` cut to at most [`MAX_TEXT`] characters.
fn cut(text: &str) -> String {
    if text.chars().count() <= MAX_TEXT {
        return text.to_string();
    }
    let mut out: String = text.chars().take(MAX_TEXT - 1).collect();
    out.push('…');
    out
}

impl Telegram {
    pub fn new(
        data_dir: Option<&Path>,
        node_id: &str,
        api: Arc<dyn Api>,
        node: Arc<dyn Node>,
        stop: Arc<AtomicBool>,
    ) -> Self {
        let file = data_dir.map(|d| d.join(FILE));
        let saved = file
            .as_ref()
            .and_then(|f| std::fs::read(f).ok())
            .and_then(|b| serde_json::from_slice::<Saved>(&b).ok())
            .unwrap_or_default();
        Self {
            file,
            secrets: data_dir.map(SecretStore::in_data),
            node_id: node_id.to_string(),
            inner: Mutex::new(Inner {
                saved,
                state: TelegramState::Off,
                generation: 0,
            }),
            wake: Condvar::new(),
            api,
            node,
            stop,
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn token(&self) -> Option<Secret> {
        self.secrets.as_ref().and_then(|s| s.get(TOKEN))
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

    /// The settings with the token reduced to whether one is set and its last four characters.
    pub fn settings(&self) -> v1::TelegramSettings {
        let token = self.token();
        let i = self.lock();
        let state = self.state_of(&i, token.is_some());
        v1::TelegramSettings {
            enabled: i.saved.enabled,
            token_set: token.is_some(),
            token_hint: token
                .map(|t| {
                    let c: Vec<char> = t.expose().chars().collect();
                    c[c.len().saturating_sub(4)..].iter().collect()
                })
                .unwrap_or_default(),
            owner_user_id: i.saved.owner_user_id,
            state: state as i32,
            language: i.saved.language.clone(),
        }
    }

    fn state_of(&self, i: &Inner, token: bool) -> TelegramState {
        if !i.saved.enabled {
            TelegramState::Off
        } else if !token || i.saved.owner_user_id <= 0 {
            TelegramState::NotSet
        } else if i.state == TelegramState::Off || i.state == TelegramState::NotSet {
            TelegramState::Working
        } else {
            i.state
        }
    }

    /// Takes new settings (already checked as the owner's): an empty token keeps the saved one.
    pub fn set(&self, s: &v1::TelegramSettingsSet) -> Result<v1::TelegramSettings, Error> {
        if s.owner_user_id < 0 || (s.enabled && s.owner_user_id == 0) {
            return Err(invalid("owner_user_id"));
        }
        if !s.language.is_empty()
            && !agora_i18n::catalog::SUPPORTED_LOCALES.contains(&s.language.as_str())
        {
            return Err(invalid("language"));
        }
        if !s.bot_token.is_empty() {
            if !token_ok(&s.bot_token) {
                return Err(invalid("bot_token"));
            }
            let store = self.secrets.as_ref().ok_or_else(|| invalid("bot_token"))?;
            let secret = Secret::new(&s.bot_token).map_err(|_| invalid("bot_token"))?;
            store
                .set(TOKEN, &secret)
                .map_err(|_| Error::new(ErrorCode::Internal).with("field", "bot_token"))?;
        }
        {
            let mut i = self.lock();
            let changed_bot = !s.bot_token.is_empty() || i.saved.owner_user_id != s.owner_user_id;
            i.saved.enabled = s.enabled;
            i.saved.owner_user_id = s.owner_user_id;
            i.saved.language = s.language.clone();
            if changed_bot {
                // Another bot or another chat: the old messages mean nothing there.
                i.saved.offset = 0;
                i.saved.sent.clear();
            }
            i.state = TelegramState::Working;
            i.generation += 1;
            let saved = i.saved.clone();
            drop(i);
            self.save(&saved);
        }
        self.wake.notify_all();
        crate::log_line!("telegram: settings changed (enabled {})", s.enabled);
        Ok(self.settings())
    }

    fn catalog(&self) -> Catalog {
        let lang = self.lock().saved.language.clone();
        if lang.is_empty() {
            Catalog::for_locale(&agora_i18n::catalog::locale_from_env())
        } else {
            Catalog::for_locale(&lang)
        }
    }

    fn say(&self, catalog: &Catalog, id: &str, args: &[(&str, Arg)]) -> String {
        catalog.render(id, args).unwrap_or_default()
    }

    /// Sends one test message; the settings with the state it left.
    pub fn test(&self) -> Result<v1::TelegramSettings, Error> {
        let (token, user) = self.ready().ok_or_else(|| invalid("bot_token"))?;
        let c = self.catalog();
        let text = self.say(
            &c,
            "telegram-test",
            &[("machine", self.node_id.as_str().into())],
        );
        let _ = self.send(&token, user, &text, None);
        Ok(self.settings())
    }

    /// The token and the owner's id when the bridge is on and set up.
    fn ready(&self) -> Option<(Secret, i64)> {
        let i = self.lock();
        if !i.saved.enabled || i.saved.owner_user_id <= 0 || i.state == TelegramState::TokenRefused
        {
            return None;
        }
        let user = i.saved.owner_user_id;
        drop(i);
        self.token().map(|t| (t, user))
    }

    /// One `sendMessage`; the new message's id. Sets the state from the answer.
    fn send(&self, token: &Secret, chat: i64, text: &str, reply_to: Option<i64>) -> Option<i64> {
        self.send_with(token, chat, text, reply_to, None)
    }

    /// [`Self::send`] with inline buttons.
    fn send_with(
        &self,
        token: &Secret,
        chat: i64,
        text: &str,
        reply_to: Option<i64>,
        buttons: Option<Value>,
    ) -> Option<i64> {
        let mut body = json!({
            "chat_id": chat,
            "text": cut(text),
            "link_preview_options": {"is_disabled": true},
        });
        if let Some(m) = reply_to {
            body["reply_parameters"] =
                json!({"message_id": m, "allow_sending_without_reply": true});
        }
        if let Some(b) = buttons {
            body["reply_markup"] = json!({"inline_keyboard": b});
        }
        let answer = self.api.call(
            token.expose(),
            "sendMessage",
            &body,
            Duration::from_secs(10),
        );
        self.after(&answer);
        match answer {
            Ok((200..=299, v)) => v.get("message_id").and_then(Value::as_i64),
            _ => None,
        }
    }

    fn after(&self, answer: &Result<(u16, Value), Unreachable>) {
        let mut i = self.lock();
        i.state = match answer {
            Ok((200..=299, _)) => TelegramState::Working,
            Ok((401, _)) => {
                crate::log_line!(
                    "telegram: the bot token was refused; the bridge waits for new settings"
                );
                TelegramState::TokenRefused
            }
            _ => TelegramState::Unreachable,
        };
    }

    /// One sending round: each open leader's question not sent yet goes out; each sent one closed since gets its note. Returns
    /// whether every call went through.
    pub fn send_round(&self) -> bool {
        let Some((token, user)) = self.ready() else {
            return true;
        };
        let Some(qs) = self.node.questions() else {
            return true;
        };
        let c = self.catalog();
        let open = qs.open_all();
        let sent: Vec<Sent> = self.lock().saved.sent.clone();
        let mut ok = true;
        for q in &open {
            if sent
                .iter()
                .any(|s| s.question == q.id && s.agent == q.agent)
                || !self.node.leads(&q.agent)
            {
                continue;
            }
            let text = self.question_text(&c, q);
            match self.send(&token, user, &text, None) {
                Some(message) => self.keep(Sent {
                    question: q.id.clone(),
                    agent: q.agent.clone(),
                    message,
                }),
                None => {
                    ok = false;
                    break;
                }
            }
        }
        // Questions closed elsewhere: one note to their message, then they are forgotten here.
        for s in sent {
            if open
                .iter()
                .any(|q| q.id == s.question && q.agent == s.agent)
            {
                continue;
            }
            let state = qs
                .of(&s.agent, None)
                .into_iter()
                .find(|q| q.id == s.question)
                .map(|q| (q.state, q.answered_by));
            let note = match state {
                Some((State::Answered, by)) if by.starts_with("person:telegram-") => None,
                Some((State::Answered, _)) => Some("telegram-answered-elsewhere"),
                Some((State::Withdrawn, _)) => Some("telegram-withdrawn"),
                _ => None,
            };
            if let Some(id) = note {
                if self
                    .send(&token, user, &self.say(&c, id, &[]), Some(s.message))
                    .is_none()
                {
                    ok = false;
                    break;
                }
            }
            self.forget(&s);
        }
        ok
    }

    /// ADR-0194 (fork): one round for the cards that wait on the owner: each new wait goes out with Approve and Reject; a wait that
    /// ended elsewhere is forgotten. Returns whether every call went through.
    pub fn desk_round(&self) -> bool {
        let Some((token, user)) = self.ready() else {
            return true;
        };
        let c = self.catalog();
        let waiting = self.node.waiting();
        let sent: Vec<DeskSent> = self.lock().saved.desk.clone();
        let mut ok = true;
        for w in &waiting {
            if sent
                .iter()
                .any(|s| s.task == w.task && s.since_ms == w.since_ms)
            {
                continue;
            }
            let text = self.desk_text(&c, w);
            let buttons = json!([[
                {"text": self.say(&c, "telegram-desk-approve", &[]), "callback_data": format!("a:{}", w.task)},
                {"text": self.say(&c, "telegram-desk-reject", &[]), "callback_data": format!("r:{}", w.task)},
            ]]);
            match self.send_with(&token, user, &text, None, Some(buttons)) {
                Some(message) => {
                    let mut i = self.lock();
                    i.saved.desk.retain(|s| s.task != w.task);
                    i.saved.desk.push(DeskSent {
                        task: w.task.clone(),
                        since_ms: w.since_ms,
                        message,
                        ask: None,
                    });
                    let over = i.saved.desk.len().saturating_sub(MAX_SENT);
                    i.saved.desk.drain(..over);
                    let saved = i.saved.clone();
                    drop(i);
                    self.save(&saved);
                }
                None => {
                    ok = false;
                    break;
                }
            }
        }
        let gone: Vec<DeskSent> = sent
            .into_iter()
            .filter(|s| {
                !waiting
                    .iter()
                    .any(|w| w.task == s.task && w.since_ms == s.since_ms)
            })
            .collect();
        if !gone.is_empty() {
            let mut i = self.lock();
            i.saved.desk.retain(|s| !gone.contains(s));
            let saved = i.saved.clone();
            drop(i);
            self.save(&saved);
        }
        ok
    }

    fn desk_text(&self, c: &Catalog, w: &Waiting) -> String {
        let label = self.node.label(&w.agent);
        let agent = if label.is_empty() {
            w.agent.clone()
        } else {
            format!("{label} ({})", w.agent)
        };
        let minutes = i64::try_from(w.held_for_ms / 60_000).unwrap_or(i64::MAX);
        let mut text = self.say(
            c,
            if w.approval {
                "telegram-desk-head-approval"
            } else {
                "telegram-desk-head-person"
            },
            &[
                ("machine", self.node_id.as_str().into()),
                ("project", w.project.as_str().into()),
                ("agent", agent.as_str().into()),
            ],
        );
        text.push_str(&format!("\n{} · {}\n", w.task, w.title));
        text.push_str(&self.say(c, "telegram-desk-time", &[("minutes", minutes.into())]));
        let body = if w.approval { &w.summary } else { &w.reason };
        if !body.is_empty() {
            text.push_str("\n\n");
            text.push_str(body);
        }
        if !w.checklist.is_empty() {
            text.push_str("\n\n");
            text.push_str(&self.say(c, "telegram-desk-checklist", &[]));
            for (n, (item, done, reviewer, leader)) in w.checklist.iter().enumerate() {
                let m = |b: &bool| if *b { "✓" } else { "·" };
                text.push_str(&format!(
                    "\n{}. [{} {} {}] {item}",
                    n + 1,
                    m(done),
                    m(reviewer),
                    m(leader)
                ));
            }
        }
        let foot = self.say(c, "telegram-desk-foot", &[]);
        let room = MAX_TEXT.saturating_sub(foot.chars().count() + 2);
        let mut text = if text.chars().count() > room {
            let mut t: String = text.chars().take(room.saturating_sub(1)).collect();
            t.push('…');
            t
        } else {
            text
        };
        text.push_str("\n\n");
        text.push_str(&foot);
        text
    }

    /// ADR-0194 (fork): a press of Approve or Reject under a card's message, from the owner only.
    fn on_callback(&self, token: &Secret, user: i64, q: &Value) {
        let Some(id) = q.get("id").and_then(Value::as_str) else {
            return;
        };
        let from = q.pointer("/from/id").and_then(Value::as_i64);
        let _ = self.api.call(
            token.expose(),
            "answerCallbackQuery",
            &json!({"callback_query_id": id}),
            Duration::from_secs(10),
        );
        if from != Some(user) {
            return;
        }
        let data = q.get("data").and_then(Value::as_str).unwrap_or("");
        let message = q.pointer("/message/message_id").and_then(Value::as_i64);
        let c = self.catalog();
        let Some(sent) = message.and_then(|m| {
            self.lock()
                .saved
                .desk
                .iter()
                .find(|s| s.message == m)
                .cloned()
        }) else {
            let _ = self.send(
                token,
                user,
                &self.say(&c, "telegram-desk-gone", &[]),
                message,
            );
            return;
        };
        match data.split_once(':') {
            Some(("a", task)) if task == sent.task => {
                self.desk_answer(token, user, &sent, Some(true), "", sent.message)
            }
            Some(("r", task)) if task == sent.task => {
                if let Some(ask) = self.send(
                    token,
                    user,
                    &self.say(&c, "telegram-desk-ask-reason", &[]),
                    Some(sent.message),
                ) {
                    let mut i = self.lock();
                    if let Some(s) = i.saved.desk.iter_mut().find(|s| s.message == sent.message) {
                        s.ask = Some(ask);
                    }
                    let saved = i.saved.clone();
                    drop(i);
                    self.save(&saved);
                }
            }
            _ => {}
        }
    }

    /// Hands the owner's word on a card to the node and says how it went, under `reply_to`.
    fn desk_answer(
        &self,
        token: &Secret,
        user: i64,
        sent: &DeskSent,
        decide: Option<bool>,
        text: &str,
        reply_to: i64,
    ) {
        let c = self.catalog();
        let id = match self.node.desk(&sent.task, decide, text) {
            Ok(()) => match decide {
                Some(true) => "telegram-desk-approved",
                Some(false) => "telegram-desk-rejected",
                None => "telegram-desk-noted",
            },
            Err(e) => {
                crate::log_line!("telegram: {} not decided ({})", sent.task, e.code.as_str());
                "telegram-desk-gone"
            }
        };
        let _ = self.send(token, user, &self.say(&c, id, &[]), Some(reply_to));
    }

    /// ADR-0194 (fork): a reply from the owner to a card's message (or to the question for a rejection's reason): `onay`/`approve`
    /// approves, `red`/`reject` rejects with the rest as the reason, the reason message rejects, anything else is a note on the card.
    /// Whether the message was one.
    fn on_desk_reply(&self, token: &Secret, user: i64, to: i64, own: i64, text: &str) -> bool {
        let Some(sent) = self
            .lock()
            .saved
            .desk
            .iter()
            .find(|s| s.message == to || s.ask == Some(to))
            .cloned()
        else {
            return false;
        };
        if text.is_empty() {
            return true;
        }
        if sent.ask == Some(to) {
            self.desk_answer(token, user, &sent, Some(false), text, own);
            return true;
        }
        let lower = text.to_lowercase();
        let word = lower
            .split(|c: char| !c.is_alphanumeric())
            .next()
            .unwrap_or("");
        let rest = |n: usize| {
            text.get(n..)
                .unwrap_or("")
                .trim_start_matches([':', ' ', ',', '-'])
                .trim()
        };
        match word {
            "onay" | "onayla" | "approve" | "ok" | "tamam" => {
                self.desk_answer(token, user, &sent, Some(true), rest(word.len()), own)
            }
            "red" | "reddet" | "reject" => {
                self.desk_answer(token, user, &sent, Some(false), rest(word.len()), own)
            }
            _ => self.desk_answer(token, user, &sent, None, text, own),
        }
        true
    }

    fn question_text(&self, c: &Catalog, q: &Question) -> String {
        let label = self.node.label(&q.agent);
        let agent = if label.is_empty() {
            q.agent.clone()
        } else {
            format!("{label} ({})", q.agent)
        };
        let mut text = self.say(
            c,
            "telegram-question-head",
            &[
                ("machine", self.node_id.as_str().into()),
                ("project", q.project.as_str().into()),
                ("agent", agent.as_str().into()),
            ],
        );
        if !q.task.is_empty() {
            text.push('\n');
            text.push_str(&self.say(
                c,
                "telegram-question-task",
                &[("task", q.task.as_str().into())],
            ));
        }
        text.push_str("\n\n");
        text.push_str(&q.question);
        if !q.reason.is_empty() {
            text.push_str("\n\n");
            text.push_str(&self.say(
                c,
                "telegram-question-reason",
                &[("reason", q.reason.as_str().into())],
            ));
        }
        let foot = self.say(c, "telegram-question-foot", &[]);
        // The foot is the part the owner must see: the question is cut, never the foot.
        let room = MAX_TEXT.saturating_sub(foot.chars().count() + 2);
        let mut text = if text.chars().count() > room {
            let mut t: String = text.chars().take(room.saturating_sub(1)).collect();
            t.push('…');
            t
        } else {
            text
        };
        text.push_str("\n\n");
        text.push_str(&foot);
        text
    }

    fn keep(&self, s: Sent) {
        let mut i = self.lock();
        i.saved.sent.push(s);
        let over = i.saved.sent.len().saturating_sub(MAX_SENT);
        i.saved.sent.drain(..over);
        let saved = i.saved.clone();
        drop(i);
        self.save(&saved);
    }

    fn forget(&self, s: &Sent) {
        let mut i = self.lock();
        i.saved.sent.retain(|x| x != s);
        let saved = i.saved.clone();
        drop(i);
        self.save(&saved);
    }

    /// One `getUpdates` and what it brought. Returns whether the call went through.
    pub fn poll_round(&self, wait: u64) -> bool {
        let Some((token, user)) = self.ready() else {
            return true;
        };
        let offset = self.lock().saved.offset;
        let body = json!({"offset": offset, "timeout": wait, "allowed_updates": ["message", "callback_query"]});
        let answer = self.api.call(
            token.expose(),
            "getUpdates",
            &body,
            Duration::from_secs(wait + 15),
        );
        self.after(&answer);
        let Ok((200..=299, Value::Array(updates))) = answer else {
            return false;
        };
        for u in &updates {
            let Some(id) = u.get("update_id").and_then(Value::as_i64) else {
                continue;
            };
            {
                let mut i = self.lock();
                i.saved.offset = i.saved.offset.max(id + 1);
            }
            if let Some(m) = u.get("message") {
                self.on_message(&token, user, m);
            }
            if let Some(q) = u.get("callback_query") {
                self.on_callback(&token, user, q);
            }
        }
        if !updates.is_empty() {
            let saved = self.lock().saved.clone();
            self.save(&saved);
        }
        true
    }

    /// One message to the bot: a reply from the owner to an open question's message answers it; anything else from the owner gets the
    /// hint; anything from anyone else is ignored.
    fn on_message(&self, token: &Secret, user: i64, m: &Value) {
        let from = m.pointer("/from/id").and_then(Value::as_i64);
        let chat = m.pointer("/chat/id").and_then(Value::as_i64);
        let private = m.pointer("/chat/type").and_then(Value::as_str) == Some("private");
        if from != Some(user) || chat != Some(user) || !private {
            return;
        }
        let Some(own) = m.get("message_id").and_then(Value::as_i64) else {
            return;
        };
        let c = self.catalog();
        let text = m.get("text").and_then(Value::as_str).unwrap_or("").trim();
        let to = m
            .pointer("/reply_to_message/message_id")
            .and_then(Value::as_i64);
        if let Some(to) = to {
            if self.on_desk_reply(token, user, to, own, text) {
                return;
            }
        }
        let sent = to.and_then(|to| {
            self.lock()
                .saved
                .sent
                .iter()
                .find(|s| s.message == to)
                .cloned()
        });
        let open = sent.as_ref().is_some_and(|s| {
            self.node.questions().is_some_and(|qs| {
                qs.of(&s.agent, Some(State::Open))
                    .iter()
                    .any(|q| q.id == s.question)
            })
        });
        let (Some(s), true, false) = (sent, open, text.is_empty()) else {
            let _ = self.send(
                token,
                user,
                &self.say(&c, "telegram-not-a-reply", &[]),
                Some(own),
            );
            return;
        };
        let person = format!("person:telegram-{user}");
        match self
            .node
            .answer(&person, &s.agent, &format!("{}: {text}", s.question))
        {
            Ok(()) => {
                crate::log_line!("telegram: {} answered {}", s.agent, s.question);
                let label = self.node.label(&s.agent);
                let name = if label.is_empty() {
                    s.agent.clone()
                } else {
                    label
                };
                let _ = self.send(
                    token,
                    user,
                    &self.say(&c, "telegram-answered", &[("agent", name.as_str().into())]),
                    Some(own),
                );
                self.forget(&s);
            }
            Err(e) => {
                crate::log_line!(
                    "telegram: {} {} not answered ({})",
                    s.agent,
                    s.question,
                    e.code.as_str()
                );
                let _ = self.send(
                    token,
                    user,
                    &self.say(&c, "telegram-not-delivered", &[]),
                    Some(own),
                );
            }
        }
    }

    /// Waits up to `d`, or until the settings change or the node stops.
    fn sleep(&self, d: Duration) {
        let i = self.lock();
        let generation = i.generation;
        let _ = self.wake.wait_timeout_while(i, d, |i| {
            i.generation == generation && !self.stop.load(Ordering::Acquire)
        });
    }

    fn idle(&self) -> bool {
        self.ready().is_none()
    }

    /// Starts the two threads.
    pub fn start(self: &Arc<Self>) {
        let me = Arc::clone(self);
        let _ = std::thread::Builder::new()
            .name("telegram-send".into())
            .spawn(move || me.run(|t| t.send_round() && t.desk_round(), SEND_EVERY));
        let me = Arc::clone(self);
        let _ = std::thread::Builder::new()
            .name("telegram-poll".into())
            .spawn(move || me.run(|t| t.poll_round(POLL_SECONDS), Duration::ZERO));
    }

    fn run(&self, round: impl Fn(&Self) -> bool, every: Duration) {
        let mut backoff = Duration::from_secs(2);
        while !self.stop.load(Ordering::Acquire) && !self.node.gone() {
            if self.idle() {
                self.sleep(Duration::from_secs(5));
                continue;
            }
            if round(self) {
                backoff = Duration::from_secs(2);
                if !every.is_zero() {
                    self.sleep(every);
                }
            } else {
                self.sleep(backoff);
                backoff = (backoff * 2).min(MAX_BACKOFF);
            }
        }
    }
}

/// What the bridge reads of a running node. It holds the mesh weakly: a node that stops drops its mesh (and the sockets it serves)
/// at once, and the bridge's threads end with it.
pub struct NodeView {
    pub mesh: std::sync::Weak<crate::mesh_server::MeshServer>,
}

impl Node for NodeView {
    fn questions(&self) -> Option<Arc<Questions>> {
        self.mesh.upgrade()?.questions()
    }

    fn leads(&self, agent: &str) -> bool {
        let Some(mesh) = self.mesh.upgrade() else {
            return false;
        };
        let id = agora_core::AgentId::new(agent);
        let Some((node, leader)) = mesh
            .leaders_of(std::slice::from_ref(&id))
            .into_iter()
            .next()
            .flatten()
        else {
            return false;
        };
        // As the leader's check-in decides it: the bound leader is this agent, registered here under that node.
        leader == agent
            && mesh
                .mesh()
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .agent_info(&id)
                .is_some_and(|i| i.node == node)
    }

    fn label(&self, agent: &str) -> String {
        self.mesh
            .upgrade()
            .map(|m| m.agent_label(&agora_core::AgentId::new(agent)))
            .unwrap_or_default()
    }

    fn answer(&self, person: &str, agent: &str, body: &str) -> Result<(), Error> {
        let mesh = self
            .mesh
            .upgrade()
            .ok_or_else(|| Error::new(ErrorCode::Internal).with("field", "mesh"))?;
        mesh.deliver_person_here(
            person,
            "Telegram",
            &agora_core::AgentId::new(agent),
            body,
            "",
        )
    }

    fn gone(&self) -> bool {
        self.mesh.strong_count() == 0
    }

    fn waiting(&self) -> Vec<Waiting> {
        let Some(mesh) = self.mesh.upgrade() else {
            return Vec::new();
        };
        let Some(desk) = mesh.desk() else {
            return Vec::new();
        };
        let now = crate::grants::now_ms();
        desk.waiting()
            .into_iter()
            .filter_map(|(task, card)| {
                let w = card.wait?;
                Some(Waiting {
                    title: mesh.task_title(&task),
                    task,
                    project: card.project,
                    agent: w.agent,
                    approval: w.kind == crate::task_desk::WaitKind::Approval,
                    reason: w.reason,
                    summary: w.summary,
                    since_ms: w.since_ms,
                    held_for_ms: if card.clock.claimed_since_ms > 0 {
                        now.saturating_sub(card.clock.claimed_since_ms)
                    } else {
                        0
                    },
                    checklist: card
                        .checklist
                        .iter()
                        .map(|i| {
                            (
                                i.text.clone(),
                                i.done.is_some(),
                                i.reviewer.is_some(),
                                i.leader.is_some(),
                            )
                        })
                        .collect(),
                })
            })
            .collect()
    }

    fn desk(&self, task: &str, decide: Option<bool>, text: &str) -> Result<(), Error> {
        use agora_protocol::v1::task_desk_act::Act;
        let mesh = self
            .mesh
            .upgrade()
            .ok_or_else(|| Error::new(ErrorCode::Internal).with("field", "mesh"))?;
        let project = mesh
            .desk()
            .and_then(|d| d.card(task))
            .map(|c| c.project)
            .ok_or_else(|| Error::new(ErrorCode::TaskNotFound).with("task_id", task))?;
        let act = match decide {
            Some(approve) => Act::Decide(agora_protocol::v1::TaskDeskDecide {
                approve,
                reason: text.to_string(),
            }),
            None => Act::Note(text.to_string()),
        };
        mesh.desk_act(&project, task, &act, "telegram")
    }
}

#[cfg(test)]
#[path = "telegram_tests.rs"]
mod tests;
