# 0193. A leader's questions reach the owner on Telegram, and a reply answers them (fork, extends ADR-0187)

Status: Proposed
Date: 2026-12-16

## Context

ADR-0187 gave agents `ask_person`. The question waits in the window's questions inbox until the owner answers it there. The owner
(2026-12-16) is often away from the window while the agents work for hours. They want a Telegram channel with these properties:

- only **leaders** ask through it;
- a reply to the question's Telegram message goes back to that leader as the answer;
- the bot token and the owner's own Telegram user id are entered in Settings;
- the bridge lives on the **hub**, so the leaders of every machine use it through the hub.

The hub already makes outbound HTTPS requests of this kind: ntfy and webhook notices (`agora-hub::deliver`, ADR-0051). It already keeps
the owner's notification addresses in `<hub dir>/notify`. It already knows each agent's team role (`view.teams`, ADR-0155) and every
open question (`Snapshot.person_questions`).

## Decision (proposed)

1. **Settings, owner only, on the hub.** Settings › Notifications gets a **Telegram** section with:
   - **On / Off**;
   - the **bot token**: write only; after saving, the window shows only that a token is set and its last four characters;
   - the owner's **Telegram user id**, a number;
   - **Send a test**;
   - the bridge's last state in words: working, the token was refused, Telegram is unreachable.

   The hub keeps the settings in `<hub dir>/telegram`, owner-only (0600) and written whole, like `notify`. The token never goes back to
   a window, a node, a log or the audit line.
2. **Schema (append-only; hub commands, owner only):**
   - `TelegramSettingsSet { enabled, bot_token, owner_user_id }`: an empty `bot_token` keeps the saved token.
   - `TelegramSettingsGet {}`, answered by `TelegramSettings { enabled, token_set, token_hint, owner_user_id, state }`.
   - `TelegramTest {}`.
   - The hub capability `hub.telegram.v1`. An older window does not show the section. Nothing reaches a node.
3. **What goes out.** The hub sends each new open question whose agent is its project's **leader** (the team role the hub already
   shows on the agent's row) to the owner's private chat with the bot (`chat_id` = the user id). The message is plain text with no
   formatting mode, cut to Telegram's 4096 characters, and holds:
   - the project, agent and machine;
   - the card's title;
   - the question;
   - why it is asked;
   - a last line: "Reply to this message to answer."

   Its words come from `locales/` in the owner's language, like the hub's other notices. The hub keeps which Telegram message is which
   question (node, agent, question id) in `<hub dir>/telegram-sent.json`. A question answered or withdrawn elsewhere is dropped from
   it, and the bot replies to that message once: "Answered in Agora" or "Withdrawn".
4. **What comes back.**
   - The hub long-polls `getUpdates` (50 s) on a thread of its own and keeps the update offset in the same file.
   - It takes only a text message in the private chat, from the configured user id, that replies to a message it sent for a question
     that is still open.
   - It answers that question exactly as the window's inbox does: a `PersonQuestionAnswer` routed to the agent's node, with the hub's
     owner as the person. So the leader gets an unread message that wakes it, and `my_questions` shows the question answered.
   - Anything else is ignored. If it is a message from the owner, the bot answers once: "Reply to a question's message to answer it."
   - Each answer is a line in the hub's audit log (project, agent, question id; never the token).
5. **The network.** The hub talks only to `https://api.telegram.org`, with the system's root certificates, through `deliver`'s bounded
   client. It needs no new crate and opens no inbound port (no webhook). If the token is refused (401), the bridge stops and Settings
   says so. If Telegram is unreachable, it retries with a backoff of up to 5 minutes. The hub never stops or slows down because of it.
6. **What an answer is.** It is the owner's text to the agent, as in ADR-0187. It grants nothing: no approval, no policy change, and no
   start can be given through Telegram. ADR-0020 stays: sensitive actions still need the owner's signed approval in a window.

## Consequences and checks

- The invariant "the hub stores references, never API keys or tokens" is about agents' and providers' secrets. The bot token is the
  owner's own credential for their own notification channel, as the webhook addresses in `notify` already are. This ADR records that
  exception for this fork; the threat model gets a row. Whoever controls the owner's Telegram account can answer the leaders' open
  questions; that is the owner's account, and the answer stays untrusted text to the agent.
- Tests:
  - the settings file (0600, token never in a `TelegramSettings` or the audit line, an empty token keeps it);
  - which questions go out (leaders only, open only, once each);
  - a reply from another user, another chat, or to an unknown or closed question is ignored;
  - a valid reply becomes the `PersonQuestionAnswer`;
  - a refused token stops the bridge;
  - a fake Telegram server (local HTTP) drives `getUpdates` and `sendMessage`;
  - the Settings section in both themes.
- Docs: `docs/specs/protocol.md` (the messages and the capability), `docs/ux/settings.md`, the threat model row, a changelog fragment.
