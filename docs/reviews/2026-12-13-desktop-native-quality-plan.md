# The desktop app's native-quality gates: what exists, what is missing, what to do (roadmap M2.5, t-6635)

Date: 2026-12-13. Author: blackview/agent-225, a plan only: nothing here is built or run. Roadmap M2.5's first line says the desktop
stays the Tauri shell, **held to native-app quality** ([ADR-0099](../adr/0099-a-native-desktop-client-in-rust-on-gpui.md), closed
2026-11-22: the maintainer dropped GPUI, "everything must be as good as a native desktop app, in the Tauri interface"), and names five
things: a terminal that feels native, the OS's conventions, performance gates, an embedded browser, and checks on real devices. The
line gives no gate for any of them. This note gives each one a gate that can be checked, says which part of it exists (with the file
that holds it), what is still unmeasured, and the card that closes the gap.

Everything below was read from the files named; the numbers are theirs, not new measurements.

## What is already held

| Where | What it holds |
| --- | --- |
| [macOS run](2026-12-03-desktop-macos.md) (27 rows), [Windows run](2026-12-04-desktop-windows.md) (20 rows), [Linux run](2026-12-05-desktop-linux.md) (links, plugin frame, preview) | A hands-on checklist ([the macOS list](2026-12-01-macos-desktop-checklist.md): terminal, IME, scroll, copy and paste, menus, minimize, hide, full screen, quit, safe mode, notifications), run in the built app on the person's desktop with their OK. |
| [performance.md "The desktop app on macOS"](../design/performance.md) | Launch to first useful paint (cold 443 ms median, cached 420 ms, against 1.5 s and 500 ms), idle CPU (0.55%) and memory (413 to 510 MB) with one and six panes. |
| [performance.md "Measured on macOS and Windows"](../design/performance.md) | The node's footprint, echo and cold start on a Mac and on WHITE (Windows misses: node cold start 2 760 ms cold against 200 ms, keystroke echo 18.2 ms against 16 ms; tracked on #1150). |
| ADR-0048's amendments A to H | The page's few shell commands (notification, open in browser, zoom, title bar drawn over the page, the app's own version), each with its limits. |

The macOS run ended with the maintainer's own pass on 2026-12-05 (<kbd>⌘</kbd><kbd>W</kbd>, File → Close Window, <kbd>⌘</kbd><kbd>Q</kbd>,
notifications, an input method's confirming Enter, Help → Open in Safe Mode): no failures reported
([macOS run, "Still open"](2026-12-03-desktop-macos.md)). So card t-6634 (⌘W, ⌘Q and Close Window by a person) is already done by that
report; the three items still open there are listed under 2 below.

## The five gates

### 1. A terminal that feels native

**Gate.** Typing is never behind the screen: the keystroke to echo budget (docs/design/performance.md, section 1: **16 ms p95** on one
machine) holds **in the app**, on each OS, and the two figures the app adds to it, the first useful paint and the idle cost, stay inside
their budgets. A terminal also has to behave as the OS's own does for the inputs a person uses: an input method, dead keys, the emoji
picker, momentum scrolling, selection and copy, word-wise cursor keys (checklist rows 1 to 6).

**Held.** The checklist rows 1 to 6 on macOS and Windows (the dark theme and the input method on Windows still to do, see 2). Echo in a
real browser through the hub (performance.md, "Measured through the hub and a real browser"): 1.1 ms p95 on one machine, about 3.7 ms
over a LAN. The node's own echo on Windows, **18.2 ms against 16 ms**, is a known miss (performance.md, "Measured on macOS and
Windows").

**Missing.**
- Keystroke to echo and frame times **in the desktop app's webview** on each OS. The macOS section says it plainly: "Not measured:
  frame times in the app (the 'Many panes' figures are Chromium's), and a first launch after a reboot." WebView2 (Windows) and
  WebKitGTK (Linux) were never driven for it.
- The Windows echo miss (18.2 ms) has no owner or plan.
- Terminal checklist rows on **Linux**: none were run (the Linux note is links, the plugin frame and the preview only).

**Steps.** (D1) A measuring script the app can run itself (the macOS driver "is built in for local checks only and never committed"):
decide whether to commit a small, **off-by-default** measuring entry in the shell, or to drive the page from outside through each
webview's own debugging port (WebView2 has one; WebKitGTK has `WEBKIT_INSPECTOR_SERVER`; WKWebView does not without the shell's help).
This is the one choice in this plan that changes the shell's surface, so it is a **Decide** step (D1 below). (D2) Run it on macOS,
Windows and Linux for keystroke to echo, frame times with one and six panes, and a first launch after a reboot, and write the
numbers into performance.md. (D3) The Windows echo miss: find whether the 15.6 ms Windows timer tick is the cause (the table's own
guess) and either fix it in the node's ConPTY path or record it as accepted with the maintainer's word (ADR-0022: never relaxed
silently).

### 2. The OS's conventions

**Gate.** On each OS the app keeps what a person expects of a program of that system: its menu bar and its standard menus, the
standard window keys (close, minimize, hide, full screen, quit), the window's title bar, notifications that open the right place,
the file drag and drop onto a terminal and a chat, the system's text input, scroll feel, accessibility switches and the dark/light
setting. A row of a per-OS checklist is the unit; **every row has been run once on each OS, with a person's input where an agent's cannot
stand in**, and the report names the build.

**Held.** macOS: rows 1 to 27 run, the maintainer's pass included. Windows: rows 1 to 20 run, the first two screens in the light theme
only. Linux: only the links, the plugin frame and the preview.

**Missing** (from the runs' own "still open" lists and follow-ups.md):
- macOS: the candidate window's place for a real input method (rows 3 and 7), a file dropped from Finder on a terminal, a chat and
  another machine's pane (row 27), momentum on a real trackpad (rows 4 and 24 to 26), pane moves with a real mouse (t-3078), and the
  system's Reduce motion switch (t-3844 row 8). All need a person at the Mac.
- Windows: an input method (rows 3 and 7), notifications turned on (rows 16 to 18), the dark theme for rows 1 to 15, and B2 with the fixed
  page. The first and third are an agent's with the machine unlocked; an input method needs a person.
- **Linux: the whole terminal, chat, menu and notification checklist.** The app is a `.deb`/AppImage on Linux since 0.3.61 (ADR-0048 F)
  and nothing of rows 1 to 20 was run there. GNOME on Wayland (gmktec) is the machine that has it.

**Steps.** (D4) A Linux checklist: the same rows with Linux's keys (Ctrl+Shift+C/V, Super, Alt+F4), run on gmktec (GNOME, Wayland) by an agent
with the person's OK, plus an X11 session if the machine has one. (D5) The Windows rows left for an agent (notifications, dark theme).
(D6) The macOS and Windows rows that need a person (input method, Finder drop, trackpad momentum, Reduce motion), as one checklist for
the person at each machine; the macOS ones belong to the existing human cards for M2.5, this plan adds none of its own.

### 3. Performance gates

**Gate.** The budgets of docs/design/performance.md section 1 that concern a client: **first useful paint ≤ 1.5 s cold and ≤ 500 ms
cached**, switching an agent, project or tab in the window ≤ 50 ms, a terminal at 10 MB/s with 20 others still at 60 fps, a window
resume after a network flap in ≤ 2 s. Plus two the app adds: the app's own idle CPU and memory (no budget exists; a first number is
the macOS 0.55% and 413 to 510 MB, taken as the baseline, **not** a pass) and **the web bundle and binary sizes the build already
checks** (`scripts/check-web-size.mjs`, ADR-0022 Amendment A).

**Held.** The build's size gate on every `npm run build`. First useful paint on macOS in the app (443 ms cold, 420 ms cached: ok). The web
client's frame times with many panes in Chromium (performance.md "Many panes in a real browser").

**Missing.** First useful paint, tab switch and flood frame times **in the app on Windows and Linux**. The macOS idle numbers have no
budget to be judged against: the budget needs to be written (a number, from the three machines' measures, proposed to the maintainer).
Nothing runs any of it before a release: the desktop workflow builds the installers and does not measure.

**Steps.** D2 above measures them; (D7) once there are three machines' numbers, a **Decide**: a budget for the app's idle CPU and memory, with
the proposed numbers, and whether `desktop.yml` (run by hand, before a release) runs the measuring script on a hosted runner (noisy:
the script would report and not fail, as `bench.yml`'s footprint step does).

### 4. An embedded browser

**What the line means today.** ADR-0048 Amendment B (Accepted 2026-12-05, t-2321) decided that a preview does **not** show inside the app:
the app's page is `http://127.0.0.1:<tunnel>/`, the hub lets a preview in only on its own address, so the Preview pane in the app says
previews open in the person's browser and offers **Open Agora in the browser** (one shell command, a second at most every 2 s).
Decision 3 of that amendment: "Previews inside the app (the tunnel carrying the preview ports) wait until people ask for them." The
links, the plugin frame and the preview were run in the built app on all three systems with every row ok (follow-ups.md,
"Real clicks on the desktop app's links").

**Gate.** None to build: the line is decided as it stands. What a person gets (the Preview pane saying where to go and a working button)
is held and run on all three systems.

**Missing.** Two small human checks on real clicks: on Linux, L1 to L4 and B1/B2; on Windows, B2 with the fixed page and B1 in the dark
theme (follow-ups.md). If people ask for previews **inside** the app, that is an ADR-0048 Amendment (the tunnel carrying the preview
ports), a new decision, and **not part of this plan**.

**Steps.** None new; the two checks are in D4 and D5. The roadmap line should say "previews open in the browser (ADR-0048 B), the app
does not embed one" so that nobody reads it as unbuilt.

### 5. Checks on real devices

**Gate.** Each release candidate's installer is installed and started on a real machine of each OS, a person (or an agent with the person's
OK) signs in to a hub, opens a terminal and a chat, and the four things above hold on **that** installer, not a debug build. Today
every run above was a debug build or an ad hoc signed build of `main`.

**Held.** The runs above, on a Mac (M4), WHITE (Windows 11) and gmktec (Ubuntu 26.04, GNOME on Wayland).

**Missing.** A run **of a release installer** (the NSIS, the DMG, the `.deb`): ADR-0048 F publishes them with `.sha256` and the release key's
`.sig`, and `install.sh --desktop` verifies them, but nobody has installed one and run the checklist on it. And the signed build of
roadmap M2.12 is a different artifact again: it changes what Gatekeeper and SmartScreen say, and the checklist must be repeated on it
(t-6666, "one signed release checked on both").

**Steps.** (D8) After the next release, one run of rows 1 to 20 on each OS from the published installer (a human-led run, an agent writing
it down), then repeated on the first signed release (t-6666).

## Steps, as cards

The board was full (`board.full`) when this was written, so no card could be made and **none has an id yet**; an id written here before the
board took the card would be a guess. Each step below is one card, to be made with the label `plan-1212` when the board has room, with
this note as its detail's source. Order: D1, then D2; D3, D4, D5 need nothing before them; D7 needs D2; D8 waits for a release.

| Step | What | Gate | Machine | Size |
| --- | --- | --- | --- | --- |
| D1 | **Decide:** how the app is measured: a committed, feature-gated measuring entry in the shell (recommended: one mechanism that means the same on all three webviews, off in a release build), or each webview's own debugging port from outside (macOS has none), or not at all | decision | any | S |
| D2 | Measure keystroke to echo, frame times (1 and 6 panes, and one terminal at 10 MB/s), first useful paint, idle cost and a first launch after a reboot in the app on macOS, Windows and Linux; write them into performance.md | needs D1 | mac, WHITE, gmktec | M |
| D3 | The Windows keystroke echo miss (18.2 ms against 16 ms): find the cause (the table's guess is the 15.6 ms timer tick), fix it or record it as accepted with the maintainer's word | none | WHITE | M |
| D4 | The checklist on Linux (rows 1 to 20 with Linux's keys), GNOME on Wayland, and X11 if the machine has one | person's OK | gmktec | M |
| D5 | The Windows rows left for an agent: notifications turned on (16 to 18), the dark theme for rows 1 to 15, B1 and B2 | person's OK | WHITE | S |
| D7 | **Decide:** a budget for the app's idle CPU and memory, and whether `desktop.yml` measures (report only) | decision, needs D2 | any | S |
| D8 | One run of rows 1 to 20 on each OS from a published installer, then again on the first signed release (t-6666) | human-led, after a release | mac, WHITE, gmktec | M |

D6 (the rows that need a person: an input method, a Finder drop, trackpad momentum, Reduce motion) is not a card: they are the existing
human items of M2.5 and in follow-ups.md. Card t-6634 can be closed: its checks were reported done on 2026-12-05.

## What this plan does not decide

- Previews inside the app (ADR-0048 B decision 3), and any change of the Tauri shell to a native one (ADR-0099 closed it).
- Budgets that do not exist yet: they are proposed in D7 once there are numbers, never invented here.
