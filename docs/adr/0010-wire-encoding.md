# 0010. Wire encoding per surface
Status: Accepted
Date: 2026-11-06
Accepted: 2026-11-07

## Context
Node ↔ hub carries high-volume terminal output and events. Client ↔ hub serves browsers. Adapters are
written by third parties in any language and should not need a protobuf toolchain.

## Decision
| Surface | Encoding |
| --- | --- |
| node ↔ hub | protobuf binary frames; terminal output as raw byte frames on dedicated streams |
| client ↔ hub | protobuf binary (generated TypeScript); JSON available with a debug capability |
| node ↔ L3 adapter | JSON-RPC 2.0 over stdio, messages from the same schema via proto3 JSON mapping |
| CLI/scripts | JSON over the local socket |

## Consequences
- Adapter authors use plain JSON-RPC, like ACP and MCP, which they likely already know.
- Two encodings of the same messages must stay in sync; enforced by golden fixtures in both forms.

## Status of the build (2026-12-13, t-6776)

Corrections to text above, found by the ADR sweep 0001-0099 (`docs/reviews/2026-12-12-adr-sweep-0001-0099.md`); no decision is changed.

- The local socket carries protobuf binary frames, not JSON (`docs/specs/protocol.md`, "Node-local control socket"); scripts get JSON from the CLI's `--json`.
- "JSON available with a debug capability": only `debug.json` is named in `docs/specs/protocol.md`; no code uses it.
