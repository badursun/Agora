//! ADR-0154: a kind's earlier sessions in one folder, read from the files the tool keeps them in (the manifest's `[sessions]`), for the
//! start window's list and to check a picked session before it is started. Only the head of each file is read, newest file first, with
//! bounds on the files looked at, the bytes read and the time taken; a file that cannot be read or does not fit is left out.

use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use agora_adapters::manifest::{ReplySpec, SessionsSpec, SESSIONS_NAME_TAIL_BYTES};
use serde_json::Value;

/// The most sessions listed.
pub const MAX_LISTED: usize = 50;
/// The most files whose head is read for one list.
pub const MAX_READS: usize = 1000;
/// The most bytes read from the head of one file.
pub const HEAD_BYTES: u64 = 64 * 1024;
/// How long one list may take; what was found by then is the answer.
pub const MAX_TIME: Duration = Duration::from_secs(2);
/// The longest title, in characters (ADR-0154 decision 4, option (a)).
pub const TITLE_CHARS: usize = 80;

/// One earlier session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    pub id: String,
    /// From the line that names the session (`[sessions] time`), else 0.
    pub started_at_ms: u64,
    /// The file's modification time.
    pub updated_at_ms: u64,
    pub size_bytes: u64,
    /// Empty when the kind keeps no title or none was found in the head.
    pub title: String,
    /// ADR-0190 (fork): the name the person gave it in the tool (`[sessions] names`, `name_index`); empty when none. When set it is
    /// the title too.
    pub name: String,
    /// The file it was read from.
    pub path: PathBuf,
}

/// What to read: the kind's `[sessions]` and `[reply]`, and the glob with its folders filled in
/// ([`SessionsSpec::expanded_glob`]).
pub struct Source<'a> {
    pub spec: &'a SessionsSpec,
    pub reply: Option<&'a ReplySpec>,
    pub glob: &'a str,
}

fn at<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(v, |v, k| v.get(k))
}

fn millis(t: SystemTime) -> u64 {
    t.duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// The title as shown: control characters, hidden characters (direction overrides, zero-width spaces: F2456) and runs of white space
/// become one space, cut to [`TITLE_CHARS`] with an ellipsis.
pub fn clean_title(text: &str) -> String {
    let words: Vec<&str> = text
        .split(|c: char| c.is_whitespace() || c.is_control() || agora_core::text::is_hidden(c))
        .filter(|w| !w.is_empty())
        .collect();
    let joined = words.join(" ");
    if joined.chars().count() <= TITLE_CHARS {
        return joined;
    }
    let mut cut: String = joined.chars().take(TITLE_CHARS - 1).collect();
    cut.push('…');
    cut
}

/// Whether the folder a session names is `folder` (`canon` is `folder` resolved once, in each spelling it accepts). The session's folder
/// is compared as written and never looked up: it comes from the file, and a lookup of an automounted or network path could block past
/// [`MAX_TIME`].
///
/// t-2808: names compare as the machine compares them (`agora_platform::same_path_text`): on Windows without case, so a session that
/// recorded `d:\work` is listed for `D:\Work`.
fn same_folder(cwd: &str, folder: &Path, canon: &[PathBuf]) -> bool {
    let cwd = Path::new(cwd.trim_end_matches(['/', '\\']));
    !cwd.as_os_str().is_empty()
        && (agora_platform::same_path_text(cwd, folder)
            || canon.iter().any(|c| agora_platform::same_path_text(cwd, c)))
}

/// The session `file` holds when it ran in `folder`: its id, start time and, with `[sessions] title`, its title.
fn read_head(
    file: &Path,
    src: &Source,
    folder: &Path,
    canon: &[PathBuf],
) -> Option<(String, u64, String)> {
    // F2455: a link put in place of the file is refused, never followed out of the store, and a FIFO or device is never waited on.
    let f = agora_platform::open_read_no_follow(file).ok()?;
    if !f.metadata().ok()?.is_file() {
        return None;
    }
    let mut lines = BufReader::new(f.take(HEAD_BYTES));
    let mut named: Option<(String, u64)> = None;
    let mut title = String::new();
    let want_title = src.spec.title && src.reply.is_some();
    let mut line = String::new();
    loop {
        line.clear();
        match lines.read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        // A line cut by the head's end is not judged.
        if !line.ends_with('\n') {
            break;
        }
        let text = line.trim_end();
        if named.is_none() {
            let Ok(v) = serde_json::from_str::<Value>(text) else {
                continue;
            };
            let chosen = src.spec.select.as_ref().is_none_or(|sel| {
                at(&v, &sel.path).and_then(Value::as_str) == Some(sel.equals.as_str())
            });
            // Engine 36 `id_after`: the id is what follows the last separator (WrongStack records `<day>/sess_<id>`, resumes `sess_<id>`);
            // the command-line check below judges the result, never the whole.
            let id = at(&v, &src.spec.id).and_then(Value::as_str).map(|id| {
                match src.spec.id_after.as_deref() {
                    Some(sep) => id.rsplit_once(sep).map_or(id, |(_, tail)| tail),
                    None => id,
                }
            });
            let cwd = at(&v, &src.spec.cwd).and_then(Value::as_str);
            let (true, Some(id), Some(cwd)) = (chosen, id, cwd) else {
                continue;
            };
            if !same_folder(cwd, folder, canon) || !crate::session_files::argv_safe(id) {
                return None;
            }
            let started = (!src.spec.time.is_empty())
                .then(|| at(&v, &src.spec.time).and_then(Value::as_str))
                .flatten()
                .and_then(agora_adapters::usage::parse_rfc3339_ms)
                .unwrap_or(0);
            named = Some((id.to_string(), started));
            if !want_title {
                break;
            }
        }
        if want_title && title.is_empty() {
            if let Some(t) = src
                .reply
                .and_then(|r| agora_adapters::reply::person_text(text, r))
                .map(|t| clean_title(&t))
                .filter(|t| !t.is_empty())
            {
                if !src
                    .spec
                    .title_skip
                    .iter()
                    .any(|p| t.starts_with(p.as_str()))
                {
                    title = t;
                }
            }
            if !title.is_empty() && named.is_some() {
                break;
            }
        }
    }
    named.map(|(id, started)| (id, started, title))
}

/// The lines of `file`'s last [`SESSIONS_NAME_TAIL_BYTES`] (the first one, likely cut, dropped when the read starts mid-file).
fn tail_lines(file: &Path) -> Vec<String> {
    use std::io::{Seek, SeekFrom};
    let Ok(mut f) = agora_platform::open_read_no_follow(file) else {
        return Vec::new();
    };
    let Ok(len) = f.metadata().map(|m| if m.is_file() { m.len() } else { 0 }) else {
        return Vec::new();
    };
    let from = len.saturating_sub(SESSIONS_NAME_TAIL_BYTES);
    if len == 0 || f.seek(SeekFrom::Start(from)).is_err() {
        return Vec::new();
    }
    let mut bytes = Vec::new();
    if f.take(SESSIONS_NAME_TAIL_BYTES)
        .read_to_end(&mut bytes)
        .is_err()
    {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&bytes);
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    if from > 0 && !lines.is_empty() {
        lines.remove(0);
    }
    lines
}

/// The name `[sessions] names` finds in the session file's tail: the last matching line's, cleaned; `None` when there is none.
fn file_name_of(file: &Path, spec: &SessionsSpec) -> Option<String> {
    if spec.names.is_empty() {
        return None;
    }
    tail_lines(file).iter().rev().find_map(|line| {
        let v: Value = serde_json::from_str(line).ok()?;
        spec.names.iter().find_map(|n| {
            (at(&v, &n.select.path).and_then(Value::as_str) == Some(n.select.equals.as_str()))
                .then(|| at(&v, &n.path).and_then(Value::as_str))
                .flatten()
                .map(clean_title)
                .filter(|t| !t.is_empty())
        })
    })
}

/// The names `[sessions] name_index` gives, by session id (the last line for an id wins). Its file is in the folder the glob's
/// `{config_dir}` expanded to.
fn index_names(src: &Source) -> std::collections::HashMap<String, String> {
    let mut names = std::collections::HashMap::new();
    let Some(index) = &src.spec.name_index else {
        return names;
    };
    let (Some(rest), Some(file)) = (
        src.spec.glob.strip_prefix("{config_dir}"),
        index.file.strip_prefix("{config_dir}"),
    ) else {
        return names;
    };
    let Some(dir) = src.glob.strip_suffix(rest) else {
        return names;
    };
    for line in tail_lines(Path::new(&format!("{dir}{file}"))) {
        let Ok(v) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if let (Some(id), Some(name)) = (
            at(&v, &index.id).and_then(Value::as_str),
            at(&v, &index.name).and_then(Value::as_str).map(clean_title),
        ) {
            if !name.is_empty() {
                names.insert(id.to_owned(), name);
            }
        }
    }
    names
}

/// `ms` since the Unix epoch as RFC 3339 in UTC with milliseconds (`2026-12-16T10:00:00.000Z`).
pub fn rfc3339(ms: u64) -> String {
    let (secs, millis) = (ms / 1000, ms % 1000);
    let (days, rest) = (secs / 86_400, secs % 86_400);
    // Howard Hinnant's civil_from_days.
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{millis:03}Z",
        rest / 3600,
        rest / 60 % 60,
        rest % 60
    )
}

