# Evidence audit: a batch file's arguments (T45) and the Windows stop request (T83), 2026-12-13

Scope (M1.5 "Windows process handling", agent-224's order, after agent-131 declined it): T45, "an argument to an agent whose program is a
`.bat` or `.cmd` ends the quoting and runs a second command" (CVE-2024-24576), and T83, "a stop request on Windows is forged or
swallowed" (M2.6). By agent-108, on WHITE (Windows 11 Pro 10.0.26300, a debug build of main's tip, 4081f31a2), in an export; nothing in
the tree changed. Read and probe. **No finding**, so no fix.

## T45: the arguments of a batch file

Read: `batch_command_line`, `resolve_batch` and `is_batch` in `crates/agora-platform/src/conpty.rs` against the standard library's rules
since Rust 1.77.2: `cmd.exe /e:ON /v:OFF /d /c ""<script>" args"`, every argument with a symbol or control character quoted, `"`
doubled, `%` split by `%cd:~,%`, a CR, LF or NUL refused before anything starts, a script path with `"` or a trailing `\` refused, and a
bare name looked up on `PATH`, never in the agent's folder. The start path for a held terminal is the same `start_terminal`.

Probe (an ignored test in the export, not kept): each argument below was given to a real `cmd.exe` running `run.cmd` (`@exit /b 0`) in a
scratch folder, and the folder was checked for `pwn.txt`, which only a second command (`&echo X>pwn.txt`) would make.

- **30 arguments, no `pwn.txt`:** `"&echo…&"`, `a"&…&"b`, backslash-quote forms (`\"`, `a\\"`), `^"`, `%PATH:~0,1%&…`, `!PATH!&…`, `|`, `>`, `<`,
  `^`, a lone `"`, `""`, `\`, a trailing `\`, `& echo…`, a space with quotes, and the look-alikes that a code page may fold to ASCII:
  U+FF02, U+FF06, U+FF05, U+FF5C, U+FF1E (full-width), U+201C and U+201D, U+00AB and U+00BB, U+2033, plus BEL, SUB, NBSP and an accented
  letter before the quote. All 30 gave exit 0.
- **Long arguments, no `pwn.txt`:** `a` repeated 8000 to 20000 times followed by `&echo X>pwn.txt`, `"&echo X>pwn.txt&"` or
  `%PATH%&echo X>pwn.txt`, 12 lengths around `cmd.exe`'s 8191-character limit. At 8000 the script ran (exit 0). From 8100 up `cmd.exe`
  refused the line (exit 1) and ran nothing, so the threat model's "a longer one fails rather than being cut" holds here, and a cut cannot
  leave a tail to run.

Not tried: the residuals the row already names (a script that turns on delayed expansion, uses `%*` or re-evaluates its own arguments
with `call` or `for /f`), a `.exe` that is a link to a `.cmd`, and a real agent's shim.

## T83: the stop event

Read: `make_stop_event`, `catch_stop_event`, `request_stop` in `windows.rs` and `kernel_object_labelled_below_medium` in `winconfine.rs`.
The event `Local\agora-stop-<pid>` has the owner-only descriptor; `request_stop` opens it for `EVENT_MODIFY_STATE` and `READ_CONTROL`,
refuses one labelled below Medium, and treats a label it cannot read as below Medium (fail closed), so the caller ends the process
outright, as before the stop event. A name taken first makes `make_stop_event` fail with `AlreadyExists` and the process catches no
request, which does not stop it from starting.

Run on WHITE (5 passed, 0 failed, none skipped): `a_confined_agent_cannot_set_a_stop_event_nor_take_its_name` (a real restricted token:
it cannot open the event to set it, cannot make an event, a mutex or an event of its own under that name, cannot make one under another
pid's name, and the owner then sets the event and a second `make_stop_event` is refused), `a_confined_token_cannot_end_a_normally_started_process`,
`a_process_that_catches_stop_requests_is_asked_not_killed` and its helper. So the row's measurement still holds on this Windows build:
a confined agent can take no name in the session's `Local\` namespace, which is also why a graceful stop cannot be swallowed in advance
by predicting a pid.

Limits, as the row says: a process of this user that is not confined can set the event, make it first, or end the process anyway. Nothing
read or run contradicts that.
