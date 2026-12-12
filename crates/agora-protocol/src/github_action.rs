//! Validation shared by GitHub project drafts and the node preparing them (ADR-0143).

use crate::v1::{GitHubActionDraftInput, GitHubActionOperation, GitHubItemKind};
use crate::{Error, ErrorCode};

const MAX_DRAFT_TEXT_BYTES: usize = 8192;

fn invalid(field: &str) -> Error {
    Error::new(ErrorCode::ProtocolInvalidMessage).with("field", field)
}

pub fn validate_draft_input(draft: &GitHubActionDraftInput) -> Result<(), Error> {
    use GitHubActionOperation as Op;
    use GitHubItemKind as Kind;
    if !(1..=i32::MAX as u32).contains(&draft.number) {
        return Err(invalid("number"));
    }
    let rule = match (draft.kind(), draft.operation()) {
        (Kind::PullRequest, Op::PullApprove) => None,
        (Kind::PullRequest, Op::PullRequestChanges | Op::PullComment)
        | (Kind::Issue, Op::IssueComment) => Some(true),
        (Kind::Issue, Op::IssueClose | Op::IssueReopen) => Some(false),
        _ => return Err(invalid("operation")),
    };
    if draft.text.len() > MAX_DRAFT_TEXT_BYTES
        || draft
            .text
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\t' | '\r' | '\n'))
        || rule == Some(true) && draft.text.trim().is_empty()
        || rule == Some(false) && !draft.text.is_empty()
    {
        return Err(invalid("text"));
    }
    Ok(())
}

/// ADR-0146: the receipt marker a machine appends to a comment's or a review's saved text. It carries only the action's random id,
/// in an HTML comment GitHub does not show, so a check can tell this attempt's comment from another with the same words.
pub fn receipt_suffix(action_id: &[u8]) -> String {
    let hex: String = action_id.iter().map(|b| format!("{b:02x}")).collect();
    format!("\n\n<!-- agora:receipt:v1:{hex} -->")
}

/// ADR-0146: does this operation's body carry the receipt marker? Every pull request review (an approval with no text too) and an
/// issue comment; an issue close or reopen has no body.
pub fn carries_receipt(operation: GitHubActionOperation) -> bool {
    use GitHubActionOperation as Op;
    matches!(
        operation,
        Op::PullApprove | Op::PullRequestChanges | Op::PullComment | Op::IssueComment
    )
}

/// ADR-0146: the saved draft a prepared action was made from. Without a receipt that is its input; with one, its input's text must end
/// with exactly the marker of its own action id, on an operation that carries one, and the draft is the text before it. The draft is
/// checked as a draft is (`validate_draft_input`).
pub fn saved_draft(
    action: &crate::v1::GitHubPreparedAction,
) -> Result<GitHubActionDraftInput, Error> {
    let input = action.input.as_ref().ok_or_else(|| invalid("input"))?;
    let mut draft = input.clone();
    if !action.receipt_suffix.is_empty() {
        if !carries_receipt(input.operation())
            || action.receipt_suffix != receipt_suffix(&action.action_id)
        {
            return Err(invalid("receipt_suffix"));
        }
        let saved = input
            .text
            .strip_suffix(&action.receipt_suffix)
            .ok_or_else(|| invalid("receipt_suffix"))?;
        draft.text = saved.to_owned();
    }
    validate_draft_input(&draft)?;
    Ok(draft)
}

