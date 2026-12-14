# 0186. Conversation coverage for terminal agents

Status: Accepted
Date: 2026-12-14

## Context

ADR-0168 supports three session formats. Other terminal agents may offer a different structured record or no record at all. The person wants a predictable way back through the session for every agent. Redrawing a terminal can erase or duplicate text and does not establish who said it.

## Decision

Offer a Conversation destination for each running terminal agent. Prefer ADR-0168 file replay and live updates. Extend the manifest reader registry for each additional documented format only after fixture tests prove run binding, ordering, redaction, paging and rotation. Support a negotiated adapter event source for tools with a conversation API. Retain the same watch scope, audit and bounded processing as file readers.

For tools without either source, offer a clearly labelled terminal history view of the existing authorized scrollback, with search, a live return and an explicit indication of truncation. Never infer authors, messages or approvals from screen content. A full-screen tool with no retained history gets an explanation and a return to the live terminal. No raw terminal recording, additional retention or viewport detection. Sending stays on the existing authorized path.

## Consequences

This extends ADR-0168's view eligibility. Adapter events require explicit schema approval. Before implementation, agree on the fallback and supported formats. Verify watcher permissions, redaction, disconnected machines, alternate screens, long sessions, reconnect and zero changes to terminal size or agent lifetime across view switches. Benchmark against ADR-0022 and require independent review.
