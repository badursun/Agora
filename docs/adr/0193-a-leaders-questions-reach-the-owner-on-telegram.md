# 0193. A leader's questions reach the owner on Telegram, and a reply answers them (fork, extends ADR-0187)

Status: Accepted
Accepted: 2026-12-16 (the owner: "her makinenin kendi botu ... planla düzenle, başla")
Date: 2026-12-16

## Context

ADR-0187 gave agents `ask_person`. The question waits in the window's questions inbox until the owner answers it there. The owner
(2026-12-16) is often away from the window while agents work for hours, and wants these questions on Telegram:

- only **leaders** ask through it;
- a reply to the question's Telegram message goes back to that leader as the answer;
- the bot token and the owner's Telegram user id are entered in Settings.

A first draft put the bridge on the hub. The owner then noted that their hub is a laptop that is sometimes closed, and a machine that
is always on (minipc) would go silent with it. So the bridge belongs to each **machine**, as the questions already do: each node keeps
its own questions in `<data>/person-questions.json` and answers them itself (ADR-0187). This also keeps the invariant that secrets
never leave the node.

## Decision

1. **One bot per machine, on the node.**
   - Each node that the owner turns it on for runs its own Telegram bot (made with @BotFather).
   - Telegram gives a bot's updates to one reader at a time, so a token is used by one machine only.
   - The node needs no hub for any of this. With its hub away it still sends its leaders' questions and takes the replies.
2. **Settings, owner only, per machine.** The machine's page in the window (Machines › machine) gets a **Telegram** section with:
   - On / Off;
   - the **bot token**: write only; after saving, the window shows only that a token is set and its last four characters;
   - the owner's **Telegram user id**, a number;
   - **Send a test**;
   - the bridge's state in words: off, not set up, working, the token was refused, Telegram is unreachable.

   Storage on the node:
   - The token goes into the node's secret store under `TELEGRAM_BOT_TOKEN`, the store `agora node secret set` writes (ADR-0084), so
     it can also be set on the machine itself without the window.
   - The rest goes in `<data>/telegram.json`, owner-only and written whole.
   - The token never goes back to a window, a log, an event or the audit line.
   - When typed in the window, the token passes once through the hub inside the signed command, and the hub keeps none of it.
3. **Schema (append-only; node commands, unscoped owner only; capability `node.telegram.v1`):**
   - `TelegramSettingsSet { enabled, bot_token, owner_user_id, language, authorization }`: an empty `bot_token` keeps the saved token.
   - `TelegramSettingsGet { authorization }`, answered by `TelegramSettings { enabled, token_set, token_hint, owner_user_id, state }`.
   - `TelegramTest { authorization }`, answered by `TelegramSettings` after a test message.
   - Each is signed by the owner's device under `directory-action-v1`, with the operation `telegram` and an empty path.
     - For a get the kind is `read`; for a test it is `test`.
     - For a set the kind is the lowercase hex SHA-256 of the v3 signed list [enabled bit, owner user id, language, the token's
       SHA-256 hex or empty]. So a hub can neither swap the token for its own bot nor change the user id.
4. **What goes out.** The node sends every open question of an agent that is its project's **leader** (the node's mesh `leaders_of`,
   which also knows a shared project's leader from the hub's kept team statement) to the owner's private chat with the bot.
   Amended 2026-12-17 (the owner): the leader by role counts, whether or not its role is bound to its current run (a node restart
   or a new session leaves it unbound); on a shared project the hub still names only a bound leader.
   - The message is plain text with no formatting mode, cut to Telegram's 4096 characters.
   - It holds the machine, the project, the agent, the card, the question and why it is asked, then "Reply to this message to answer."
   - Its words come from `locales/<lang>/notify.ftl` in the language the window sent (the machine's own when none).
   - The node keeps which Telegram message is which question in `telegram.json`.
   - A question answered elsewhere (the window) or withdrawn is dropped from it, and the bot replies to that message once with
     "Answered in Agora" or "Withdrawn".
5. **What comes back.**
   - The node long-polls `getUpdates` (50 s) on a thread of its own and keeps the update offset in `telegram.json`.
   - It takes only a text message in the private chat, from the configured user id, that replies to a message it sent for a question
     that is still open.
   - It answers that question as a window's answer does: a person's message `q-N: …` to the agent, which wakes it, and the question
     is closed as answered by `telegram:<user id>`.
   - The bot then replies "Sent to <agent>".
   - Anything else is ignored. If it is a message from the owner, the bot answers once: "Reply to a question's message to answer it."
   - The node's log names each answer (agent, question id), never the text or the token.
6. **The network.**
   - The node talks only to `https://api.telegram.org`, with the system's root certificates, through the bounded HTTPS client the
     node already has (`ureq`, ADR-0141). It needs no new crate and opens no inbound port (no webhook).
   - Sending runs on its own thread and never waits for the long poll, so a new question goes out within about two seconds.
   - A refused token (401) stops the bridge until the settings change, and the state says so.
   - If Telegram is unreachable, the node retries with a backoff of up to 5 minutes and never slows down anything else.
7. **What an answer is.** It is the owner's text to the agent, as in ADR-0187, and it grants nothing: no approval, policy change or
   start can be given through Telegram. ADR-0020 stays.

## Consequences and checks

- Whoever controls the owner's Telegram account can answer the leaders' open questions on the machines whose bots it reaches. That is
  the owner's own account, and the answer stays untrusted text to the agent. The threat model gets a row.
- Tests:
  - the signature (a swapped token or user id is refused);
  - the settings file and secret (the token never in `TelegramSettings`, an empty token keeps it);
  - which questions go out (leaders only, open only, once each);
  - a reply from another user, another chat, or to an unknown or closed question is ignored;
  - a valid reply answers and wakes;
  - a refused token stops the bridge;
  - a fake Telegram API drives the loop;
  - the machine page section in both themes.
- Docs: `docs/specs/protocol.md`, `docs/specs/mesh-tools.md` (ask_person), `docs/ux/`, the threat model row, a changelog fragment.
