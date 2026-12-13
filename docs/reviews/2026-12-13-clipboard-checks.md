# The private clipboard's checks before default-on (ADR-0164, t-6788)

Status: agent half done on Linux (2026-12-13, gmktec, agent-41); the Paste matrix (a person on each OS) is open.
Card: t-6788 (plan-1212, from the ADR sweep 0100–0176, `docs/reviews/2026-12-12-adr-sweep-0100-0176.md`).

## Why this exists

ADR-0164 (Accepted 2026-12-09) says the clipboard is **off by default** (decision 3) and lists the checks to run **before enabling
it** (section "Verification before enabling"). Commit `7093bde4d` (2026-12-10, "enable the private clipboard by default") removed the
hub's gate (`clipboard::available()`, the `AGORA_TEST_CLIPBOARD=1` switch) and the decision-3 amendment of 2026-12-11 (t-6188) made
ordinary copies go to the person's enrolled devices by default. No review recorded the checks. This document records what was
checked, how, and what is still open. It changes no ADR text: the amendment for the lead is at the end.

The three groups of checks in the ADR, and where each stands:

| ADR check | Agent half (Linux, 2026-12-13) | Person half |
| --- | --- | --- |
| Windows, macOS and Linux: text copied outside the window is added and used in a second window on another device, through a remote terminal and an agent draft; a browser that needs native Paste | Linux, headless Chromium 1255: **pass** (below) | **Open**: the matrix, each OS |
| Two users, a hub administrator as another person, an unenrolled device, a revoked device, a mesh identity, a sandboxed plugin get nothing; expiry, oversize, request replay | **Pass**, with the one test per refusal below | none needed |
| Switching the focused agent or revoking typing during a request cannot send bytes to another terminal; refresh, reconnect, sign-out, older windows with no capability | Pane switch, refused paste and typing grant: **pass** (`e2e-private-clipboard`: no terminal bytes before confirmation or after a switch, no typing grant requested; and the web unit tests). Reconnect, sign-out, older window: **not checked**, see "Gaps" | **Open**: part of the matrix |

## Automated checks

### The hub (one test per refusal, t-6788 step 1)

Before this card the hub had three clipboard tests in `crates/agora-hub/src/clipboard.rs`:
`only_a_persons_enrolled_devices_get_their_own_wrapped_key` (another person's list and take, an unenrolled device, a revoked device,
a replayed command), `replay_after_eviction_preserves_the_original_lifetime` and `expiry_and_clear_are_independent_of_client_clock_and_retries`
(expiry at `TTL_MS`, an oversized body, a replayed item id, a stale clear). Those exercised the shelf and a few paths of `command`;
the refusals that happen **before** the shelf (the signed proof, the size of the whole command) and the shelf's other limits had no
test of their own.

New: `every_refusal_is_seen_at_the_command_and_leaves_the_shelf_as_it_was` runs each of these through `Clipboard::command` (the code
the hub's command stream calls for a person's window) and asserts the **error code**, then asserts that nothing changed (no item, the
same clear generation, the same membership), and last that a well-formed put is accepted, so the refusals are not a shelf that takes
nothing:

| Refusal | Error code |
| --- | --- |
| another hub's audience in the proof | `auth.forbidden` |
| a proof older than `PROOF_TTL_MS` (120 s) | `auth.forbidden` |
| a proof from the future (more than `CLOCK_SKEW_MS`, 30 s) | `auth.forbidden` |
| no proof | `auth.forbidden` |
| another person's device (a different user, same device name and a valid signature) | `auth.forbidden` |
| another device's key signing under this device's name | `auth.forbidden` |
| a device registered but never enrolled in the clipboard | `auth.forbidden` |
| a device the person revoked | `auth.forbidden` |
| a command over `MAX_COMMAND_BYTES` | `auth.forbidden` |
| an oversized preview, an oversized sealed key, more than `MAX_RECIPIENTS` recipients | `protocol.invalid_message` (`clipboard.item`) |
| a stale membership revision | `protocol.invalid_message` (`clipboard.membership_revision`) |
| a stale clear generation | `protocol.invalid_message` (`clipboard.clear_generation`) |
| a signed command sent twice (replay) | `auth.forbidden` |

