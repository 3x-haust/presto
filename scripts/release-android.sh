#!/usr/bin/env bash
# Android app bundle for Play and an APK for direct installs, arm64 only.
# Signed when ANDROID_KEYSTORE, ANDROID_KEYSTORE_PASSWORD and ANDROID_KEY_ALIAS are set.
set -euo pipefail
unset RUSTUP_TOOLCHAIN
out="$1" version="$2"
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

export ANDROID_HOME="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
export NDK_HOME="${NDK_HOME:-$(ls -d "$ANDROID_HOME"/ndk/* | sort -V | tail -1)}"
export ANDROID_NDK_HOME="$NDK_HOME"

PRESTO_ANDROID_TARGETS=aarch64-linux-android ffi/build-android.sh
rm -rf mobile/android/autofill/src/main/jniLibs/x86_64

gen=desktop/src-tauri/gen/android
props="$gen/keystore.properties"
rm -f "$props"
if [ -n "${ANDROID_KEYSTORE:-}" ]; then
  umask 077
  {
    echo "storeFile=$ANDROID_KEYSTORE"
    echo "password=${ANDROID_KEYSTORE_PASSWORD:?}"
    echo "keyAlias=${ANDROID_KEY_ALIAS:?}"
  } > "$props"
  trap 'rm -f "$props"' EXIT
fi

(cd desktop && CI=true npx tauri android build --target aarch64 --aab --apk)

b="$gen/app/build/outputs"
cp "$b/bundle/universalRelease/app-universal-release.aab" "$out/Presto-$version-android.aab"
apk="$(ls "$b"/apk/universal/release/app-universal-release*.apk | head -1)"
cp "$apk" "$out/Presto-$version-android-arm64.apk"
[ -n "${ANDROID_KEYSTORE:-}" ] || echo "note: no ANDROID_KEYSTORE, the Android files are unsigned" >&2