/// ADR-0190 (fork): the longest name a rename writes, in characters.
pub const MAX_NAME_CHARS: usize = TITLE_CHARS;

/// ADR-0190: whether `name` may be written as a session's name: not empty, at most [`MAX_NAME_CHARS`] characters, no control or hidden
/// character, no space at either end.
pub fn name_ok(name: &str) -> bool {
    !name.is_empty()
        && name.trim() == name
        && name.chars().count() <= MAX_NAME_CHARS
        && !name
            .chars()
            .any(|c| c.is_control() || agora_core::text::is_hidden(c))
}

/// `value` put at the dotted `path` of `into` (objects made on the way).
fn put(into: &mut Value, path: &str, value: Value) {
    let mut at = into;
    let mut keys = path.split('.').peekable();
    while let Some(k) = keys.next() {
        if !at.is_object() {
            *at = Value::Object(serde_json::Map::new());
        }
        let Some(map) = at.as_object_mut() else {
            return;
        };
        if keys.peek().is_none() {
            map.insert(k.to_owned(), value);
            return;
        }
        at = map
            .entry(k.to_owned())
            .or_insert_with(|| Value::Object(serde_json::Map::new()));
    }
}

/// ADR-0190 (fork): the line a rename appends and the file it goes to, by the kind's `[sessions] rename`: `name_index`'s file when
/// there is one, else the session's own `file` shaped as the first `names` record. `None` when the kind cannot rename.
pub fn rename_line(
    src: &Source,
    file: &Path,
    id: &str,
    name: &str,
    now_rfc3339: &str,
) -> Option<(PathBuf, String)> {
    let spec = src.spec;
    if !spec.rename || !name_ok(name) {
        return None;
    }
    let mut v = Value::Object(serde_json::Map::new());
    if let Some(index) = &spec.name_index {
        let rest = spec.glob.strip_prefix("{config_dir}")?;
        let dir = src.glob.strip_suffix(rest)?;
        let target = PathBuf::from(format!("{dir}{}", index.file.strip_prefix("{config_dir}")?));
        put(&mut v, &index.id, Value::from(id));
        put(&mut v, &index.name, Value::from(name));
        if let Some(t) = &index.time {
            put(&mut v, t, Value::from(now_rfc3339));
        }
        return Some((target, v.to_string()));
    }
    let record = spec.names.first()?;
    put(
        &mut v,
        &record.select.path,
        Value::from(record.select.equals.as_str()),
    );
    put(&mut v, &record.path, Value::from(name));
    put(&mut v, &spec.id, Value::from(id));
    Some((file.to_path_buf(), v.to_string()))
}

/// ADR-0190: appends `line` to `file` in one write; a link in its place is refused (as the reader refuses it), and so is a file that
/// does not end with a line break (the tool is writing it now). A file that is not there is made.
pub fn append_line(file: &Path, line: &str) -> std::io::Result<()> {
    use std::io::{Seek, SeekFrom, Write};
    let meta = match std::fs::symlink_metadata(file) {
        // A tool's index that is not there yet is made, never through a link.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let mut f = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(file)?;
            return f.write_all(format!("{line}\n").as_bytes());
        }
        other => other?,
    };
    if !meta.file_type().is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "not a file",
        ));
    }
    let mut f = std::fs::OpenOptions::new()
        .read(true)
        .append(true)
        .open(file)?;
    let len = f.metadata()?.len();
    if len > 0 {
        let mut last = [0u8; 1];
        f.seek(SeekFrom::Start(len - 1))?;
        f.read_exact(&mut last)?;
        if last[0] != b'\n' {
            return Err(std::io::Error::new(
                std::io::ErrorKind::WouldBlock,
                "line open",
            ));
        }
    }
    f.write_all(format!("{line}\n").as_bytes())
}

/// Entries read from one folder while expanding a glob, and files kept from one expansion (the newest).
const MAX_ENTRIES: usize = 5000;
const MAX_FILES: usize = 5000;

/// ADR-0179: only a complete negative lookup proves absence. Never read conversation text or use
/// the picker's head/file limits. On a timeout, unreadable directory or link, let the native tool try.
pub(crate) fn definitely_missing(glob: &str, session: &str) -> bool {
    let Some(root) = glob.strip_suffix("/*/*.jsonl") else {
        return false;
    };
    if root.contains('*')
        || session.is_empty()
        || !session
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        return false;
    }
    missing_in(
        Path::new(root),
        session,
        Instant::now() + MAX_TIME,
        MAX_ENTRIES,
    )
}

fn missing_in(root: &Path, session: &str, deadline: Instant, limit: usize) -> bool {
    let dirs = match std::fs::read_dir(root) {
        Ok(dirs) => dirs,
        Err(e) => return e.kind() == std::io::ErrorKind::NotFound,
    };
    let name = format!("{session}.jsonl");
    for (i, dir) in dirs.enumerate() {
        if i >= limit || Instant::now() >= deadline {
            return false;
        }
        let Ok(dir) = dir else { return false };
        let Ok(ty) = dir.file_type() else {
            return false;
        };
        if ty.is_symlink() {
            return false;
        }
        if ty.is_dir()
            && !std::fs::symlink_metadata(dir.path().join(&name))
                .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
        {
            return false;
        }
    }
    true
}

