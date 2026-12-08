#!/usr/bin/env bash
# Builds everything Presto ships into dist/<version>/ with SHA256SUMS.
#
#   scripts/release.sh                 Mac app + CLI + extension + site
#   scripts/release.sh --universal     Mac builds for Apple silicon and Intel
#   scripts/release.sh --mobile        also the iOS archive and Android bundle
#   scripts/release.sh --keep          leave build caches (default: tidy afterwards)
#
# Signing is optional and comes only from the environment (docs/RELEASE.md):
#   APPLE_SIGNING_IDENTITY  "Developer ID Application: Name (TEAMID)"
#   APPLE_API_ISSUER, APPLE_API_KEY, APPLE_API_KEY_PATH   notarization (App Store Connect key)
#   PRESTO_CHROME_STORE_ID  Chrome Web Store id, trusted next to the development id
#   ANDROID_KEYSTORE, ANDROID_KEYSTORE_PASSWORD, ANDROID_KEY_ALIAS   Play signing
#   IOS_TEAM_ID             Apple team for the iOS archive
set -euo pipefail
unset RUSTUP_TOOLCHAIN

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

universal=0 mobile=0 keep=0
for a in "$@"; do
  case "$a" in
    --universal) universal=1 ;;
    --mobile) mobile=1 ;;
    --keep) keep=1 ;;
    *) echo "unknown option $a" >&2; exit 2 ;;
  esac
done

version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
for f in desktop/src-tauri/tauri.conf.json desktop/package.json extension/package.json; do
  v="$(sed -n 's/^  "version": "\(.*\)",/\1/p' "$f" | head -1)"
  [ "$v" = "$version" ] || { echo "$f has version $v, Cargo.toml has $version" >&2; exit 1; }
done
if [ -n "$(git status --porcelain)" ]; then
  echo "note: working tree has uncommitted changes; this build is not reproducible from a commit" >&2
fi

export SOURCE_DATE_EPOCH="$(git log -1 --format=%ct)"
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$root=presto --remap-path-prefix=$HOME/.cargo=cargo --remap-path-prefix=$HOME/.rustup=rustup"
export CARGO_INCREMENTAL=0
if [ -n "${APPLE_SIGNING_IDENTITY:-}" ]; then
  team="$(printf '%s' "$APPLE_SIGNING_IDENTITY" | sed -n 's/.*(\([A-Z0-9]*\))$/\1/p')"
  export PRESTO_TEAM_ID="${PRESTO_TEAM_ID:-$team}"
fi

if [ "$universal" = 1 ]; then
  rustup target add aarch64-apple-darwin x86_64-apple-darwin >/dev/null
  triple=universal-apple-darwin arch=universal
else
  triple="$(rustc --print host-tuple)" arch="${triple%%-*}"
fi

out="$root/dist/$version"
rm -rf "$out"
mkdir -p "$out"
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT

pack() { python3 "$root/scripts/pack.py" "$@"; }
step() { printf '\n== %s\n' "$1"; }

step "npm packages"
for d in desktop extension site; do
  [ -d "$d/node_modules" ] || npm --prefix "$d" ci --no-audit --no-fund
done

step "Mac app ($triple)"
(cd desktop && CI=true npx tauri build --config src-tauri/tauri.bundle.json --target "$triple" -- --locked)
bundle="target/$triple/release/bundle"
cp "$bundle"/dmg/*.dmg "$out/Presto-$version-macos-$arch.dmg"

step "CLI"
cli_bins=()
if [ "$universal" = 1 ]; then
  for t in aarch64-apple-darwin x86_64-apple-darwin; do
    cargo build --release --locked -p presto-cli -p presto-bridge --target "$t"
  done
  for b in presto presto-bridge; do
    lipo -create -output "$stage/$b" "target/aarch64-apple-darwin/release/$b" "target/x86_64-apple-darwin/release/$b"
  done
else
  cargo build --release --locked -p presto-cli -p presto-bridge --target "$triple"
  for b in presto presto-bridge; do cp "target/$triple/release/$b" "$stage/$b"; done
fi
if [ -n "${APPLE_SIGNING_IDENTITY:-}" ]; then
  codesign --force --options runtime --timestamp --sign "$APPLE_SIGNING_IDENTITY" "$stage/presto" "$stage/presto-bridge"
fi
mkdir -p "$stage/cli"
cp "$stage/presto" "$stage/presto-bridge" LICENSE "$stage/cli/"
cp docs/cli-install.txt "$stage/cli/INSTALL.txt"
pack zip "$out/presto-cli-$version-macos-$arch.zip" "$stage/cli"
if [ -n "${APPLE_SIGNING_IDENTITY:-}" ] && [ -n "${APPLE_API_KEY_PATH:-}" ]; then
  xcrun notarytool submit "$out/presto-cli-$version-macos-$arch.zip" \
    --key "$APPLE_API_KEY_PATH" --key-id "$APPLE_API_KEY" --issuer "$APPLE_API_ISSUER" --wait
fi

step "Browser extension"
npm --prefix extension run build >/dev/null
pack zip "$out/presto-extension-$version-chrome.zip" extension/dist/chrome --drop-manifest-key
pack zip "$out/presto-extension-$version-firefox.zip" extension/dist/firefox

step "Site"
npm --prefix site run build >/dev/null
pack zip "$out/presto-site-$version.zip" site/dist

if [ "$mobile" = 1 ]; then
  step "iOS"
  scripts/release-ios.sh "$out" "$version"
  step "Android"
  scripts/release-android.sh "$out" "$version"
fi

step "Checksums"
(cd "$out" && shasum -a 256 * | grep -v SHA256SUMS > SHA256SUMS && cat SHA256SUMS)

if [ "$keep" = 0 ]; then
  step "Tidy"
  scripts/tidy.sh
fi
printf '\nDone: %s\n' "$out"
