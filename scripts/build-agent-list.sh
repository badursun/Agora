#!/usr/bin/env sh
# M2.9 (ADR-0092 step 4): the first-party agent list's payload, from the reviewed entries in manifests/agents/list/ (publishers.json and
# one `<name>.<installer>.entry.json` per reviewed entry, in the format of docs/specs/agent-packages.md). A converter draft from
# manifests/agents/registry/ becomes an entry only by review: the review adds `publisher`, `changelog`, `version_policy` and `verify`,
# keeps only platforms with a `sha256`, and adds npm's `integrity`. Every entry passes the node's own checks or nothing is written, and the
# same files give the same bytes on every run, so the signature the release step makes over it can be made again and compared.
#
# It signs nothing itself: the release workflow signs its output with the release key under the namespace `agora-agent-list` and
# publishes both as `agora-agent-list.json` and `.sig` (ADR-0142 Amendment B).
#
# ADR-0142 Amendment C: with OUT2 it also writes the second list (`"format": 2`, every entry, the `archive-tree` ones included, which the
# first list leaves out), which the release workflow signs under `agora-agent-list-2` and publishes as `agora-agent-list-2.json`.
#
# Usage: scripts/build-agent-list.sh VERSION EXPIRES_MS OUT [OUT2]
set -eu
if [ "$#" -ne 3 ] && [ "$#" -ne 4 ]; then
  echo "usage: scripts/build-agent-list.sh VERSION EXPIRES_MS OUT [OUT2]" >&2
  exit 2
fi
root=$(git rev-parse --show-toplevel)
cd "$root"
cargo run -q -p agora-adapters --example assemble_agent_list -- manifests/agents/list "$@"
