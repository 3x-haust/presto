#!/usr/bin/env bash
set -euo pipefail
unset RUSTUP_TOOLCHAIN
export CARGO_PROFILE_RELEASE_STRIP=false

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
out="${PRESTO_IOS_OUT:-$root/mobile/ios/Generated}"
profile="${PRESTO_FFI_PROFILE:-release}"
targets=(aarch64-apple-ios aarch64-apple-ios-sim)

cd "$root"
rustup target add "${targets[@]}" >/dev/null
export IPHONEOS_DEPLOYMENT_TARGET=17.0
for t in "${targets[@]}"; do
  cargo build -p presto-ffi --lib --profile "$profile" --target "$t"
done

dir() { [ "$profile" = dev ] && echo debug || echo "$profile"; }
lib_ios="target/aarch64-apple-ios/$(dir)/libpresto_ffi.a"
lib_sim="target/aarch64-apple-ios-sim/$(dir)/libpresto_ffi.a"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
cargo run -q -p presto-ffi --features cli --bin uniffi-bindgen -- \
  generate --library "$lib_sim" --language swift --out-dir "$tmp/swift" --no-format

mkdir -p "$tmp/headers"
cp "$tmp/swift/PrestoFFIC.h" "$tmp/headers/"
cp "$tmp/swift/PrestoFFIC.modulemap" "$tmp/headers/module.modulemap"

mkdir -p "$out"
rm -rf "$out/PrestoFFI.xcframework"
xcodebuild -create-xcframework \
  -library "$lib_ios" -headers "$tmp/headers" \
  -library "$lib_sim" -headers "$tmp/headers" \
  -output "$out/PrestoFFI.xcframework" >/dev/null
cp "$tmp/swift/PrestoFFI.swift" "$out/PrestoFFI.swift"
echo "wrote $out/PrestoFFI.xcframework and $out/PrestoFFI.swift"
