# Evidence audit: the window's untrusted text, round 3 (M1.5, 2026-12-13)

The five surfaces [round 2](2026-12-13-evidence-audit-web-untrusted-text-round2.md) said it had not examined. Same contract
(`docs/ux/review.md`: hidden and direction-changing characters are drawn as escapes wherever a person reads text to decide), same rule (a
defect only with a proof that fails on current code), audited at `origin/main` b402e0356. Each surface is a finding with its proof, or "read, no proof".

## Result: two findings, both low, fixed

**F3 (T139's drawing, the Clipboard tab).** A row's text (`ClipboardPanel.tsx`, `row.preview`) was drawn as it is, for the window's own
copies and for another device's item. A click pastes the raw text into a terminal, often an agent's, and the same characters in a program's
OSC 52 offer make the window refuse it (T106) because the person cannot see them. A copy the person selects from a program's output can hold
Tag characters (U+E0000 to U+E007F: invisible text an agent reads) or U+202E, and the row showed them as nothing or reordered. The row now
draws `visibleText(row.preview)`; the text pasted, copied and sent is the copy's own, untouched. Proof: `clipboardHidden.test.tsx` records
`npm test`, U+202E, three Tag characters and U+200B; the row's text matched the hidden class (red); now it shows the escapes, and the paste
call still receives the original bytes.

**F4 (Team chat channel names).** A channel is a row in the chat place's list (`ChatPlace.tsx`, `label={ch}`). Its name comes from the message's
`[#name]` prefix (read from the escaped body: fine) or from the message's `to`, which the mesh takes as any string starting with `#`
(`broker.rs`: only `starts_with('#')` is asked). `parseMailboxMessage` used `m.to` as it was, so an agent could name a channel with U+202E or
Tag characters and have the row draw them. Proof: `chatMailboxHidden.test.ts` (red for `to`, green once the name goes through `visible`; the
prefix path already held).

The parsed channel changes value (it now holds the escape), so every use was read: the chat place's list and its filter, the title of a channel
folder, the mailbox's thread grouping and its search text, and a local navigation key (`chan:...`, kept in this browser). No send, reply or mark-read path
reads it (the composer posts to a room or an agent by id), and the grouping stays consistent because the escape is deterministic.

## Read, no proof

- **The GitHub tab** (`ProjectGitHub.tsx`): titles `plain(.., 240)`, logins and refs `visible()`, links built from an `owner/name` that passes
  `/^[A-Za-z0-9._-]+$/` (never `.` or `..`) and numeric ids, checks drawn from an enum.
- **The flow editor's text area** (`FlowEditor.tsx`): it shows the TOML as typed, so a hidden character in a pasted flow is not visible in it.
  The sentence view beside it and in the signing step (`FlowSteps`) now draws them (round 2 F2), which is where the person decides; refusing
  them at read is decisions item 45. Not a separate defect.
- **Theme and pack import names**: `themeName` draws `visible(name)`, `themes/import/convert.ts` cleans a converted name, and a layout pack's names
  go through `clean` and `isUnsafe` (`themes/pack.ts`).

## Gate

`tsc`, the full web vitest (both new tests red first), `check-docs`. No Docker visual run: no baseline holds a hidden character, and the strings
are unchanged.
