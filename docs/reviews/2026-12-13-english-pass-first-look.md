# The English pass over the window (roadmap M4.3, t-6672): a first look, and what stops the rest

Date: 2026-12-13. Author: blackview/agent-225. This is the first of the card's steps, not the pass: the visual-pass script that makes the
screenshots is out of date, so most of today's screens could not be looked at. What was checked, what it found, and what remains.

## What was run

1. **A scan of `locales/en/web.ftl`** (5,609 lines; the visible text of every message, comments and `{ placeables }` left out) for words
   the UI vocabulary table ([visual-language.md](../ux/visual-language.md)) avoids or that `vocabulary.test.ts` does not look for. The
   test looks for hub, node, worktree, lease, mesh, approval and blocked; the scan looked for host, server, computer, repo, repository,
   checkout, clone, ticket, issue, bot, session, process, service, daemon, supervisor, adapter, protocol, socket, payload, handshake, schema,
   epoch, serial, quorum, capability, fingerprint, token, hash, JSON, TOML, standby, task and run ids, and ADR numbers.
2. **`scripts/screenshots-visual-pass.mjs --part static --audit`** on `adab9d680`'s successor (the demo window and the Settings pages on
   demo data, no hub), with its audit of internal words in visible text and in controls' names.
3. **The pictures that script did take**, read by eye: the approval screen (phone), Settings and Machines (desktop, dark), Usage and
   the changes view (phone, dark).

## What it found

- **The scan found no vocabulary slip to change.** Every hit is a real concept the person meets, in the word the product uses for it:
  *server* in "MCP server" (something the person adds), *repository* and *clone* in cloning a repository from GitHub, *service* for the
  operating system's service, *host name* for a machine's own name, *JSON* and *TOML* as file formats the person pastes or edits, a
  *fingerprint* and a *token* as the things a person compares or creates. *Device* (203 uses in visible text) is the person's own browser or phone with its
  key, not a Machine; it is the word the vocabulary table keeps for that.
- **"Standby machine"** ("Standby machine: up to date" on a machine's card) is a label chosen on purpose for the hub-takeover feature
  (main-window.md says people are told "standby" there but not "grant" or "serial"). It is a product choice, so it is not changed here;
  if it is to become plain language, that is a decision (a card, not an edit).
- **The audit found no internal word** in the 28 shots it made (`words: []` in each).
- **Read by eye**, nothing to change in the five pictures: *Needs you*, *Review and decide*, *wants to change a file*, *Tokens used*,
  *Time since start*, *By machine*, *Whole file*, *Add a machine*, *Back to Home*. Two small things only a person can call:
  the disk line shows `/ · workspaces 12 GB` (a bare `/` before the product word), and a collapsed section is called "One old machine"
  ("old" may read as "offline"). Both are matters of taste, listed, not changed.

## What stops the rest

The script was written before the window shell. **34 of its 62 shots failed on timeouts**: `.fleet-summary`, `[data-layout-root]`, the old
pane layout and the Ctrl+K palette (`files`, `palette`, `plugin-panel`, `plugin-grant`, `theme-editor` and `theme-import` on desktop,
`phone-more`). So Home, an agent's header and panes, the shell bar's places, Flows, Team chat, the Clipboard and the palette, which are
what changed since the 2026-11-26 pass, are exactly the screens it cannot take today. Reading them is the pass; the script has to
take them first.

## Steps that remain, in order

1. **The script on the shell frame** (test tooling, no product code): the selectors of the failing screens, the palette through the
   shell's own opener, and the places the shell adds (Flows, Team chat, Clipboard, Usage, the Agents list, the start window), for both
   themes at 1440 × 900 and 390 × 844. About an hour; its `--audit` then covers them.
2. **Read every shot** against the glossary and the vocabulary table; write the findings as a dated note, in the form of the 2026-11-26 one.
3. **Fix `en` keys in batches of at most 20** (tr follows the meaning), each with `i18n-lint`, `agora-i18n`, the **full web vitest**, the
   Docker visual run and the e2e of every touched screen.
4. **The terminal client's views** (`locales/en/tui.ftl`, 1,149 lines), read the same way; its screens come from `app_demo`.