/// The files a glob matches (`*` within one path component). The fixed folder before the first `*` is taken as the owner set it up (it
/// may be a link, such as a tool folder kept elsewhere); below it, only real folders and regular files count, so a link in the store
/// never leads out of it (F2455). Unlike [`crate::usage_files::expand`], no link is followed there.
///
/// t-2808: under a verbatim Windows root (`\\?\C:\…`, a home or node path set in that form) the path's own parser keeps `/` inside a
/// name, so the glob's `/`-joined tail would be one name and match nothing; a name is therefore split on `/` too. A name read from a
/// path never holds `/` elsewhere, so this changes nothing there.
fn expand_no_follow(glob: &Path) -> Vec<PathBuf> {
    let comps: Vec<String> = glob
        .components()
        .flat_map(|c| match c {
            std::path::Component::Normal(name) => name
                .to_string_lossy()
                .split('/')
                .filter(|part| !part.is_empty())
                .map(str::to_string)
                .collect::<Vec<_>>(),
            other => vec![other.as_os_str().to_string_lossy().into_owned()],
        })
        .collect();
    let Some(first_wild) = comps.iter().position(|c| c.contains('*')) else {
        // No wildcard: the one file, if it is a regular file itself.
        return if std::fs::symlink_metadata(glob).is_ok_and(|m| m.file_type().is_file()) {
            vec![glob.to_path_buf()]
        } else {
            Vec::new()
        };
    };
    let root: PathBuf = comps[..first_wild].iter().collect();
    let mut level = vec![root];
    let last = comps.len() - 1;
    for (i, name) in comps.iter().enumerate().skip(first_wild) {
        let mut next = Vec::new();
        for base in &level {
            if !name.contains('*') {
                let p = base.join(name);
                let kind = std::fs::symlink_metadata(&p).map(|m| m.file_type());
                if kind.is_ok_and(|t| if i == last { t.is_file() } else { t.is_dir() }) {
                    next.push(p);
                }
                continue;
            }
            let Ok(rd) = std::fs::read_dir(base) else {
                continue;
            };
            for e in rd.flatten().take(MAX_ENTRIES) {
                // `file_type` does not follow a link: a link is neither a folder nor a file here.
                let Ok(t) = e.file_type() else { continue };
                let fits = if i == last { t.is_file() } else { t.is_dir() };
                if fits && wild(name, &e.file_name().to_string_lossy()) {
                    next.push(e.path());
                }
            }
        }
        if next.len() > MAX_FILES {
            // More than are followed: keep the most recently changed, where the sessions people come back to are.
            let mut timed: Vec<_> = next
                .into_iter()
                .map(|p| {
                    (
                        std::fs::symlink_metadata(&p)
                            .and_then(|m| m.modified())
                            .ok(),
                        p,
                    )
                })
                .collect();
            timed.sort_by_key(|(t, _)| std::cmp::Reverse(*t));
            next = timed.into_iter().take(MAX_FILES).map(|(_, p)| p).collect();
        }
        level = next;
    }
    level
}

/// `*` matches any run of characters (including none) within a name; nothing else is special.
fn wild(pattern: &str, name: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    let (Some(first), Some(last)) = (parts.first(), parts.last()) else {
        return false;
    };
    if parts.len() == 1 {
        return pattern == name;
    }
    if !name.starts_with(first) || !name.ends_with(last) || name.len() < first.len() + last.len() {
        return false;
    }
    let mut rest = &name[first.len()..name.len() - last.len()];
    for mid in &parts[1..parts.len() - 1] {
        match rest.find(mid) {
            Some(i) => rest = &rest[i + mid.len()..],
            None => return false,
        }
    }
    true
}

/// The files the glob matches, newest first, with their modification time and size.
fn files(glob: &str) -> Vec<(PathBuf, u64, u64)> {
    let mut found: Vec<(PathBuf, u64, u64)> = expand_no_follow(Path::new(glob))
        .into_iter()
        .filter_map(|p| {
            let m = std::fs::symlink_metadata(&p).ok()?;
            Some((p, m.modified().map(millis).unwrap_or(0), m.len()))
        })
        .collect();
    found.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    found
}

/// The kind's sessions in `folder`, newest first, at most [`MAX_LISTED`]. With `only`, the one session of that id (the check before a
/// picked session starts), looked for within the same bounds.
pub fn list(src: &Source, folder: &Path, only: Option<&str>) -> Vec<Listed> {
    list_until(src, folder, only, Instant::now() + MAX_TIME)
}

fn list_until(src: &Source, folder: &Path, only: Option<&str>, deadline: Instant) -> Vec<Listed> {
    // The trusted folder, resolved once and accepted in both spellings (t-2204): as `std::fs::canonicalize` gives it (on Windows the
    // verbatim `\\?\C:\…`) and plain (`C:\…`, how a session records its folder there). The session's own folder is never looked up.
    let canon: Vec<PathBuf> = match std::fs::canonicalize(folder) {
        Ok(raw) => {
            let plain = agora_platform::plain_spelling(raw.clone());
            if plain == raw {
                vec![raw]
            } else {
                vec![raw, plain]
            }
        }
        Err(_) => vec![folder.to_path_buf()],
    };
    let mut out: Vec<Listed> = Vec::new();
    let index = index_names(src);
    for (read, (path, updated, size)) in files(src.glob).into_iter().enumerate() {
        if read >= MAX_READS || out.len() >= MAX_LISTED || Instant::now() >= deadline {
            break;
        }
        let Some((id, started, mut title)) = read_head(&path, src, folder, &canon) else {
            continue;
        };
        // Fork (t-1797364488373029): the name the person gave the session in the tool wins over its first message.
        let name = file_name_of(&path, src.spec)
            .or_else(|| index.get(&id).cloned())
            .unwrap_or_default();
        if !name.is_empty() {
            title.clone_from(&name);
        }
        // One row per session: the newest file of it (they come newest first).
        if out.iter().any(|l| l.id == id) || only.is_some_and(|o| o != id) {
            continue;
        }
        out.push(Listed {
            id,
            started_at_ms: started,
            updated_at_ms: updated,
            size_bytes: size,
            title,
            name,
            path: path.clone(),
        });
        if only.is_some() {
            break;
        }
    }
    out
}

/// A file written to this recently by no agent of the node may be open in a terminal outside Agora (ADR-0154 decision 5).
pub const RECENT_MS: u64 = 120_000;

/// How an agent of the node holds a session (ADR-0154 decision 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Held {
    /// The agent runs it: a start of it is refused.
    Running,
    /// A restart interrupted the agent: its own Resume brings it back, and a new start of it is refused.
    Interrupted,
    /// An interrupted agent's process outlived the node and still runs it: a start of it is refused.
    StillRunning,
}

/// What a listed session is to the start window: held by one of the node's agents (and which), written to a moment ago by none of
/// them, or neither.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Open {
    None,
    Recent,
    Held(Held, String),
}

/// The open state of a session last written at `updated_at_ms`, from the node's agents that hold a session (`held`: session id to how
/// and which agent). A running holder wins over an interrupted one of the same session.
pub fn open_state(
    session: &str,
    updated_at_ms: u64,
    held: &std::collections::HashMap<String, (Held, String)>,
    now_ms: u64,
) -> Open {
    match held.get(session) {
        Some((how, agent)) => Open::Held(*how, agent.clone()),
        None if now_ms.saturating_sub(updated_at_ms) < RECENT_MS => Open::Recent,
        None => Open::None,
    }
}

