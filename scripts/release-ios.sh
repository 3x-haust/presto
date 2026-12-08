#!/usr/bin/env bash
# iOS app (with the AutoFill extension) for App Store Connect. Needs IOS_TEAM_ID and a
# signing identity for that team in the keychain; without them it only checks that it builds.
set -euo pipefail
unset RUSTUP_TOOLCHAIN
out="$1" version="$2"
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

ffi/build-ios.sh
apple=desktop/src-tauri/gen/apple
(cd "$apple" && IOS_TEAM_ID="${IOS_TEAM_ID:-}" xcodegen generate --quiet)

if [ -n "${IOS_TEAM_ID:-}" ]; then
  (cd desktop && APPLE_DEVELOPMENT_TEAM="$IOS_TEAM_ID" CI=true npx tauri ios build --export-method app-store-connect)
  cp "$(ls "$apple"/build/arm64/*.ipa | head -1)" "$out/Presto-$version-ios.ipa"
else
  (cd desktop && CI=true npx tauri ios build --debug --target aarch64-sim)
  echo "note: no IOS_TEAM_ID, built for the simulator only (no .ipa)" >&2
fi
