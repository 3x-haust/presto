#!/usr/bin/env bash
# Frees disk space taken by builds. Default: drops incremental caches and test leftovers,
# keeps compiled dependencies so the next build stays fast. --all: everything rebuildable.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
unset RUSTUP_TOOLCHAIN

size() { du -sh "$root/target" 2>/dev/null | cut -f1 || echo 0; }
before="$(size)"

if [ "${1:-}" = "--all" ]; then
  cargo clean -q
  rm -rf desktop/dist desktop/src-tauri/binaries extension/dist site/dist dist \
    mobile/ios/build mobile/ios/Generated mobile/android/build mobile/android/*/build \
    mobile/android/.gradle desktop/src-tauri/gen/apple/build desktop/src-tauri/gen/apple/Externals \
    desktop/src-tauri/gen/android/app/build desktop/src-tauri/gen/android/build \
    desktop/src-tauri/gen/android/.gradle desktop/src-tauri/gen/android/buildSrc/build \
    desktop/src-tauri/gen/android/buildSrc/.gradle
else
  find target -type d -name incremental -prune -exec rm -rf {} + 2>/dev/null || true
  find target -maxdepth 3 -type d -path '*/debug/examples' -prune -exec rm -rf {} + 2>/dev/null || true
  rm -rf target/tmp/* mobile/ios/build/Logs mobile/ios/build/*.xcresult extension/dist/test \
    desktop/src-tauri/gen/android/app/build/intermediates desktop/src-tauri/gen/android/app/build/tmp \
    desktop/src-tauri/gen/apple/build/Logs
fi

echo "target: $before -> $(size)"