/// Whether a picked session may be started: not one an agent of the node holds. An interrupted holder is brought back by its own Resume,
/// so one conversation never has two agents (that would run two processes on it once both are started).
pub fn may_start(open: &Open) -> bool {
    !matches!(open, Open::Held(..))
}

/// A [`Source`] that owns its parts, as the supervisor gives it for a kind and account.
#[derive(Debug, Clone)]
pub struct Owned {
    pub spec: SessionsSpec,
    pub reply: Option<ReplySpec>,
    pub glob: String,
    /// The account whose folder the glob is in (`None`: the agent's ordinary configuration).
    pub account: Option<String>,
}

impl Owned {
    pub fn source(&self) -> Source<'_> {
        Source {
            spec: &self.spec,
            reply: self.reply.as_ref(),
            glob: &self.glob,
        }
    }
}

/// The sessions the node's agents hold, from its running terminal agents `(agent, session)` and the ledger's interrupted entries
/// `(agent, session, its process still runs)`. A running holder wins over an interrupted one of the same session; an empty session
/// holds nothing.
pub fn held_by(
    running: impl IntoIterator<Item = (String, String)>,
    interrupted: impl IntoIterator<Item = (String, String, bool)>,
) -> std::collections::HashMap<String, (Held, String)> {
    let mut held = std::collections::HashMap::new();
    for (agent, session, still) in interrupted {
        if !session.is_empty() {
            let how = if still {
                Held::StillRunning
            } else {
                Held::Interrupted
            };
            held.insert(session, (how, agent));
        }
    }
    for (agent, session) in running {
        if !session.is_empty() {
            held.insert(session, (Held::Running, agent));
        }
    }
    held
}

/// The listed sessions as an `AgentSessionsResult` sends them, each with its open state at `now_ms`.
pub fn wire(
    listed: Vec<Listed>,
    held: &std::collections::HashMap<String, (Held, String)>,
    now_ms: u64,
) -> Vec<agora_protocol::v1::NativeSession> {
    use agora_protocol::v1::NativeSessionOpenState as S;
    listed
        .into_iter()
        .map(|l| {
            let (state, agent) = match open_state(&l.id, l.updated_at_ms, held, now_ms) {
                Open::None => (S::None, String::new()),
                Open::Recent => (S::Recent, String::new()),
                Open::Held(Held::Running, a) => (S::Running, a),
                Open::Held(Held::Interrupted, a) => (S::Interrupted, a),
                Open::Held(Held::StillRunning, a) => (S::StillRunning, a),
            };
            agora_protocol::v1::NativeSession {
                session_id: l.id,
                started_at_ms: l.started_at_ms,
                updated_at_ms: l.updated_at_ms,
                size_bytes: l.size_bytes,
                title: l.title,
                open_state: state as i32,
                open_agent_id: agent,
            }
        })
        .collect()
}

/// Why a picked session is not started (ADR-0154 decision 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PickRefused {
    /// The kind's own list for this folder (and account) does not have it now: `agent.session_not_found`.
    NotFound,
    /// An agent of the node holds it (this one): `agent.session_in_use`.
    InUse(String),
}

