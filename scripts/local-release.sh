#!/usr/bin/env bash
# Our own release, made and kept on our machines instead of on GitHub: the publish steps of .github/workflows/release.yml, run here.
#
#   scripts/local-release.sh VERSION BUILT_DIR [OUT_DIR]
#
# BUILT_DIR holds the programs as the release build names them (agora-<target>[.exe], agora-desktop-*), in any sub-folders.
# OUT_DIR (default ~/agora-releases/download) gets v<VERSION>/ with every file, its .sha256, its signature, the signed manifests,
# the agent list and the detection rules, laid out as GitHub's release download folder, so a hub takes it with
#   agora hub releases add VERSION --release-url file://<OUT_DIR> --release-key ~/.config/agora-release/allowed-signers
# and a machine with
#   agora update --version VERSION --release-url file://<OUT_DIR>   (or the hub's address for it)
# The key is ~/.config/agora-release/release-key (or AGORA_RELEASE_SIGNING_KEY); it never leaves this machine.
set -euo pipefail
version=${1:?VERSION}; built=${2:?BUILT_DIR}; out=${3:-$HOME/agora-releases/download}
version=${version#v}; tag="v$version"
key=${AGORA_RELEASE_SIGNING_KEY:-$HOME/.config/agora-release/release-key}
root=$(cd "$(dirname "$0")/.." && pwd)
[ -r "$key" ] || { echo "no signing key at $key" >&2; exit 1; }
dist="$out/$tag"
[ -e "$dist" ] && { echo "$dist exists; remove it to make $tag again" >&2; exit 1; }
mkdir -p "$dist"

# The programs, with a checksum made here (the one beside each built file is checked first when there is one).
find "$built" -type f \( -name 'agora-*' ! -name '*.sha256' ! -name '*.sig' \) | while read -r f; do
  name=$(basename "$f")
  if [ -f "$f.sha256" ]; then (cd "$(dirname "$f")" && sha256sum -c --quiet "$name.sha256"); fi
  cp "$f" "$dist/$name"
  (cd "$dist" && sha256sum "$name" > "$name.sha256")
done

published=$(( $(date +%s) * 1000 ))
until_ms=$(( published + 180 * 24 * 60 * 60 * 1000 ))
cd "$root"
scripts/build-agent-list.sh "$published" "$until_ms" "$dist/agora-agent-list.json" "$dist/agora-agent-list-2.json"
scripts/build-rules-list.sh "$published" "$until_ms" "$dist/agora-detection-rules.json"
node scripts/release-manifest.mjs "$dist" "$tag" "$published"
if ls "$dist"/agora-desktop-* >/dev/null 2>&1; then node scripts/desktop-manifest.mjs "$dist" "$tag" "$published"; fi

for f in "$dist"/agora-*; do
  case "$f" in *.sha256|*.sig|*/agora-manifest.json|*/agora-desktop-manifest.json|*/agora-agent-list.json|*/agora-agent-list-2.json|*/agora-detection-rules.json) continue;; esac
  ssh-keygen -q -Y sign -f "$key" -n file "$f"
done
ssh-keygen -q -Y sign -f "$key" -n agora-release-manifest "$dist/agora-manifest.json"
[ -f "$dist/agora-desktop-manifest.json" ] && ssh-keygen -q -Y sign -f "$key" -n agora-desktop-manifest "$dist/agora-desktop-manifest.json"
ssh-keygen -q -Y sign -f "$key" -n agora-agent-list "$dist/agora-agent-list.json"
ssh-keygen -q -Y sign -f "$key" -n agora-agent-list-2 "$dist/agora-agent-list-2.json"
ssh-keygen -q -Y sign -f "$key" -n agora-detection-rules "$dist/agora-detection-rules.json"
ln -sfn "$tag" "$out/latest"
echo "$dist"
ls "$dist"
