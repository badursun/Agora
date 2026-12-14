# PowerShell 7 under Windows agent confinement (t-6237)

WHITE, Windows 11 Pro build 26300, 2026-12-11. The installed Agora v0.3.67 executable is the test target
(`v0.3.67`, `3b405a8fb43ef708266589495a3fc286aac45134`). Decision 3(c) in
[decisions.md](../backlog/decisions.md) makes the confined Shell switch conditional on PowerShell 7 starting.

## Measurement

The probe ran from a synthetic agent manifest in a disposable `AGORA_HOME` with a loopback hub and node.
The node used `sandbox = worktree` and `AGORA_WINDOWS_CONFINEMENT=1`. The D: fixture could not be labelled
for confinement, so the measured fixture ran in a fresh directory under Local AppData on C:. The agent
started `cmd.exe /d /c probe.cmd` in the fixture. `whoami /groups` recorded Low Mandatory Level
(`S-1-16-4096`). The batch redirected each probe's output and saved its exit code. The run did not change
the live node, machine policy, PowerShell installation or registry permissions. Both disposable nodes and
hubs were stopped after use.

Every PowerShell launch used `-NoLogo -NoProfile -NonInteractive -Command` with a literal output marker.
The published [PowerShell v7.7.0 Windows x64 ZIP](https://github.com/PowerShell/PowerShell/releases/tag/v7.7.0)
matched SHA-256 `7C74E03B20A75B59715847439D046A6214B1863EE79B187872980F139BB4A05F` before extraction into
the fixture. The Store and extracted builds both printed the marker under the normal user token.

| Launch from the confined agent | Result |
| --- | --- |
| Store alias (`pwsh.exe` on `PATH`) | `where` found no executable. `cmd` returned 9009. |
| Store package executable by absolute path | Access is denied, exit 5. |
| Extracted official x64 PowerShell 7.7.0 by relative path | `System.Security.SecurityException` during console startup, exit −532462766 (`0xE0434352`), twice. |
| Windows PowerShell 5.1 control | Requested registry access is not allowed, exit −65536. |

The portable run's .NET host trace recorded the app-local `pwsh.dll`, loaded `hostfxr.dll` and
`hostpolicy.dll`, and identified `coreclr.dll` in that same fixture directory. The managed stack reached
`RegistryKey.OpenSubKey` from `GetPolicySettingFromGPOImpl` while the console parsed its arguments.
The v7.7.0 [console parser](https://github.com/PowerShell/PowerShell/blob/v7.7.0/src/Microsoft.PowerShell.ConsoleHost/host/msh/CommandLineParameterParser.cs)
checks the user policy first. The tagged [policy implementation](https://github.com/PowerShell/PowerShell/blob/v7.7.0/src/System.Management.Automation/engine/Utils.cs)
maps that lookup to `HKCU\Software\Policies\Microsoft\PowerShellCore\ConsoleSessionConfiguration`.
The registry path is inferred from the stack and matching source. The run obtained no per-operation
registry trace or complete filesystem access list.

## Shell selection

Keep `cmd` for the confined Shell on this evidence. The installed Store build failed at launch, and the
portable build reached the engine but failed before running the probe command. Decision 3(c)'s condition
for switching the Shell and adding a new `agora doctor` message was not met.

## Measurement 2026-12-14 (t-6742): the cause is the closed `HKCU` hive, so this is a limit

WHITE, Windows 11 Pro build 26300, `origin/main` 3cfcd45a8. The probe was a test of the `agora-platform` crate (not kept) that
started `cmd.exe /c run.cmd` through the node's own `spawn` with `Sandbox { write: [work], .. }` and `AGORA_WINDOWS_CONFINEMENT=1`: the
agent's restricted token, no node, hub or `AGORA_HOME`. The same script first ran without confinement as the control. The fixture was
a fresh folder under `%TEMP%` (C:). PowerShell 7.7.0 was a copy of the installed Store package's folder (1276 files, 296 MB), so
nothing was downloaded. The run only read: `reg query` and PowerShell starts, no write to the registry or to any permission.
Process Monitor is installed, but this session is not elevated, so the per-operation registry trace the first step asked for was
not taken; the tables below answer the question directly.

| Start (`-NoLogo -NoProfile -NonInteractive -Command`) | Not confined | Confined |
| --- | --- | --- |
| Windows PowerShell 5.1 | exit 0, printed its marker | exit -65536: "A failure occurred during initialization: Requested registry access is not allowed." |
| PowerShell 7.7.0 (package copy) | exit 0, printed its marker | exit -532462766 (`0xE0434352`): `SecurityException: Requested registry access is not allowed.` at `RegistryKey.OpenSubKey` from `Utils.GetPolicySettingFromGPOImpl`, while the console parsed its arguments |

| `reg query` | Not confined | Confined |
| --- | --- | --- |
| `HKCU`, `HKCU\Software`, `HKCU\Software\Policies`, `HKCU\Software\Policies\Microsoft`, `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer` | opens | Access is denied (all five) |
| `HKCU\Software\Policies\Microsoft\PowerShellCore` and its `ConsoleSessionConfiguration` | not found | Access is denied |
| `HKLM\SOFTWARE\Microsoft\PowerShell\1\ShellIds`, `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion` | opens | opens |
| `HKLM\SOFTWARE\Policies\Microsoft\PowerShellCore` | not found | not found (the same answer) |

**Cause.** A confined token is cut at the root of the user's hive: not even `HKCU` itself opens, and a key that does not exist
(`...\PowerShellCore`) is "denied" where the unconfined token says "not found". The restricting list is the agent's SID, `Everyone`
and `Users`, none of which the user's hive grants, and the token has no privileges (so, inferred and not traced, nothing bypasses the
traverse check on the way down). That is the design: ADR-0050 Amendment C keeps `RESTRICTED` out of the list because the user's hive grants it read. Both
PowerShell editions read their group-policy value under `HKCU` on every start, whether or not the key exists, so neither starts.

**Decision (t-6742, option (b)).** The grant of option (a) cannot be narrow: opening the one missing key needs `Users` or `Everyone` to
have traverse and read on `HKCU`, `Software`, `Software\Policies` and `Software\Policies\Microsoft`, written into the user's live
registry for each agent start and taken back after it (the confinement has a grant path for files and folders only). That makes the
names under `HKCU\Software` and the root values of the user's hive readable by every confined agent, the hive ADR-0050 closes on
purpose. No agent's start is worth that, and the live registry is not a place to try it. The confined Shell keeps `cmd`, and the limit
is stated in the [ADR](../adr/0050-windows-agent-confinement.md) and in the [manual](../manual/files.md#confined-agents-on-windows).
Not measured: which other `HKCU` values PowerShell reads after the policy lookup (it needs the elevated trace); the answer does not
change the decision.
