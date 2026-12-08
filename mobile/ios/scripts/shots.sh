#!/bin/bash
set -euo pipefail
UDID=$1
VAULT=$2
SECRET=$3
PASSWORD=${4:-presto-test-pass}
ROOT=$(cd "$(dirname "$0")/../../.." && pwd)
OUT=$ROOT/docs/shots/mobile/ios
APP=$ROOT/mobile/ios/build/DerivedData/Build/Products/Debug-iphonesimulator/PrestoAutofillHost.app
BUNDLE=dev.presto.autofill.host
mkdir -p "$OUT"
xcrun simctl install "$UDID" "$APP"

shoot() {
  local name=$1 lang=$2 mode=$3 delay=$4; shift 4
  local file="$OUT/$name-$mode-$lang.png"
  rm -f "$file"
  xcrun simctl launch --terminate-running-process "$UDID" "$BUNDLE" \
    -AppleLanguages "($lang)" -AppleLocale "$lang" \
    -presto-vault "$VAULT" -presto-secret "$SECRET" -presto-password "$PASSWORD" \
    -presto-snapshot "$file" -presto-snapshot-delay "$delay" -presto-width "${PRESTO_SHOT_WIDTH:-375}" "$@" >/dev/null
  for _ in $(seq 1 60); do [ -s "$file" ] && break; sleep 0.5; done
  [ -s "$file" ] && echo "$name-$mode-$lang" || echo "missing $name-$mode-$lang" >&2
}

for mode in light dark; do
  xcrun simctl ui "$UDID" appearance "$mode"
  for lang in en ko; do
    shoot unlock "$lang" "$mode" 2 -presto-demo unlock -presto-service naver.com
    shoot unlock-faceid "$lang" "$mode" 2 -presto-demo unlock -presto-service naver.com -presto-biometric 1
    shoot picker "$lang" "$mode" 3 -presto-demo picker -presto-service naver.com
    shoot codes "$lang" "$mode" 3 -presto-demo codes -presto-service github.com
    shoot passkey-save "$lang" "$mode" 3 -presto-demo passkey-create -presto-rp github.com -presto-user octo
    shoot passkey-sign-in "$lang" "$mode" 3 -presto-demo passkey-sign-in -presto-rp github.com
    shoot bio-offer "$lang" "$mode" 3 -presto-demo bio-offer
  done
done
xcrun simctl terminate "$UDID" "$BUNDLE" >/dev/null 2>&1 || true
xcrun simctl ui "$UDID" appearance light
