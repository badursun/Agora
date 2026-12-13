# Evidence audit: a confined agent's account folder (T94), round 5 (M1.5, 2026-12-13)

Scope 2, T94, on Linux under unprivileged Landlock (gmktec, kernel 7.0, no sudo, a folder under the build's own target directory, a fake
`sh` agent: no real agent, account or token). **No finding.**

Read: `accounts.rs` (`ready_root`, `hold_to`, `strictest`, `trust`), `supervisor/config.rs` (`account_launch`, `launch_account`),
`sandbox.rs` (`Level::parse`, `level_for`, `for_agent`).

| Claim in T94 | Held by | Result |
| --- | --- | --- |
| a confined agent reads and writes its own account's folder and not another account's, nor the index | `a_confined_agent_gets_its_own_account_folder_and_nothing_else_of_the_accounts` | ran on this kernel (it did not skip), green |
| only a real folder, never a link | `ready_root` uses `symlink_metadata` and refuses a link; probe: account A's folder replaced by a link to B's folder, confined start: refused (`AccountUnavailable`), control: a real folder is ready first | held |
| a node with no home of its own refuses a confined launch with an account (`confined`) | probe: `in_node(data, None)` with a confined policy: `AccountUnavailable("acct", "confined")` | held |
| the account remembers the strictest confinement, written before the agent runs; a looser launch is refused | `launch_account` calls `hold_to` before the start and `account_launch` compares with `Level::strictest`; a recorded level that is not understood parses as the strictest (`Level::parse`), so a damaged index fails closed; the level checked (`for_agent`) and the level recorded (`level_for`) come from the same function | held by reading |

The two probe tests were run in an export and are not kept in the tree (the existing test covers the grant; the link and no-home cases have
no test of their own, a candidate for a small regression test if wanted).

Not run: macOS and Windows variants (T87 and the Windows entry for the agent's SID), the move of folders still in the data folder
(`migrate`, crash midway), and `agora node account trust`.
