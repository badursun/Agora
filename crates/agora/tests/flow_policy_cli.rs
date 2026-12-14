#![allow(clippy::unwrap_used)]

use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};

struct Home(PathBuf);

impl Home {
    fn new(name: &str) -> Self {
        let home = std::env::temp_dir().join(format!("agora-flow-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        fs::create_dir(&home).unwrap();
        Self(home)
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_agora"));
        command
            .args(args)
            .env("AGORA_HOME", &self.0)
            .env("AGORA_LANG", "en");
        command
    }

    fn flow(&self, args: &[&str]) -> Output {
        self.command(&["node", "flow"]).args(args).output().unwrap()
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn assert_mode(output: Output, expected: &str) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains(&format!("is {expected}.")), "{stdout}");
}

#[test]
fn status_and_all_three_choices_work_from_a_clean_home() {
    let home = Home::new("default");
    let policy = home.0.join("data/policy");
    assert_mode(home.flow(&["status"]), "off");
    assert!(!policy.exists());
    for mode in ["give", "give_and_check", "off"] {
        assert_mode(home.flow(&[mode]), mode);
        assert_mode(home.flow(&["status"]), mode);
        assert_eq!(
            fs::read_to_string(&policy).unwrap(),
            format!("flow = {mode}\n")
        );
    }
    assert_eq!(home.flow(&["on"]).status.code(), Some(2));
    assert_eq!(fs::read_to_string(policy).unwrap(), "flow = off\n");
}

#[test]
fn changes_only_the_effective_flow_line_in_a_custom_directory() {
    let home = Home::new("custom");
    let data = home.0.join("custom");
    fs::create_dir(&data).unwrap();
    let policy = data.join("policy");
    fs::write(
        &policy,
        "# my settings\r\nflow = give\r\nmesh.remote = true\r\nflow = \"off\"\r\n",
    )
    .unwrap();
    let data = data.to_str().unwrap();
    assert_mode(
        home.flow(&["give_and_check", "--data", data]),
        "give_and_check",
    );
    assert_eq!(
        fs::read_to_string(policy).unwrap(),
        "# my settings\r\nflow = give\r\nmesh.remote = true\r\nflow = give_and_check\r\n"
    );
    assert!(!home.0.join("data/policy").exists());
}

#[test]
fn serializes_edits_with_the_typing_command() {
    let home = Home::new("parallel");
    let data = home.0.join("data");
    fs::create_dir(&data).unwrap();
    let policy = data.join("policy");
    fs::write(
        &policy,
        "# keep this\nsigned_commands = agent.start, terminal.input\n",
    )
    .unwrap();

    let mut flow = home.command(&["node", "flow", "give"]).spawn().unwrap();
    let mut typing = home.command(&["node", "typing", "free"]).spawn().unwrap();
    assert!(flow.wait().unwrap().success());
    assert!(typing.wait().unwrap().success());
    let saved = fs::read_to_string(policy).unwrap();
    assert!(saved.contains("# keep this\n"));
    assert!(saved.contains("flow = give\n"));
    assert!(saved.contains("signed_commands = agent.start\n"));
    assert!(!saved.contains("terminal.input"));
}

#[test]
fn refuses_a_policy_it_cannot_safely_replace() {
    let home = Home::new("unsafe");
    let file = home.0.join("other");
    let policy = home.0.join("data/policy");
    fs::create_dir(policy.parent().unwrap()).unwrap();
    fs::write(&file, "flow = off\n").unwrap();
    fs::hard_link(&file, &policy).unwrap();
    assert!(!home.flow(&["give_and_check"]).status.success());
    assert_eq!(fs::read_to_string(file).unwrap(), "flow = off\n");
    assert_eq!(fs::read_to_string(policy).unwrap(), "flow = off\n");
}

#[test]
fn desktop_save_cannot_overwrite_a_newer_policy_revision() {
    let home = Home::new("revision");
    let policy = home.0.join("data/policy");
    assert_mode(home.flow(&["give"]), "give");
    let status = home.flow(&["status", "--json"]);
    let snapshot: serde_json::Value = serde_json::from_slice(&status.stdout).unwrap();
    let revision = snapshot["revision"].as_str().unwrap();
    assert_eq!(snapshot["mode"], "give");

    fs::write(&policy, "flow = give\nmesh.remote = true\n").unwrap();
    let update = home.flow(&["give_and_check", "--if-policy-revision", revision, "--json"]);
    assert!(!update.status.success());
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&update.stdout).unwrap()["error"],
        "changed"
    );
    assert_eq!(
        fs::read_to_string(policy).unwrap(),
        "flow = give\nmesh.remote = true\n"
    );
}