The test was green on its first run, so it was checked by **mutation**: each guard below was switched off in the production code, one at
a time, and the test had to go red.

| Guard switched off | Result |
| --- | --- |
| audience check | red: "another hub's audience was accepted" |
| old-proof check | red |
| future-proof check | red |
| command-size check | red |
| nonce (replay) check | red |
| stale clear generation | red |
| stale membership revision | red |
| preview limit | red |
| `revoked_ms = 0` in the device lookup | **green** (shadowed, see below) |
| `valid_device_id` | **green** (shadowed) |
| the `user_id` of the device lookup | **green** (shadowed) |

The three green mutants are not holes in the test: each of those guards is **also** covered by the enrolled-device check that runs
after it (a revoked, unknown or another person's device is not in the person's enrolled set, and a revoke deletes its
`clipboard_members` row, `devices.rs`), so switching one off alone changes no outcome. That is defence in depth working; it means the
test cannot tell the layers apart, and it is not claimed to.

Other refusals, and where they are:

- **A hub administrator signed in as a different person, a member or viewer.** The command is answered for `who.user` whatever the role
  (`server/commands.rs`, the `Clipboard` branch); there is no owner path to another person's shelf. The "another person's device" row
  above is that case: an owner is a person whose devices these are not.
- **A mesh identity or an agent.** A node never receives a clipboard command: it is refused as unsupported (`control/mod.rs`, in the list
  of hub-only commands), and the mesh has no clipboard tool (`grep -ri clipboard crates/agora-mesh docs/specs/mesh-tools.md` finds none).
- **A sandboxed plugin.** The clipboard is not among the capabilities a plugin can be given: `apps/web/src/plugins/capabilities.ts` is a
  closed list. New: `apps/web/src/plugins/capabilities.test.ts` keeps it so (red when a `clipboard.read` is added to the list, checked).
- **A command that names a node** (`target_node` set) is refused as `protocol.invalid_message` (`server/commands.rs`); no test of its
  own (listed under "Gaps").

### The window (existing tests, listed)

`clipboardTarget.test.ts` ("checks again at the paste: a target that left the page or refuses takes nothing", "pastes through the
target's own paste", "leaves out a target that is hidden or gone"), `clipboardCrypto.test.ts`, `clipboardTransport.test.ts` (signs the
published wire fixture), `clipboardDialog.test.tsx`, `TerminalPaste.test.tsx`, and the Rust fixtures in
`crates/agora-protocol/tests/clipboard.rs`.

### Real browser runs (Linux, gmktec, 2026-12-13, headless Chromium 1255, hub and node from `adab9d680`)

| Script | Result |
| --- | --- |
| `scripts/e2e-private-clipboard.mjs` (two independent browser profiles, one hub, one fake agent) | **pass**: independent profiles, matched enrollment, encrypted transfer, draft and remote terminal paste, confirmed terminal offer with source, clear |
| `scripts/e2e-clipboard-tab.mjs` | **pass**: a copy goes to the other device on its own and pastes into its terminal; a secret only by its Send; Remove is local; sending off keeps copies here |
| `scripts/e2e-window-clipboard.mjs` (a copy gesture on an HTTP and an HTTPS origin, then a native Paste) | **was broken**, fixed here, then **pass** on both origins |

