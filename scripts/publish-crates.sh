#!/usr/bin/env bash
# Publishes the crates to crates.io in dependency order (ADR-040).
# Usage: scripts/publish-crates.sh            # dry run: package and verify every crate
#        scripts/publish-crates.sh --publish  # really publish (needs `cargo login`)
set -euo pipefail
cd "$(dirname "$0")/.."

mode=(--dry-run)
[[ "${1:-}" == "--publish" ]] && mode=()

# The server crate embeds the web UI from its own `ui/` directory when packaged (build.rs).
npm --prefix web ci --no-audit --no-fund >/dev/null
npm --prefix web run build >/dev/null
rm -rf crates/snapreq-server/ui
cp -r web/dist crates/snapreq-server/ui
trap 'rm -rf crates/snapreq-server/ui' EXIT

cargo publish --workspace --locked "${mode[@]}"
