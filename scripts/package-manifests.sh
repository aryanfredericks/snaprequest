#!/usr/bin/env bash
# Fills the AUR PKGBUILD and the Scoop manifest for a published release (ADR-040).
# Usage: scripts/package-manifests.sh VERSION [SHA256SUMS_FILE]
#   Without a file, downloads sha256.sum from the GitHub release v$VERSION.
#   Writes target/packaging/aur/PKGBUILD and target/packaging/scoop/snapreq.json.
set -euo pipefail
cd "$(dirname "$0")/.."

version=${1:?usage: scripts/package-manifests.sh VERSION [SHA256SUMS_FILE]}
sums=${2:-}
if [[ -z "$sums" ]]; then
  sums=$(mktemp)
  curl -fsSL "https://github.com/aryanfredericks/snaprequest/releases/download/v$version/sha256.sum" -o "$sums"
fi

fill() {
  local template=$1 out=$2 text
  text=$(sed "s/@VERSION@/$version/g" "$template")
  for target in x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu x86_64-pc-windows-msvc; do
    local sum
    sum=$(grep -E "snapreq-$target\.(tar\.xz|zip)\$" "$sums" | awk '{print $1}')
    [[ -n "$sum" ]] || { echo "error: no checksum for $target in $sums" >&2; exit 1; }
    text=${text//@SHA256_$target@/$sum}
  done
  mkdir -p "$(dirname "$out")"
  printf '%s\n' "$text" > "$out"
  echo "wrote $out"
}

fill packaging/aur/PKGBUILD.in target/packaging/aur/PKGBUILD
fill packaging/scoop/snapreq.json.in target/packaging/scoop/snapreq.json
