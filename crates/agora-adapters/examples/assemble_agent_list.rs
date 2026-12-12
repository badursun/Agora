//! M2.9 (ADR-0092 step 4): assemble the first-party agent list's payload from the reviewed entries, ready for the release step to sign.
//! `cargo run -p agora-adapters --example assemble_agent_list -- <reviewed dir> <version> <expires_ms> <out>`
//! `<reviewed dir>` holds `publishers.json` (an array of `{id, key, revoked}`) and one reviewed entry per `*.entry.json` file (the
//! format of `docs/specs/agent-packages.md`). The payload is the same bytes on every run for the same files (`assemble_list`), and every
//! entry passes the node's own checks or nothing is written. It prints the number of entries and the payload's SHA-256, which a second
//! person can compare before signing. It signs nothing: the key is the release step's. ADR-0142 Amendment C: with a fifth argument
//! `<out2>` it also writes the second list (`"format": 2`, `assemble_list_2`): every entry, the `archive-tree` ones included; those are
//! left out of the first list, whose readers do not know the kind.

use std::{fs, path::Path, process::ExitCode};

use agora_adapters::agent_packages::{assemble_list, assemble_list_2};

fn main() -> ExitCode {
    let mut a = std::env::args().skip(1);
    let (Some(dir), Some(version), Some(expires), Some(out)) =
        (a.next(), a.next(), a.next(), a.next())
    else {
        eprintln!(
            "usage: assemble_agent_list <reviewed dir> <version> <expires_ms> <out> [<out2>]"
        );
        return ExitCode::from(2);
    };
    let out2 = a.next();
    let (Ok(version), Ok(expires_ms)) = (version.parse::<u64>(), expires.parse::<u64>()) else {
        eprintln!("assemble_agent_list: version and expires_ms are whole numbers");
        return ExitCode::from(2);
    };
    let dir = Path::new(&dir);
    let read = |p: &Path| -> Result<serde_json::Value, String> {
        let text = fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))
    };
    let publishers = match read(&dir.join("publishers.json")) {
        Ok(serde_json::Value::Array(p)) => p,
        Ok(_) => {
            eprintln!("assemble_agent_list: publishers.json is not an array");
            return ExitCode::from(1);
        }
        Err(e) => {
            eprintln!("assemble_agent_list: {e}");
            return ExitCode::from(1);
        }
    };
    let mut files: Vec<_> = match fs::read_dir(dir) {
        Ok(d) => d
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.to_string_lossy().ends_with(".entry.json"))
            .collect(),
        Err(e) => {
            eprintln!("assemble_agent_list: {}: {e}", dir.display());
            return ExitCode::from(1);
        }
    };
    files.sort();
    let mut entries = Vec::new();
    for f in &files {
        match read(f) {
            Ok(v) => entries.push(v),
            Err(e) => {
                eprintln!("assemble_agent_list: {e}");
                return ExitCode::from(1);
            }
        }
    }
    let tree = |e: &serde_json::Value| {
        e.get("installer")
            .and_then(|i| i.get("kind"))
            .and_then(serde_json::Value::as_str)
            == Some("archive-tree")
    };
    let first: Vec<serde_json::Value> = entries.iter().filter(|e| !tree(e)).cloned().collect();
    if let Some(out2) = &out2 {
        let payload = match assemble_list_2(version, expires_ms, &publishers, &entries) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("assemble_agent_list: the second list refused: {e:?}");
                return ExitCode::from(1);
            }
        };
        if let Err(e) = fs::write(out2, &payload) {
            eprintln!("assemble_agent_list: {out2}: {e}");
            return ExitCode::from(1);
        }
        let digest = ring::digest::digest(&ring::digest::SHA256, payload.as_bytes());
        let hex: String = digest.as_ref().iter().map(|b| format!("{b:02x}")).collect();
        println!(
            "second list: {} entries, payload sha256 {hex}",
            entries.len()
        );
    }
    let entries = first;
    let payload = match assemble_list(version, expires_ms, &publishers, &entries) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("assemble_agent_list: refused: {e:?}");
            return ExitCode::from(1);
        }
    };
    if let Err(e) = fs::write(&out, &payload) {
        eprintln!("assemble_agent_list: {out}: {e}");
        return ExitCode::from(1);
    }
    let digest = ring::digest::digest(&ring::digest::SHA256, payload.as_bytes());
    let hex: String = digest.as_ref().iter().map(|b| format!("{b:02x}")).collect();
    println!("{} entries, payload sha256 {hex}", entries.len());
    ExitCode::SUCCESS
}
