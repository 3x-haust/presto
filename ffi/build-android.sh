#!/usr/bin/env bash
set -euo pipefail
unset RUSTUP_TOOLCHAIN
export CARGO_PROFILE_RELEASE_STRIP=false

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
module="${PRESTO_ANDROID_MODULE:-$root/mobile/android/autofill}"
profile="${PRESTO_FFI_PROFILE:-release}"
api="${PRESTO_ANDROID_API:-26}"
sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Library/Android/sdk}}"
ndk="${ANDROID_NDK_HOME:-$(ls -d "$sdk"/ndk/* 2>/dev/null | sort -V | tail -1)}"
[ -d "$ndk" ] || { echo "no Android NDK under $sdk/ndk" >&2; exit 1; }
bin="$(ls -d "$ndk"/toolchains/llvm/prebuilt/*/bin | head -1)"

cd "$root"
dir() { [ "$profile" = dev ] && echo debug || echo "$profile"; }

abi() { case "$1" in aarch64-linux-android) echo arm64-v8a ;; x86_64-linux-android) echo x86_64 ;; esac; }
for t in ${PRESTO_ANDROID_TARGETS:-aarch64-linux-android x86_64-linux-android}; do
  rustup target add "$t" >/dev/null
  upper="$(echo "$t" | tr 'a-z-' 'A-Z_')"
  export "CARGO_TARGET_${upper}_LINKER=$bin/$t$api-clang"
  export "CC_${t//-/_}=$bin/$t$api-clang"
  export "AR_${t//-/_}=$bin/llvm-ar"
  cargo build -p presto-ffi --lib --profile "$profile" --target "$t"
  dest="$module/src/main/jniLibs/$(abi "$t")"
  mkdir -p "$dest"
  cp "target/$t/$(dir)/libpresto_ffi.so" "$dest/"
  "$bin/llvm-strip" --strip-unneeded "$dest/libpresto_ffi.so"
done

gen="$module/src/generated/kotlin"
rm -rf "$gen"
cargo run -q -p presto-ffi --features cli --bin uniffi-bindgen -- \
  generate --library "target/aarch64-linux-android/$(dir)/libpresto_ffi.so" \
  --language kotlin --out-dir "$gen" --no-format

if [ "${1:-}" = "--host" ]; then
  cargo build -p presto-ffi --lib --profile "$profile"
  res="$module/src/test/resources/darwin-aarch64"
  mkdir -p "$res"
  cp "target/$(dir)/libpresto_ffi.dylib" "$res/"
fi
echo "wrote $module/src/main/jniLibs and $gen"
