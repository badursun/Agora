//! The machine user's choice of what flows may do locally (ADR-0169, decision 6).

use std::{io, path::Path, process::ExitCode};

use agora_i18n::key;
use agora_node::daemon::{policy_of, FlowPolicy};

use crate::{nodepolicy, trustcli::refuse_wrong_data_folder, Opts, Say};

fn read(file: &Path) -> io::Result<String> {
    agora_platform::check_own_file(file)?;
    match std::fs::read_to_string(file) {
        Ok(text) => Ok(text),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(error),
    }
}

/// Update the last effective setting using the same key syntax as the policy reader.
/// Preserve all other lines and their line endings.
fn with_flow(text: &str, choice: FlowPolicy) -> String {
    let setting = format!("flow = {}", choice.word());
    let mut existing = None;
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if line
            .trim_start()
            .split_once('=')
            .is_some_and(|(key, _)| key.trim_end() == "flow")
        {
            existing = Some(offset..offset + line.trim_end_matches(['\r', '\n']).len());
        }
        offset += line.len();
    }

    let mut next = text.to_owned();
    if let Some(range) = existing {
        next.replace_range(range, &setting);
    } else {
        let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
        if !text.is_empty() && !text.ends_with('\n') {
            next.push_str(newline);
        }
        next.push_str(&setting);
        next.push_str(newline);
    }
    next
}

enum PolicyError {
    Io(io::Error),
    Changed,
}

impl From<io::Error> for PolicyError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

fn revision(file: &Path, text: &str) -> String {
    let identity = file
        .parent()
        .and_then(|dir| agora_platform::directory_identity(dir).ok());
    let mut hash = ring::digest::Context::new(&ring::digest::SHA256);
    if let Some(identity) = identity {
        hash.update(identity.record_key().as_bytes());
    }
    hash.update(&[0]);
    hash.update(text.as_bytes());
    hash.finish()
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn choose(
    file: &Path,
    choice: Option<FlowPolicy>,
    expected: Option<&str>,
) -> Result<(FlowPolicy, String), PolicyError> {
    let Some(choice) = choice else {
        let text = read(file)?;
        return Ok((policy_of(&text).flow, revision(file, &text)));
    };

    let _guard = nodepolicy::lock(file)?;
    let text = read(file)?;
    if expected.is_some_and(|expected| expected != revision(file, &text)) {
        return Err(PolicyError::Changed);
    }
    let current = policy_of(&text).flow;
    if choice == current {
        return Ok((choice, revision(file, &text)));
    }
    let updated = with_flow(&text, choice);
    // An editor outside our lock may have changed the file since we read it.
    if read(file)? != text {
        return Err(PolicyError::Changed);
    }
    agora_platform::write_private_durable(file, updated.as_bytes())?;
    Ok((choice, revision(file, &updated)))
}

pub(crate) fn flow(say: &Say, options: &Opts) -> ExitCode {
    let operation = options
        .positional
        .first()
        .filter(|_| options.positional.len() == 1)
        .map(String::as_str);
    let choice = match operation {
        Some("status") => None,
        Some("off") => Some(FlowPolicy::Off),
        Some("give") => Some(FlowPolicy::Give),
        Some("give_and_check") => Some(FlowPolicy::GiveAndCheck),
        _ => {
            say.err(key!("cli-flow-usage"), &[]);
            return ExitCode::from(2);
        }
    };
    if let Some(code) = refuse_wrong_data_folder(say, options) {
        return code;
    }
    let file = nodepolicy::path(options);
    match choose(&file, choice, options.policy_revision.as_deref()) {
        Ok((mode, revision)) if options.json => {
            let _ = crate::out_line(
                &serde_json::json!({ "mode": mode.word(), "revision": revision }).to_string(),
            );
            ExitCode::SUCCESS
        }
        Ok((mode, _)) => {
            say.out(
                key!("cli-flow-status"),
                &[
                    ("file", file.display().to_string().into()),
                    ("mode", mode.word().into()),
                ],
            );
            if choice.is_some() {
                say.out(key!("cli-flow-applies"), &[]);
            }
            ExitCode::SUCCESS
        }
        Err(PolicyError::Io(error)) => {
            say.err(
                key!("cli-flow-failed"),
                &[
                    ("file", file.display().to_string().into()),
                    ("reason", error.to_string().into()),
                ],
            );
            ExitCode::FAILURE
        }
        Err(PolicyError::Changed) if options.json => {
            let _ = crate::out_line(r#"{"error":"changed"}"#);
            ExitCode::FAILURE
        }
        Err(PolicyError::Changed) => {
            say.err(
                key!("cli-flow-changed"),
                &[("file", file.display().to_string().into())],
            );
            ExitCode::FAILURE
        }
    }
}
