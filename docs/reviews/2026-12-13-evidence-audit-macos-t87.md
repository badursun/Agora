# macOS evidence audit for T87, 2026-12-13

Verified on macOS 27.2.1 (26B131) with Rust 1.99.1 from a `git archive` export of `c6a147357`. The scope is the node's read-only grants for a confined launch below its closed home. The contract is [threat model T87](../security/threat-model.md#threats-and-mitigations).

## Code review

- The terminal launch adds node-selected files to `Sandbox::node_reads` in `supervisor/lifecycle.rs`. The adapter launch adds its shared skills directory in `supervisor/config.rs`. The generated Git config's companion files come from `gitconfig::grant_companions`. These paths have dedicated grant producers. Ordinary sandbox read entries use the separate `Sandbox::read` list.
- In `agora-platform/src/macos.rs`, `build_profile` resolves the supplied grants before emitting Seatbelt rules. It applies the protected-folder deny first and then grants read data and metadata on each accepted item. A file grant matches its exact path. A directory grant includes its contents. Ancestor grants supply metadata for traversal. The reopened items receive no write grant through `node_reads`.

## Verification

Ran `cargo test -p agora-platform --lib` from the export. Result `158 passed, 0 failed, 3 ignored`. The existing test `the_nodes_own_files_for_the_agent_are_read_below_its_closed_home_and_nothing_beside_them` ran against Seatbelt and passed with synthetic fixtures.

- The named server file and nested skill were readable. A sibling file, the synthetic node data, a parent listing and a write to the server file were denied.
- The test also verified omission of a linked grant inside the closed home, refusal when a grant traversed a link in an agent-writable folder, and denial when the item appeared only in the ordinary read list.

The reviewed code and existing regression test produced no confirmed finding. The runtime evidence covers the platform profile and the test's fixtures. The node's terminal and adapter grant producers were reviewed in code. The run did not exercise those launch paths end to end.
