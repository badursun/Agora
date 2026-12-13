//! t-6733 (F2451): `agora copy-step -- SRC DST`, what a download install runs where there is no `cp` (NixOS), through this program's own
//! image. It makes a new file only (an existing file or link is never written through), with the source's permissions, prints nothing, and
//! leaves nothing behind when it fails; it refuses anything but exactly `-- SRC DST`.
#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::os::unix::fs::PermissionsExt;
use std::process::Command;

const AGORA: &str = env!("CARGO_BIN_EXE_agora");

fn copy_step(args: &[&std::ffi::OsStr]) -> (Option<i32>, String) {
    let out = Command::new(AGORA)
        .arg(agora_platform::COPY_STEP_ARG)
        .args(args)
        .env_clear()
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr),
    )
}

#[test]
fn the_copy_step_makes_a_new_file_with_the_sources_permissions_and_nothing_else() {
    let d = std::env::temp_dir().join(format!("agora-copy-step-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let src = d.join("program.part");
    std::fs::write(&src, b"#!/bin/sh\necho hi\n").unwrap();
    std::fs::set_permissions(&src, std::fs::Permissions::from_mode(0o755)).unwrap();
    let os = std::ffi::OsStr::new;
    let dst = d.join("program");
    let (code, out) = copy_step(&[os("--"), src.as_os_str(), dst.as_os_str()]);
    assert_eq!((code, out.as_str()), (Some(0), ""), "it prints nothing");
    assert_eq!(std::fs::read(&dst).unwrap(), b"#!/bin/sh\necho hi\n");
    assert_eq!(
        std::fs::metadata(&dst).unwrap().permissions().mode() & 0o777,
        0o755,
        "the source's permissions"
    );
    // There already: refused (exit 1), and left as it was.
    std::fs::write(&dst, b"kept").unwrap();
    let (code, _) = copy_step(&[os("--"), src.as_os_str(), dst.as_os_str()]);
    assert_eq!(code, Some(1));
    assert_eq!(std::fs::read(&dst).unwrap(), b"kept");
    // A link, even one to nothing: refused, and its target never made.
    let target = d.join("elsewhere");
    let link = d.join("linked");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let (code, _) = copy_step(&[os("--"), src.as_os_str(), link.as_os_str()]);
    assert_eq!(code, Some(1));
    assert!(!target.exists(), "never written through a link");
    // A source that is not there: exit 1, and no destination left behind.
    let none = d.join("none");
    let (code, _) = copy_step(&[os("--"), d.join("missing").as_os_str(), none.as_os_str()]);
    assert_eq!(code, Some(1));
    assert!(std::fs::symlink_metadata(&none).is_err());
    // Anything but exactly `-- SRC DST` is refused with its own code, and copies nothing.
    let other = d.join("other");
    for args in [
        vec![src.as_os_str(), other.as_os_str()],
        vec![os("--"), src.as_os_str()],
        vec![os("--"), src.as_os_str(), other.as_os_str(), os("extra")],
        vec![os("-x"), src.as_os_str(), other.as_os_str()],
    ] {
        let (code, _) = copy_step(&args);
        assert_eq!(code, Some(2), "{args:?}");
        assert!(!other.exists(), "{args:?}");
    }
    let _ = std::fs::remove_dir_all(&d);
}