/// Checks a picked session at launch time: it must be in the kind's own list for `folder` now, and no agent of the node may hold it.
/// Never a fallback to a new session.
pub fn check_pick(
    src: &Source,
    folder: &Path,
    session: &str,
    held: &std::collections::HashMap<String, (Held, String)>,
    now_ms: u64,
) -> Result<Listed, PickRefused> {
    if !crate::session_files::argv_safe(session) {
        return Err(PickRefused::NotFound);
    }
    let found = list(src, folder, Some(session))
        .into_iter()
        .find(|l| l.id == session)
        .ok_or(PickRefused::NotFound)?;
    match open_state(session, found.updated_at_ms, held, now_ms) {
        Open::Held(_, agent) => Err(PickRefused::InUse(agent)),
        _ => Ok(found),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use agora_adapters::manifest::Manifest;

    const CLAUDE: &str = r#"kind = "k"
display_name = "K"
version = "1"
min_engine = 16
[process]
launch = ["k"]
[resume]
argv = ["k", "--resume", "{session_id}"]
[usage]
source = "file"
[usage.file]
glob = "{home}/.k/projects/*/*.jsonl"
format = "jsonl"
cwd = "cwd"
model = "m"
input = "i"
output = "o"
mode = "delta"
[reply]
select = { path = "userType", equals = "external" }
role = "message.role"
person = "user"
agent = "assistant"
parts = "message.content"
person_skip_flags = ["isMeta"]
[sessions]
glob = "{config_dir}/projects/*/*.jsonl"
config_dir = "{home}/.k"
id = "sessionId"
cwd = "cwd"
time = "timestamp"
title = true
title_skip = ["<"]
"#;

    /// A scratch folder removed when dropped.
    struct Tmp(PathBuf);
    impl Tmp {
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn tmp() -> Tmp {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        let p = std::env::temp_dir().join(format!(
            "agora-session-list-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&p).expect("mkdir");
        // Plain: a verbatim Windows path (`\\?\C:\…`) takes `/` as part of a name, so a glob built on it would match nothing.
        Tmp(agora_platform::canonicalize_plain(&p).expect("canon"))
    }

    #[test]
    fn resume_requires_complete_evidence_of_absence() {
        let root = tmp();
        let dir = root.path().join("project");
        std::fs::create_dir(&dir).unwrap();
        let glob = format!("{}/*/*.jsonl", root.path().display());
        assert!(definitely_missing(&glob, "abc-123"));
        assert!(!missing_in(
            root.path(),
            "abc-123",
            Instant::now() + MAX_TIME,
            0
        ));
        assert!(!missing_in(
            root.path(),
            "abc-123",
            Instant::now(),
            MAX_ENTRIES
        ));
        assert!(!definitely_missing(&glob, "../invalid"));
        std::fs::write(
            dir.join("abc-123.jsonl"),
            vec![b'x'; HEAD_BYTES as usize + 1],
        )
        .unwrap();
        assert!(!definitely_missing(&glob, "abc-123"));
    }

    fn manifest() -> Manifest {
        Manifest::parse(CLAUDE).expect("test manifest parses")
    }

    fn user(cwd: &str, id: &str, text: &str, meta: bool) -> String {
        serde_json::json!({
            "type": "user", "userType": "external", "cwd": cwd, "sessionId": id, "isMeta": meta,
            "timestamp": "2026-12-04T10:00:00.000Z", "message": {"role": "user", "content": text}
        })
        .to_string()
    }

    fn write(dir: &Path, name: &str, lines: &[String]) -> PathBuf {
        std::fs::create_dir_all(dir).expect("mkdir");
        let p = dir.join(name);
        std::fs::write(&p, lines.join("\n") + "\n").expect("write");
        p
    }

    fn touch(p: &Path, secs_ago: u64) {
        let t = SystemTime::now() - Duration::from_secs(secs_ago);
        std::fs::File::options()
            .write(true)
            .open(p)
            .and_then(|f| f.set_modified(t))
            .expect("set mtime");
    }

    /// ADR-0190 (fork): a rename appends the line the tool writes, to the session's file or to the tool's index, and the listing then
    /// reads it back as the name; a bad name, a kind without `rename`, and a file whose last line is still open are refused.
    #[test]
    fn a_rename_is_written_as_the_tool_writes_it_and_read_back() {
        let home = tmp();
        let work = tmp();
        let w = work.path().to_string_lossy().to_string();
        let proj = home.path().join(".k/projects/x");
        let a = "11111111-1111-4111-8111-111111111111";
        let file = write(&proj, "a.jsonl", &[user(&w, a, "first words", false)]);
        let names = "names = [{ select = { path = \"type\", equals = \"custom-title\" }, path = \"customTitle\" }]\n";
        let in_file =
            CLAUDE.replace("min_engine = 16", "min_engine = 41") + names + "rename = true\n";
        let m = Manifest::parse(&in_file).expect("rename parses");
        let spec = m.sessions.as_ref().expect("sessions");
        let glob = spec
            .expanded_glob(&home.path().to_string_lossy(), None)
            .expect("glob");
        let src = Source {
            spec,
            reply: m.reply.as_ref(),
            glob: &glob,
        };
        let (target, line) =
            rename_line(&src, &file, a, "Login fix", "2026-12-16T10:00:00.000Z").expect("line");
        assert_eq!(target, file);
        assert_eq!(
            serde_json::from_str::<Value>(&line).unwrap(),
            serde_json::json!({"type": "custom-title", "customTitle": "Login fix", "sessionId": a})
        );
        append_line(&target, &line).unwrap();
        assert_eq!(list(&src, work.path(), Some(a))[0].name, "Login fix");
        for bad in ["", " x", "a\u{7}b", &"x".repeat(81)] {
            assert!(rename_line(&src, &file, a, bad, "t").is_none(), "{bad:?}");
        }
        std::fs::write(&file, "{\"open\":").unwrap();
        assert!(
            append_line(&file, &line).is_err(),
            "a line the tool is writing"
        );
        let index = CLAUDE.replace("min_engine = 16", "min_engine = 41")
            + "name_index = { file = \"{config_dir}/index.jsonl\", id = \"id\", name = \"thread_name\", time = \"updated_at\" }\nrename = true\n";
        let m = Manifest::parse(&index).expect("index parses");
        let spec = m.sessions.as_ref().expect("sessions");
        let src = Source {
            spec,
            reply: m.reply.as_ref(),
            glob: &glob,
        };
        let (target, line) =
            rename_line(&src, &file, a, "Billing", "2026-12-16T10:00:00.000Z").expect("line");
        assert_eq!(target, home.path().join(".k/index.jsonl"));
        append_line(&target, &line).unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(std::fs::read_to_string(&target).unwrap().trim())
                .unwrap(),
            serde_json::json!({"id": a, "thread_name": "Billing", "updated_at": "2026-12-16T10:00:00.000Z"})
        );
        let plain = CLAUDE.replace("min_engine = 16", "min_engine = 41") + names;
        let m = Manifest::parse(&plain).expect("names only");
        let src = Source {
            spec: m.sessions.as_ref().expect("sessions"),
            reply: m.reply.as_ref(),
            glob: &glob,
        };
        assert!(
            rename_line(&src, &file, a, "x", "t").is_none(),
            "no rename in the manifest"
        );
        assert!(
            Manifest::parse(&(CLAUDE.to_string() + "rename = true\n")).is_err(),
            "rename needs engine 41 and names"
        );
        assert_eq!(rfc3339(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(rfc3339(1_797_364_488_373), "2026-12-15T19:54:48.373Z");
    }

    /// Fork (t-1797364488373029): the name a person gave a session in the tool, in its file (the last wins) or in the tool's index
    /// beside the sessions, replaces its first message as the title.
    #[test]
    fn a_session_the_person_named_is_listed_by_its_name() {
        let home = tmp();
        let work = tmp();
        let w = work.path().to_string_lossy().to_string();
        let proj = home.path().join(".k/projects/x");
        let a = "11111111-1111-4111-8111-111111111111";
        let b = "22222222-2222-4222-8222-222222222222";
        let c = "33333333-3333-4333-8333-333333333333";
        let named = |id: &str, name: &str| {
            serde_json::json!({"type": "custom-title", "customTitle": name, "sessionId": id})
                .to_string()
        };
        write(
            &proj,
            "a.jsonl",
            &[
                user(&w, a, "first words", false),
                named(a, "Old"),
                named(a, "  Login\nfix "),
            ],
        );
        write(&proj, "b.jsonl", &[user(&w, b, "untouched", false)]);
        write(&proj, "c.jsonl", &[user(&w, c, "indexed", false)]);
        write(
            &home.path().join(".k"),
            "index.jsonl",
            &[
                serde_json::json!({"id": c, "thread_name": "first"}).to_string(),
                serde_json::json!({"id": c, "thread_name": "Billing work"}).to_string(),
            ],
        );
        let text = CLAUDE.replace("min_engine = 16", "min_engine = 40")
            + "names = [{ select = { path = \"type\", equals = \"custom-title\" }, path = \"customTitle\" }]\n"
            + "name_index = { file = \"{config_dir}/index.jsonl\", id = \"id\", name = \"thread_name\" }\n";
        let m = Manifest::parse(&text).expect("names parse");
        let spec = m.sessions.as_ref().expect("sessions");
        let glob = spec
            .expanded_glob(&home.path().to_string_lossy(), None)
            .expect("glob");
        let src = Source {
            spec,
            reply: m.reply.as_ref(),
            glob: &glob,
        };
        let got = list(&src, work.path(), None);
        let title = |id: &str| got.iter().find(|l| l.id == id).map(|l| l.title.clone());
        assert_eq!(
            title(a).as_deref(),
            Some("Login fix"),
            "the last name in its file, cleaned"
        );
        assert_eq!(
            title(b).as_deref(),
            Some("untouched"),
            "no name: its first message"
        );
        assert_eq!(
            title(c).as_deref(),
            Some("Billing work"),
            "the index's last line for it"
        );
        assert!(
            Manifest::parse(&CLAUDE.replace("[sessions]\n", "[sessions]\nnames = [{ select = { path = \"type\", equals = \"t\" }, path = \"n\" }]\n")).is_err(),
            "names need engine 40"
        );
    }

    #[test]
    fn lists_the_folders_sessions_newest_first_with_their_titles() {
        let home = tmp();
        let work = tmp();
        let other = tmp();
        let w = work.path().to_string_lossy().to_string();
        let o = other.path().to_string_lossy().to_string();
        let proj = home.path().join(".k/projects/x");
        let a = "11111111-1111-4111-8111-111111111111";
        let b = "22222222-2222-4222-8222-222222222222";
        let c = "33333333-3333-4333-8333-333333333333";
        let fa = write(
            &proj,
            "a.jsonl",
            &[
                r#"{"type":"summary"}"#.into(),
                user(&w, a, "<command-name>/clear</command-name>", false),
                user(&w, a, "caveat", true),
                user(&w, a, "  fix the\nlogin   bug ", false),
            ],
        );
        let fb = write(&proj, "b.jsonl", &[user(&w, b, "add tests", false)]);
        let fc = write(&proj, "c.jsonl", &[user(&o, c, "elsewhere", false)]);
        touch(&fa, 300);
        touch(&fb, 100);
        touch(&fc, 10);
        let m = manifest();
        let spec = m.sessions.as_ref().expect("sessions");
        let glob = spec
            .expanded_glob(&home.path().to_string_lossy(), None)
            .expect("glob");
        let src = Source {
            spec,
            reply: m.reply.as_ref(),
            glob: &glob,
        };
        let got = list(&src, work.path(), None);
        let ids: Vec<&str> = got.iter().map(|l| l.id.as_str()).collect();
        assert_eq!(ids, [b, a], "only this folder's sessions, newest first");
        assert_eq!(
            got[1].title, "fix the login bug",
            "notices and skipped prefixes are not the title"
        );
        assert_eq!(got[0].title, "add tests");
        assert!(got[0].started_at_ms > 0 && got[0].updated_at_ms > got[1].updated_at_ms);
        assert_eq!(list(&src, work.path(), Some(a)).len(), 1);
        assert!(
            list(&src, work.path(), Some(c)).is_empty(),
            "another folder's session is never found"
        );
    }

    /// t-6786: the shipped WrongStack manifest lists its sessions: one journal per session under any project, the folder from the first
    /// line's `checkout`, the id with its day (as `wstack --resume` takes it), the title the person's own first message.
    #[test]
    fn wrongstacks_shipped_manifest_lists_its_sessions_by_the_id_after_its_day() {
        let home = tmp();
        let work = tmp();
        let other = tmp();
        let w = work.path().to_string_lossy().to_string();
        let o = other.path().to_string_lossy().to_string();
        let start = |id: &str, folder: &str| {
            serde_json::json!({"type": "session_start", "ts": "2026-12-06T15:59:02.921Z", "id": id, "checkout": folder,
                "provider": "p", "model": "m", "seq": 1})
            .to_string()
        };
        let said = |origin: &str, parts: serde_json::Value| {
            serde_json::json!({"type": "message_appended", "seq": 2, "ts": "2026-12-06T16:00:00.000Z",
                "message": {"role": "user", "content": parts, "origin": origin}})
            .to_string()
        };
        let text = |t: &str| serde_json::json!([{"type": "text", "text": t}]);
        // The journal records `<day>/sess_<id>`; `wstack --resume` takes `sess_<id>`, which is what is listed.
        let (da, db, dc) = (
            "2026-12-05/sess_01AAAAAAAAAAAAAAAAAAAAAAAA",
            "2026-12-06/sess_01BBBBBBBBBBBBBBBBBBBBBBBB",
            "2026-12-06/sess_01CCCCCCCCCCCCCCCCCCCCCCCC",
        );
        let (a, b, c) = (
            "sess_01AAAAAAAAAAAAAAAAAAAAAAAA",
            "sess_01BBBBBBBBBBBBBBBBBBBBBBBB",
            "sess_01CCCCCCCCCCCCCCCCCCCCCCCC",
        );
        // Two projects of the same folder (a slug each), one session elsewhere.
        let fa = write(
            &home
                .path()
                .join(".wrongstack/projects/work-aaaaaa/sessions/2026-12-05"),
            "sess_01AAAAAAAAAAAAAAAAAAAAAAAA.jsonl",
            &[
                start(da, &w),
                said("runtime", text("Your context is 40% full.")),
                said("user_input", text("  fix the\nlogin   bug ")),
            ],
        );
        let fb = write(
            &home
                .path()
                .join(".wrongstack/projects/work-bbbbbb/sessions/2026-12-06"),
            "sess_01BBBBBBBBBBBBBBBBBBBBBBBB.jsonl",
            &[
                start(db, &w),
                said("user_input", serde_json::json!([{"type": "tool_result"}])),
                said("user_input", text("add tests")),
            ],
        );
        let fc = write(
            &home
                .path()
                .join(".wrongstack/projects/other-cccccc/sessions/2026-12-06"),
            "sess_01CCCCCCCCCCCCCCCCCCCCCCCC.jsonl",
            &[start(dc, &o), said("user_input", text("elsewhere"))],
        );
        touch(&fa, 300);
        touch(&fb, 100);
        touch(&fc, 10);
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../manifests/agents/wrongstack.toml"
        );
        let m = Manifest::parse(&std::fs::read_to_string(path).expect("the shipped manifest"))
            .expect("it parses");
        let spec = m.sessions.as_ref().expect("wrongstack has [sessions]");
        let glob = spec
            .expanded_glob(&home.path().to_string_lossy(), None)
            .expect("glob");
        let src = Source {
            spec,
            reply: m.reply.as_ref(),
            glob: &glob,
        };
        let got = list(&src, work.path(), None);
        let ids: Vec<&str> = got.iter().map(|l| l.id.as_str()).collect();
        assert_eq!(
            ids,
            [b, a],
            "this folder's sessions of every project, newest first"
        );
        assert_eq!(
            got[0].title, "add tests",
            "a tool result is not the person's message"
        );
        assert_eq!(
            got[1].title, "fix the login bug",
            "the runtime's note is not the title"
        );
        assert_eq!(
            list(&src, work.path(), Some(a)).len(),
            1,
            "a picked id is found"
        );
        assert!(
            list(&src, work.path(), Some(da)).is_empty(),
            "the recorded id with its day is not an id the node puts on a command line"
        );
        assert!(list(&src, work.path(), Some(c)).is_empty());
    }

    /// t-2808: a session that recorded its folder in another case is listed where the machine compares names without case (Windows),
    /// and only there.
    #[test]
    fn a_folder_recorded_in_another_case_lists_where_names_fold_case() {
        let home = tmp();
        let work = tmp();
        let w = work.path().to_string_lossy().to_string();
        let recorded = w.to_uppercase();
        assert_ne!(recorded, w, "the test folder has letters to fold");
        let a = "55555555-5555-4555-8555-555555555555";
        write(
            &home.path().join(".k/projects/x"),
            "a.jsonl",
            &[user(&recorded, a, "other case", false)],
        );
        let m = manifest();
        let spec = m.sessions.as_ref().expect("sessions");
        let glob = spec
            .expanded_glob(&home.path().to_string_lossy(), None)
            .expect("glob");
        let src = Source {
            spec,
            reply: m.reply.as_ref(),
            glob: &glob,
        };
        let got = list(&src, work.path(), None);
        let folds = agora_platform::same_path_text(Path::new("A"), Path::new("a"));
        assert_eq!(got.len(), usize::from(folds), "{recorded} for {w}");
    }

    /// t-2808: a home spelled with the verbatim prefix (`\\?\C:\…`, as a person may set `HOME` or `USERPROFILE`) still lists its
    /// sessions: the glob's `/`-joined tail is split into its names. Elsewhere the home is the same path, and the case is the first test's.
    #[test]
    fn a_home_spelled_verbatim_still_lists_its_sessions() {
        let home = tmp();
        let work = tmp();
        let w = work.path().to_string_lossy().to_string();
        let a = "44444444-4444-4444-8444-444444444444";
        write(
            &home.path().join(".k/projects/x"),
            "a.jsonl",
            &[user(&w, a, "verbatim home", false)],
        );
        // `std::fs::canonicalize` spells a Windows path verbatim (`\\?\C:\…`); elsewhere it is the path as it is.
        let verbatim = std::fs::canonicalize(home.path()).expect("canon");
        let m = manifest();
        let spec = m.sessions.as_ref().expect("sessions");
        let glob = spec
            .expanded_glob(&verbatim.to_string_lossy(), None)
            .expect("glob");
        let src = Source {
            spec,
            reply: m.reply.as_ref(),
            glob: &glob,
        };
        let got = list(&src, work.path(), None);
        assert_eq!(
            got.iter().map(|l| l.id.as_str()).collect::<Vec<_>>(),
            [a],
            "{glob}"
        );
    }

    /// t-2204: the folder asked for may be spelled another way than the session wrote it (here through `sub\..`); its resolved form is
    /// compared then, and on Windows that includes the plain `C:\…` a session writes, not only the verbatim `\\?\C:\…`.
    #[test]
    fn a_folder_spelled_another_way_still_lists_its_sessions() {
        let home = tmp();
        let work = tmp();
        let w = work.path().to_string_lossy().to_string();
        let a = "11111111-1111-4111-8111-111111111111";
        write(
            &home.path().join(".k/projects/x"),
            "a.jsonl",
            &[user(&w, a, "first", false)],
        );
        std::fs::create_dir_all(work.path().join("sub")).expect("mkdir");
        let m = manifest();
        let spec = m.sessions.as_ref().expect("sessions");
        let glob = spec
            .expanded_glob(&home.path().to_string_lossy(), None)
            .expect("glob");
        let src = Source {
            spec,
            reply: m.reply.as_ref(),
            glob: &glob,
        };
        let other_spelling = work.path().join("sub").join("..");
        let got = list(&src, &other_spelling, None);
        let ids: Vec<&str> = got.iter().map(|l| l.id.as_str()).collect();
        assert_eq!(ids, [a]);
    }

    /// t-2204: a session that recorded its folder as `std::fs::canonicalize` spells it (on Windows the verbatim `\\?\C:\…`) still
    /// lists for the same folder asked for in its plain spelling; the session's folder itself is never looked up.
    #[test]
    fn a_session_that_wrote_its_folder_verbatim_still_lists() {
        let home = tmp();
        let work = tmp();
        let raw = std::fs::canonicalize(work.path()).expect("canon");
        let a = "11111111-1111-4111-8111-111111111111";
        write(
            &home.path().join(".k/projects/x"),
            "a.jsonl",
            &[user(&raw.to_string_lossy(), a, "first", false)],
        );
        let m = manifest();
        let spec = m.sessions.as_ref().expect("sessions");
        let glob = spec
            .expanded_glob(&home.path().to_string_lossy(), None)
            .expect("glob");
        let src = Source {
            spec,
            reply: m.reply.as_ref(),
            glob: &glob,
        };
        let got = list(&src, work.path(), None);
        let ids: Vec<&str> = got.iter().map(|l| l.id.as_str()).collect();
        assert_eq!(ids, [a]);
    }

    #[test]
    fn an_account_folder_replaces_the_kinds_own() {
        let m = manifest();
        let spec = m.sessions.as_ref().expect("sessions");
        assert_eq!(
            spec.expanded_glob("/h", None).as_deref(),
            Some("/h/.k/projects/*/*.jsonl")
        );
        assert_eq!(
            spec.expanded_glob("/h", Some("/data/acct-1/")).as_deref(),
            Some("/data/acct-1/projects/*/*.jsonl")
        );
    }

    #[test]
    fn an_id_that_could_be_read_as_an_option_is_left_out() {
        let home = tmp();
        let work = tmp();
        let w = work.path().to_string_lossy().to_string();
        write(
            &home.path().join(".k/projects/x"),
            "a.jsonl",
            &[user(&w, "--dangerously-skip-permissions", "hi", false)],
        );
        let m = manifest();
        let spec = m.sessions.as_ref().expect("sessions");
        let glob = spec
            .expanded_glob(&home.path().to_string_lossy(), None)
            .expect("glob");
        let src = Source {
            spec,
            reply: m.reply.as_ref(),
            glob: &glob,
        };
        assert!(list(&src, work.path(), None).is_empty());
    }

    /// F2455 and F2456 (agora-86's audit of bbd1fdc0d): no link in the store leads out of it, neither a linked file nor a linked folder;
    /// a FIFO put in a file's place is skipped, never waited on; a title carries no hidden characters. The store's own files are listed.
    #[cfg(unix)]
    #[test]
    fn links_out_of_the_store_fifos_and_hidden_characters_are_kept_out() {
        let home = tmp();
        let work = tmp();
        let outside = tmp();
        let w = work.path().to_string_lossy().to_string();
        let store = home.path().join(".k/projects/x");
        let a = "11111111-1111-4111-8111-111111111111";
        let b = "22222222-2222-4222-8222-222222222222";
        let c = "33333333-3333-4333-8333-333333333333";
        let d = "44444444-4444-4444-8444-444444444444";
        write(&store, "a.jsonl", &[user(&w, a, "plain title", false)]);
        let far = write(
            outside.path(),
            "secret.jsonl",
            &[user(&w, b, "read from outside the store", false)],
        );
        std::os::unix::fs::symlink(&far, store.join("link.jsonl")).unwrap();
        write(
            &outside.path().join("dir"),
            "c.jsonl",
            &[user(&w, c, "a linked folder", false)],
        );
        std::os::unix::fs::symlink(
            outside.path().join("dir"),
            home.path().join(".k/projects/y"),
        )
        .unwrap();
        write(
            &store,
            "d.jsonl",
            &[user(&w, d, "invoice\u{202E}fdp.exe\u{200B}", false)],
        );
        let fifo = std::process::Command::new("mkfifo")
            .arg(store.join("f.jsonl"))
            .status();
        assert!(fifo.is_ok_and(|s| s.success()), "mkfifo");
        let m = manifest();
        let spec = m.sessions.as_ref().unwrap();
        let glob = spec
            .expanded_glob(&home.path().to_string_lossy(), None)
            .unwrap();
        let src = Source {
            spec,
            reply: m.reply.as_ref(),
            glob: &glob,
        };
        let got = list(&src, work.path(), None);
        let ids: std::collections::HashSet<&str> = got.iter().map(|l| l.id.as_str()).collect();
        assert_eq!(ids, [a, d].into_iter().collect(), "{got:?}");
        let title = &got.iter().find(|l| l.id == d).unwrap().title;
        assert!(!title.chars().any(agora_core::text::is_hidden), "{title:?}");
        assert_eq!(title, "invoice fdp.exe");
    }

    #[test]
    fn a_session_held_by_an_agent_or_written_a_moment_ago_says_so() {
        let mut held = std::collections::HashMap::new();
        held.insert("s-run".to_string(), (Held::Running, "agent-7".to_string()));
        held.insert(
            "s-int".to_string(),
            (Held::Interrupted, "agent-8".to_string()),
        );
        held.insert(
            "s-out".to_string(),
            (Held::StillRunning, "agent-9".to_string()),
        );
        let now = 10_000_000;
        assert_eq!(
            open_state("s-run", 0, &held, now),
            Open::Held(Held::Running, "agent-7".into())
        );
        assert_eq!(open_state("s-new", now - 1_000, &held, now), Open::Recent);
        assert_eq!(open_state("s-old", now - RECENT_MS, &held, now), Open::None);
        assert!(!may_start(&open_state("s-run", 0, &held, now)));
        assert!(!may_start(&open_state("s-out", 0, &held, now)));
        assert!(!may_start(&open_state("s-int", 0, &held, now)));
        assert!(may_start(&Open::Recent) && may_start(&Open::None));
    }

    #[test]
    fn titles_are_cleaned_and_cut() {
        assert_eq!(clean_title("a\u{7}b\tc\n\nd"), "a b c d");
        let long = "x".repeat(200);
        let t = clean_title(&long);
        assert_eq!(t.chars().count(), TITLE_CHARS);
        assert!(t.ends_with('…'));
    }

    #[test]
    fn a_deadline_ends_the_list() {
        let home = tmp();
        let work = tmp();
        let w = work.path().to_string_lossy().to_string();
        write(
            &home.path().join(".k/projects/x"),
            "a.jsonl",
            &[user(
                &w,
                "11111111-1111-4111-8111-111111111111",
                "hi",
                false,
            )],
        );
        let m = manifest();
        let spec = m.sessions.as_ref().expect("sessions");
        let glob = spec
            .expanded_glob(&home.path().to_string_lossy(), None)
            .expect("glob");
        let src = Source {
            spec,
            reply: m.reply.as_ref(),
            glob: &glob,
        };
        assert!(list_until(&src, work.path(), None, Instant::now()).is_empty());
    }

    #[test]
    fn a_pick_is_started_only_when_listed_here_now_and_held_by_no_agent() {
        use agora_protocol::v1::NativeSessionOpenState as S;
        let home = tmp();
        let work = tmp();
        let other = tmp();
        let w = work.path().to_string_lossy().to_string();
        let o = other.path().to_string_lossy().to_string();
        let proj = home.path().join(".k/projects/x");
        let [a, b, c, d] = [
            "11111111-1111-4111-8111-111111111111",
            "22222222-2222-4222-8222-222222222222",
            "33333333-3333-4333-8333-333333333333",
            "44444444-4444-4444-8444-444444444444",
        ];
        for (name, id, cwd) in [("a", a, &w), ("b", b, &w), ("c", c, &w), ("d", d, &o)] {
            let f = write(
                &proj,
                &format!("{name}.jsonl"),
                &[user(cwd, id, name, false)],
            );
            touch(&f, 600);
        }
        let m = manifest();
        let spec = m.sessions.as_ref().expect("sessions");
        let glob = spec
            .expanded_glob(&home.path().to_string_lossy(), None)
            .expect("glob");
        let src = Source {
            spec,
            reply: m.reply.as_ref(),
            glob: &glob,
        };
        // agent-1 runs b; agent-2 was interrupted holding c; agent-3 was interrupted on b too, but the running one wins.
        let held = held_by(
            [
                ("agent-1".to_string(), b.to_string()),
                ("agent-9".into(), String::new()),
            ],
            [
                ("agent-2".to_string(), c.to_string(), false),
                ("agent-3".into(), b.into(), true),
                ("agent-4".into(), String::new(), false),
            ],
        );
        assert_eq!(held.len(), 2, "an empty session holds nothing");
        let now = millis(SystemTime::now());
        assert_eq!(
            check_pick(&src, work.path(), a, &held, now).map(|l| l.id),
            Ok(a.to_string())
        );
        assert_eq!(
            check_pick(&src, work.path(), b, &held, now),
            Err(PickRefused::InUse("agent-1".into()))
        );
        assert_eq!(
            check_pick(&src, work.path(), c, &held, now),
            Err(PickRefused::InUse("agent-2".into())),
            "an interrupted holder is resumed, never doubled"
        );
        assert_eq!(
            check_pick(&src, work.path(), d, &held, now),
            Err(PickRefused::NotFound),
            "another folder's session"
        );
        for bad in ["-rf", "", "55555555-5555-4555-8555-555555555555", "a b"] {
            assert_eq!(
                check_pick(&src, work.path(), bad, &held, now),
                Err(PickRefused::NotFound),
                "{bad:?}"
            );
        }
        let sent = wire(list(&src, work.path(), None), &held, now);
        let states: Vec<(&str, i32, &str)> = sent
            .iter()
            .map(|n| {
                (
                    n.session_id.as_str(),
                    n.open_state,
                    n.open_agent_id.as_str(),
                )
            })
            .collect();
        let mut states = states;
        states.sort();
        assert_eq!(
            states,
            [
                (a, S::None as i32, ""),
                (b, S::Running as i32, "agent-1"),
                (c, S::Interrupted as i32, "agent-2"),
            ]
        );
        let still = held_by(Vec::new(), [("agent-5".to_string(), a.to_string(), true)]);
        let sent = wire(list(&src, work.path(), Some(a)), &still, now);
        assert_eq!(
            (sent[0].open_state, sent[0].open_agent_id.as_str()),
            (S::StillRunning as i32, "agent-5")
        );
        let sent = wire(
            list(&src, work.path(), Some(a)),
            &Default::default(),
            now + 1_000_000,
        );
        assert_eq!(sent[0].open_state, S::None as i32);
        assert_eq!(sent[0].title, "a");
    }

    /// F2455 (regression test by agent-182): a session file replaced by a FIFO after the glob was expanded reaches `read_head`, which
    /// must give `None` at once and never wait for a writer. The listing alone drops FIFOs earlier, so this calls `read_head` itself.
    #[cfg(unix)]
    #[test]
    fn read_head_never_waits_on_a_fifo() {
        let home = tmp();
        let work = tmp();
        let w = work.path().to_string_lossy().to_string();
        let store = home.path().join(".k/projects/x");
        let a = "11111111-1111-4111-8111-111111111111";
        let plain = write(&store, "a.jsonl", &[user(&w, a, "plain title", false)]);
        let fifo = store.join("f.jsonl");
        let made = std::process::Command::new("mkfifo").arg(&fifo).status();
        assert!(made.is_ok_and(|s| s.success()), "mkfifo");
        let (tx, rx) = std::sync::mpsc::channel();
        let (h, wd, f) = (
            home.path().to_path_buf(),
            work.path().to_path_buf(),
            fifo.clone(),
        );
        std::thread::spawn(move || {
            let m = manifest();
            let spec = m.sessions.as_ref().unwrap();
            let glob = spec.expanded_glob(&h.to_string_lossy(), None).unwrap();
            let src = Source {
                spec,
                reply: m.reply.as_ref(),
                glob: &glob,
            };
            let canon = [wd.clone()];
            let _ = tx.send(read_head(&plain, &src, &wd, &canon).map(|r| r.0));
            let _ = tx.send(read_head(&f, &src, &wd, &canon).map(|r| r.0));
        });
        let wait = Duration::from_secs(10);
        assert_eq!(
            rx.recv_timeout(wait).ok().flatten().as_deref(),
            Some(a),
            "a plain file is read"
        );
        let got = rx.recv_timeout(wait);
        if got.is_err() {
            // Free the blocked reader so the test process can end.
            let _ = std::fs::OpenOptions::new().write(true).open(&fifo);
        }
        assert_eq!(got.ok(), Some(None), "a FIFO gives None at once");
    }
}
