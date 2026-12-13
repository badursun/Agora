//! T70 (ADR-0094), evidence audit 2026-12-13: a program whose file name is longer than 15 bytes (the registry kind `corust-agent-acp` is 16)
//! was never matched by `same_program_name` against the name its manifest lists, because Linux's short name (`/proc/<pid>/comm`) is cut at
//! 15 bytes. A real process is run under each name.
#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::os::unix::fs::PermissionsExt;

#[test]
fn a_program_with_a_name_the_kernel_cuts_matches_the_name_its_manifest_lists() {
    let dir = std::env::temp_dir().join(format!("audit-procname-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let sleep = ["/bin/sleep", "/usr/bin/sleep"]
        .into_iter()
        .find(|p| std::path::Path::new(p).exists())
        .expect("sleep");
    let mut checked = Vec::new();
    for listed in ["corust-agent", "corust-agent-acp"] {
        let copy = dir.join(listed);
        std::fs::copy(sleep, &copy).unwrap();
        std::fs::set_permissions(&copy, std::fs::Permissions::from_mode(0o755)).unwrap();
        // A copy just written can still be open for writing in a sibling test's fork for an instant (ETXTBSY): tried again.
        let mut child = loop {
            match std::process::Command::new(&copy).arg("30").spawn() {
                Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                    std::thread::sleep(std::time::Duration::from_millis(10))
                }
                other => break other.unwrap(),
            }
        };
        // The kernel reads the name at exec; give the exec a moment.
        let mut name = String::new();
        for _ in 0..100 {
            name = agora_platform::process_name(child.id()).unwrap_or_default();
            if name.starts_with("corust") {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let matches = agora_platform::same_program_name(&name, listed);
        let _ = child.kill();
        let _ = child.wait();
        println!(
            "listed {listed:?} ({} bytes): the system says {name:?}: matches = {matches}",
            listed.len()
        );
        checked.push((listed, name, matches));
    }
    let _ = std::fs::remove_dir_all(&dir);
    // Control: a name that fits is matched.
    assert!(checked[0].2, "control: {:?}", checked[0]);
    // The name that does not fit must be matched too: its program is what the manifest says it is.
    assert!(
        checked[1].2,
        "EXPECTED: matches\nACTUAL: the system says {:?} for {:?}, no match",
        checked[1].1, checked[1].0
    );
}
