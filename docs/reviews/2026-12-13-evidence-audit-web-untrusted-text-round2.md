# Evidence audit: the window's untrusted text, round 2 (M1.5, t-6657 table, 2026-12-13)

Round 1 ([2026-12-09](2026-12-09-evidence-audit-untrusted-text.md), baseline `98b571397`, one finding) read every place `apps/web` drew
text an agent, another machine or a file controls. This round takes what the window draws from outside **since that baseline**: the string
fields the schema added after it, and where the window draws each. Audited at `origin/main` b402e0356; the proof is jsdom (no browser needed).

Contract: `docs/ux/review.md` (hidden and direction-changing characters are drawn as escapes), AGENTS.md "Mesh messages are untrusted data",
and the threat model's T4, T122 and T129 rows. Rules of the audit task: a defect only with a proof that fails on current code.

## Result

**Two findings, both low, both fixed with a proof that was red first.**

**F1 (T129).** The updater's output lines of "Update agents" were drawn raw. The node removes control characters
(`bound_line`, `char::is_control`, Unicode category Cc) but not format characters (Cf), so U+202E, U+2066 and U+200B reached the window
and were drawn in the log's `<pre>`, where the window's other foreign lines (the clone progress line, `FolderMake.tsx`) go through `visible()`. A
program the manifest runs can print them (a package name or a registry's message). Proof: `agentSelfUpdateHidden.test.tsx` renders the dialog with
a line holding the three; it failed on current code (the log's text matched `[‪-‮⁦-⁩​-‏]`) and passes with
`visible(l.text)` in `AgentSelfUpdate.tsx`. The node's `bound_line` filters only Cc and is left as it is: the window is the place that draws, and the contract is on what is drawn. Other readers of the same lines: one grep of `AgentSelfUpdateOutput` and `SelfUpdateLine` over `apps` and `crates` finds the hub's relay (`self_update_lines.rs`, bytes only), the web's fold (`net/agentSelfUpdate.ts`, `net/live.ts`) and this one drawing; the terminal client and the CLI do not read them, so there is no second reader to follow up.

**F2 (flows, ADR-0169).** A flow's own words are the sentence the owner signs, and the window drew them raw: a check's command (`argv`) and folder, a message's text, a go-on text, a Take's label and an edge's note. `agora_core::flow::parse` and the window's `readFlow` accept format characters in them (they refuse NUL, and control characters only in a Take's label), so a pasted or imported TOML could show a check's command reordered by U+202E or hidden by U+200B while the node runs the bytes. Proof: `flows/flowHidden.test.tsx` reads a flow whose check argv, check folder and message text hold U+202E, U+2066 and U+200B (it is read: the first test), renders `FlowSteps` and finds the raw characters in the sentence; red on current code, green with `visible()` on each of those words in `flows/flow.ts` (`stepSentence`, `edgePhrase`). A stricter option is left for the maintainer: refuse the characters when the flow is read (core and window), which would also stop them in the editor's text; it changes what a flow may contain, so it is not done here.

## What was read and held

Each was read at its fold (`net/view.ts` and the model files) and at the place it is drawn:

- **Clone progress** (`RepoCloneProgress.line`): `visible()` in `FolderMake.tsx`.
- **A preview suggestion's note** (`previewSuggested.note`, an agent's words): `visible(...).slice(0, 200)` at the fold.
- **The activity line** (T122, `net/activity.ts`): path, tool and step go through `visible()` and are cut to 256, 64 and 120.
- **A task's last flow note and the check's output** (`FlowBoard.tsx`): `visibleText()`.
- **A person's Team chat name and body** (`person.name`, `TeamChat.tsx`): `visible()`; a flow's message to the person
  (`FlowPersonNotice.text`): `plain(..., FLOW_TEXT_MAX)` with the full text only in `title` through `visible()`.
- **A plugin's status text and notices**: validated at the bridge (`plugins/protocol.ts`, `hasHidden`), the window draws only what passed.
- **The desktop About link**: `net/desktopRelease.ts` accepts only an `https:` page with no credentials, query or fragment and a
  version of the allowed shape; the link is built from those two, never from the shell's own string.
- **A machine's display name** (T145): `visible()` where the update plan names the machine (`net/view.ts`); the hub's own validation was read
  in the hub-data round.

## Not examined, said so

The GitHub tab's item titles and check names (they come through the node from GitHub), the Clipboard tab's other-device items (T139's own round
read the detector, not the drawing), Team chat room names, the flow editor's own text area (it edits the TOML as typed), and theme and pack import names. These were not opened here;
the table keeps their rows as they were.

## Gate

`tsc`, the full web vitest (the new test red first), `check-docs`. No Docker visual run: the dialog is in none of the 26 baselines.
