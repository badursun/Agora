//! ADR-0177 (c): `board.full` names the limit it hit and, where there is one, the count and the most. The wire form is the existing
//! `ErrorInfo` parameter map, so an older reader sees the same code and `project_id`, and ignores the rest.

use agora_protocol::{board_limit, Error, ErrorCode};

#[test]
fn board_full_declares_its_limit_count_and_max() {
    assert_eq!(
        ErrorCode::BoardFull.params(),
        &["project_id", "limit", "count", "max"]
    );
    // A client says only the parameters a code declares: the new ones must be among them, and the other board codes keep theirs.
    assert_eq!(ErrorCode::BoardUnavailable.params(), &["project_id"]);
}

#[test]
fn the_helpers_set_exactly_the_declared_parameters_on_the_wire() {
    let info = Error::board_full("p", board_limit::SHARED_ACTIVE, 1000, 1000).to_info();
    assert_eq!(info.code, "board.full");
    let mut names: Vec<&str> = info.params.keys().map(String::as_str).collect();
    names.sort_unstable();
    assert_eq!(names, ["count", "limit", "max", "project_id"]);
    let cause = Error::board_full_cause("p", board_limit::ID).to_info();
    let mut names: Vec<&str> = cause.params.keys().map(String::as_str).collect();
    names.sort_unstable();
    assert_eq!(names, ["limit", "project_id"]);
    // Every declared name is one the code is allowed to carry.
    for info in [&info, &cause] {
        for name in info.params.keys() {
            assert!(ErrorCode::BoardFull.params().contains(&name.as_str()));
        }
    }
}

#[test]
fn an_older_sender_that_names_no_limit_is_still_a_board_full() {
    let old = Error::new(ErrorCode::BoardFull)
        .with("project_id", "p")
        .to_info();
    assert_eq!(ErrorCode::parse(&old.code), ErrorCode::BoardFull);
    assert!(!old.params.contains_key("limit"));
}
