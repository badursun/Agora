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

## Second look: the script on the shell frame, and what the pictures show

The script (`scripts/screenshots-visual-pass.mjs`) now waits for the shell's icon bar (`nav.shell-bar`) instead of the old frame's markers, has
one entry for each of the shell's ten places (desktop, both themes), a phone Home, and the Start window opened from the Agents place. A full
`--part static --audit` takes **62 of 82 shots**; the rest are known gaps, listed so nobody mistakes them for passes: the **Theme editor and
import on desktop** and the **plugin panel on desktop** (the old layout's panes; the shell reaches Theme and plugins another way), and the
phone's Tools menu (replaced by the bottom bar, whose "More" opens it). The palette and the plugin-grant dialog are taken by the full run.

Read by eye, desktop and phone, both themes (Home, Needs you, Agents, Board, Team chat, Changes, Usage, Machines, Office, Settings, Start
window, sign-in, the request card, the phone's Home and approval and changes and usage):

- **Fixed, with the contrast leads:** the request line in the side panel read "8 min ago· Lap…" (a flex item drops the space it starts
  with); and in the Light theme `Limit 97 %` (4.24:1) and the Agents list's selected row (4.38:1) missed 4.5:1. The commit says which token and
  the before/after ratios.
- **The audit's one "internal word", `Blocked`**, is the Board's column of tasks waiting on another task, a documented exception
  (`vocabulary.test.ts`: an agent's own state is never called blocked, a task's is). Not a finding.
- **Touch targets under 44 px on the phone** (the audit's `small`): the Terminal and Conversation switch on an agent's screen is 38 px high,
  the four frame-colour dots on a Machines card are 16 × 16, "Leave safe mode" is 16 px high, and a Settings "Off" button is 39 px wide.
  Listed in follow-ups, not changed here: each is a layout decision for its screen.
- **One audit hit that is not ours:** in the theme-import preview the imported theme's own comment colour (`$ npm test`, 3.94:1) is the
  imported theme's choice, shown as it would draw.
- **Matters of taste, for a person:** "Home" appears three times at the top of Home (bar, crumb and page title), a bare `/` before
  "workspaces" in a disk line, and "One old machine" for a collapsed section.
- **Words:** nothing else to change. The Start window's "Create a shared project identity" and "Clone a repository" are product terms in use.

## Turkish pass (`--locale tr-TR`, the places, Home, the request card, Start, Machines, Usage and Settings, both themes)

42 shots, read for length and words. Found and fixed (commit c3ab8caeb): the icon bar's Needs you label was cut to "Sizi bekle…"
(the bar used the panel's title; it now has a short name, "Bekleyen", under the icon and keeps the full one as hover and accessible name);
"Yeniden Başlat" in the middle of a sentence is "Yeniden başlat"; the phone's back link "Diğer sayfasına dön" took the Machines page's
title ("Makin…"), now "Diğer'e dön". Not changed, for a person:

- **"Bekleyen" or "Sıra sizde"** for the bar (the maintainer is asked; one line in `shell-place-needs-short`).
- **Durations read "15 min 0 s"** in Turkish, by design (`net/time.ts`: the unit marks are the same in every language).
- Plain-English words left inside Turkish text are names the product shows as they are (agent, folder and machine names, "Build server",
  "Codex"), and the demo data's own sentences ("Done. 3 files changed.").

## The terminal client's text (`locales/en/tui.ftl`, 1,149 lines), read as text

The same scan as the window's (visible text only, placeables and comments left out): no vocabulary slip. The hits are literal commands the
person is told to type (`agora hub login`, `agora node trust ...`), "fingerprint" where a person compares one (the same word the window uses),
"Task ID" for the board's id field, and "worktree" only as a selector's variable name. The screens themselves were not pictured: `app_demo` is an
interactive example that needs a real terminal (`cargo run -p agora-tui --example app_demo`), so reading its layouts is a by-hand step on a machine with
one, and Turkish length in a terminal (`AGORA_LANG=tr`) the same.

## Steps that remain, in order

1. **The three desktop gaps** above, once someone knows where the shell opens Theme and the plugin panel.
2. **The terminal client's layouts**, by hand on a machine with a terminal (English, then `AGORA_LANG=tr`).
3. **Any key a later read finds** goes in a batch of at most 20, each with `i18n-lint`, `agora-i18n`, the full web vitest, the Docker visual
   run and the e2e of every touched screen (the English reading found none; the Turkish one three, fixed in c3ab8caeb).
4. **By hand:** run the script's `--audit` before a release and after any change to the window's frame; the shot count in its last line
   (`N failed`) is the signal that it has gone stale again (docs/screenshots/README.md).
