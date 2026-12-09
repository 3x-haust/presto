#!/usr/bin/env bash
# Builds the debug Mac app, signs it with a stable Apple Development identity
# so the keychain keeps trusting it across rebuilds, and relaunches it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
identity="${PRESTO_DEV_IDENTITY:-$(security find-identity -v -p codesigning | sed -n 's/.*"\(Apple Development: [^"]*\)".*/\1/p' | grep -v "Created via API" | head -1)}"
[ -n "$identity" ] || { echo "no Apple Development identity found" >&2; exit 1; }
node="$(mise which node 2>/dev/null || command -v node)"
cd "$root/desktop"
osascript -e 'tell application id "dev.presto.app" to quit' >/dev/null 2>&1 || true
env -u RUSTUP_TOOLCHAIN PATH="$(dirname "$node"):$HOME/.cargo/bin:/opt/homebrew/bin:/usr/bin:/bin:/usr/sbin:/sbin" \
  "$node" ./node_modules/.bin/tauri build --debug --bundles app
app="$root/target/debug/bundle/macos/Presto.app"
codesign --force --deep --sign "$identity" --identifier dev.presto.app "$app"
git -C "$root" checkout -q desktop/src-tauri/icons/Assets.car 2>/dev/null || true
codesign -dv --verbose=2 "$app" 2>&1 | grep -E "^(Identifier|Authority)=" | head -2
[ "${1:-}" = "--no-open" ] || open "$app"