The last one was a **test-tooling fault, not the product**: since 2026-12-11 (`7f33eb47e`) `apps/web/src/net/clipboard.ts` imports
`./clipboardTarget` and `./copyHistory`, and the script served the page only that one module, so the page's script never ran (the
output element stayed empty and `waitForFunction` timed out). The script now serves two small stubs for those two modules (what it
checks is the browser's own copy and native Paste). Red before, green after.

WebKit: `E2E_ENGINE=webkit` does not run on gmktec. Playwright wants `webkit-2370`; the installed `webkit-2388` launches and closes at
once ("Target page, context or browser has been closed"). It was not fixed here (no download, per the machine rules), and in any case
Playwright's WebKit is not Safari. **Safari is a person's row.** Firefox has no harness here either.

## The Paste matrix (a person on each OS)

Each row needs one person, two windows on **different devices** of the same account (the second window can be the same machine in a
second browser profile only for a first look; the ADR asks for different devices). Steps for every row:

1. In both windows sign in as the same person, open **Clipboard**, and enrol the device (the first device enrols itself; approve the
   second from the first).
2. In a **plain app outside Agora** (a text editor, a notes app) copy a line with a non-ASCII character and a second line. In window A,
   use **Add copied text** (a browser that needs native Paste asks for it: press the browser's own Paste in the field).
3. In window B, the item is listed. **Paste here** into (a) an agent's draft box and (b) a remote terminal pane. Check the text is
   exactly what was copied, including both lines and the character.
4. In window B copy something inside Agora (the copy key); check window A lists it within a few seconds and **Paste here** works there.
5. Revoke the second device in window A; check window B no longer lists items and a Paste does nothing.

Write **pass**, **fail** and a one-line note. A fail becomes a card (`plan-1212`, label `clipboard`) before the row is closed.

| OS | Window A | Window B | Add copied text | Draft paste | Remote terminal paste | Revoke | Who, when |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Linux | Chromium (Playwright, headless) | Chromium, second profile | pass: the script fills the "Paste text to share" field itself; the browser's own copy and native Paste are `e2e-window-clipboard` (HTTP and HTTPS) | pass | pass (and a switch of panes, a refused paste and a missing typing grant send no bytes) | not run in a window (the hub test covers it) | agent-41, 2026-12-13 (scripts above, one machine) |
| Linux | Firefox | Chromium on another device | | | | | |
| Linux | desktop app (webview) | Chromium on another device | | | | | |
| macOS | Safari | Chrome on another device | | | | | |
| macOS | Chrome | Safari on another device | | | | | |
| macOS | desktop app (webview) | Chromium on another device | | | | | |
| Windows | Edge | Chrome on another device | | | | | |
| Windows | Firefox | Edge on another device | | | | | |
| Windows | desktop app (webview) | Chromium on another device | | | | | |

The first row is machine-run on one device with two profiles and a script-filled field, so it covers the code path and not "different
devices" or the OS clipboard of a person's own apps; it is there so nobody re-runs it by hand, and the rows below it still need a person.

## Gaps found (cards for the lead to create or accept)

1. **A command that names a node** is refused in `server/commands.rs` with no test. One hub integration test (`tests/server.rs`) that
   sends a `Clipboard` command with `target_node` set and a second that sends it as a viewer and a member (it must be answered for
   that person's own shelf, never another's). Size S.
2. **Reconnect, sign-out and an older window with no capability.** The ADR lists them; no test names them. After 7093bde4d the hub
   advertises `clipboard.v1` to every window, so an older window simply never uses it, but this is by structure and not tested. Size S–M
   (web: a window that signs out drops its keys and its shelf list; hub: a reconnect asks for a fresh challenge).
3. **The shelf is in memory** (`Shelf`, "Clipboard items never enter SQLite", `store.rs`): a hub restart drops it. That is the design
   (T-rows in the threat model); nothing to check, noted so the Paste matrix does not count it as a failure.
4. **WebKit on gmktec** cannot launch (above); a person's Safari row stands in.

## For the lead: the amendment ADR-0164 needs

Proposed text (the lead changes the ADR and its status; this document does not):

> *Amendment (2026-12-13, t-6788):* The clipboard has been available by default since 2026-12-10 (`7093bde4d`), which removed the
> hub's `AGORA_TEST_CLIPBOARD` gate that "Verification before enabling" stood behind. The verification was run afterwards and is
> recorded in `docs/reviews/2026-12-13-clipboard-checks.md`: the hub's refusals (a signed proof's audience, age and signature, another
> person's or a revoked or unenrolled device, a replayed or oversized command, a stale membership or clear) each have a test; a plugin
> has no clipboard capability, a node and the mesh have no clipboard command; a real browser run on Linux passes. The Paste matrix
> on macOS and Windows and in Safari, Firefox and the desktop app's webview is open in that document, and a failing row reopens decision 3.