/// Exact ADR-0143 ES256 payload. The node builds it from its own prepared record. Its text is the input's whole text: with ADR-0146's
/// receipt marker when the action carries one, so a body without it, or with another, is not what was signed.
pub fn signed_action_bytes(
    action: &crate::v1::GitHubPreparedAction,
    decision: &crate::v1::GitHubActionDecision,
) -> Result<Vec<u8>, Error> {
    let input = action.input.as_ref().ok_or_else(|| invalid("input"))?;
    saved_draft(action)?;
    if action.action_id.len() != 16
        || action.action_id != decision.action_id
        || decision.nonce.len() != 16
        || action.binding_revision.len() != 32
        || decision.device_id.is_empty()
        || decision.device_id.len() > 256
    {
        return Err(invalid("decision"));
    }
    let mut bytes = b"agora-github-action-v1\0".to_vec();
    let append = |out: &mut Vec<u8>, value: &[u8]| {
        let size = u32::try_from(value.len()).map_err(|_| invalid("decision"))?;
        out.extend_from_slice(&size.to_be_bytes());
        out.extend_from_slice(value);
        Ok::<(), Error>(())
    };
    for field in [
        action.node_id.as_bytes(),
        decision.device_id.as_bytes(),
        &action.action_id,
        &decision.nonce,
    ] {
        append(&mut bytes, field)?;
    }
    bytes.extend_from_slice(&decision.expires_at_ms.to_be_bytes());
    append(&mut bytes, action.project_id.as_bytes())?;
    append(&mut bytes, &action.binding_revision)?;
    bytes.extend_from_slice(&action.repository_id.to_be_bytes());
    bytes.push(input.kind as u8);
    bytes.extend_from_slice(&input.number.to_be_bytes());
    bytes.push(input.operation as u8);
    append(&mut bytes, action.provider_revision.as_bytes())?;
    append(&mut bytes, input.text.as_bytes())?;
    Ok(bytes)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::v1::{GitHubActionDecision, GitHubPreparedAction};

    #[test]
    fn browser_and_node_sign_the_same_github_action_bytes() {
        let v: serde_json::Value = serde_json::from_str(include_str!(
            "../../../schema/fixtures/signing/github-action-v1.json"
        ))
        .unwrap();
        let text = |key: &str| v[key].as_str().unwrap();
        let num = |key: &str| v[key].as_u64().unwrap();
        let hex = |key| {
            let t = text(key);
            (0..t.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&t[i..i + 2], 16).unwrap())
                .collect::<Vec<_>>()
        };
        let action = GitHubPreparedAction {
            node_id: text("node").into(),
            project_id: text("project").into(),
            repository_id: text("repository_id").parse().unwrap(),
            action_id: hex("action_id"),
            binding_revision: hex("binding_revision"),
            provider_revision: text("provider_revision").into(),
            input: Some(GitHubActionDraftInput {
                kind: num("kind") as i32,
                number: num("number") as u32,
                operation: num("operation") as i32,
                text: text("text").into(),
            }),
            ..Default::default()
        };
        let decision = GitHubActionDecision {
            action_id: action.action_id.clone(),
            device_id: text("device").into(),
            nonce: hex("nonce"),
            expires_at_ms: text("expires_at_ms").parse().unwrap(),
            ..Default::default()
        };
        assert_eq!(
            signed_action_bytes(&action, &decision).unwrap(),
            hex("payload_hex")
        );
    }

    fn prepared(
        operation: GitHubActionOperation,
        text: &str,
        suffix: &str,
    ) -> GitHubPreparedAction {
        GitHubPreparedAction {
            action_id: (0..16).map(|b| b * 17).collect(),
            receipt_suffix: suffix.into(),
            input: Some(GitHubActionDraftInput {
                kind: if matches!(
                    operation,
                    GitHubActionOperation::IssueComment
                        | GitHubActionOperation::IssueClose
                        | GitHubActionOperation::IssueReopen
                ) {
                    GitHubItemKind::Issue
                } else {
                    GitHubItemKind::PullRequest
                } as i32,
                number: 7,
                operation: operation as i32,
                text: text.into(),
            }),
            ..Default::default()
        }
    }

    #[test]
    fn a_receipt_marker_names_only_the_action_id_and_comes_off_exactly() {
        use GitHubActionOperation as Op;
        let id: Vec<u8> = (0..16).map(|b| b * 17).collect();
        let marker = receipt_suffix(&id);
        assert_eq!(
            marker,
            "\n\n<!-- agora:receipt:v1:00112233445566778899aabbccddeeff -->"
        );
        // Without a receipt the draft is the input, as before ADR-0146.
        assert_eq!(
            saved_draft(&prepared(Op::PullComment, "ok", ""))
                .unwrap()
                .text,
            "ok"
        );
        // With one, the draft is the text before it; an approval with no text carries only the marker.
        let with = |op, text: &str| prepared(op, &format!("{text}{marker}"), &marker);
        assert_eq!(
            saved_draft(&with(Op::PullComment, "ok")).unwrap().text,
            "ok"
        );
        assert_eq!(saved_draft(&with(Op::PullApprove, "")).unwrap().text, "");
        assert_eq!(
            saved_draft(&with(Op::IssueComment, "ok")).unwrap().text,
            "ok"
        );
        // A draft of the longest size still fits with its marker.
        let long = "a".repeat(MAX_DRAFT_TEXT_BYTES);
        assert_eq!(
            saved_draft(&with(Op::IssueComment, &long)).unwrap().text,
            long
        );
        // Refused: a marker of another id, a text that does not end with it, a close that has no body, and a comment left empty.
        let other = receipt_suffix(&[0; 16]);
        assert!(saved_draft(&prepared(Op::PullComment, &format!("ok{other}"), &other)).is_err());
        assert!(saved_draft(&prepared(Op::PullComment, "ok", &marker)).is_err());
        assert!(saved_draft(&prepared(Op::PullComment, &format!("ok{marker} "), &marker)).is_err());
        assert!(saved_draft(&with(Op::IssueClose, "")).is_err());
        assert!(saved_draft(&with(Op::IssueComment, " ")).is_err());
    }

    #[test]
    fn the_signature_covers_the_receipt_marker() {
        let marker = receipt_suffix(&(0..16).map(|b| b * 17).collect::<Vec<u8>>());
        let action = prepared(
            GitHubActionOperation::PullComment,
            &format!("ok{marker}"),
            &marker,
        );
        let decision = GitHubActionDecision {
            action_id: action.action_id.clone(),
            device_id: "d".into(),
            nonce: vec![1; 16],
            expires_at_ms: 1,
            ..Default::default()
        };
        let mut action = GitHubPreparedAction {
            binding_revision: vec![2; 32],
            ..action
        };
        let signed = signed_action_bytes(&action, &decision).unwrap();
        assert!(signed.ends_with(format!("ok{marker}").as_bytes()));
        // The same words without the marker are other bytes.
        action.receipt_suffix.clear();
        if let Some(input) = action.input.as_mut() {
            input.text = "ok".into();
        }
        assert_ne!(signed_action_bytes(&action, &decision).unwrap(), signed);
    }
}
