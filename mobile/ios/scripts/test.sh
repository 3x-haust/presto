#!/bin/bash
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/../../.." && pwd)
IOS=$ROOT/mobile/ios
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"; [ -n "${UDID:-}" ] && { xcrun simctl shutdown "$UDID" >/dev/null 2>&1 || true; xcrun simctl delete "$UDID" >/dev/null 2>&1 || true; }' EXIT

eval "$("$ROOT/mobile/scripts/make-test-vault.sh" "$WORK/vault" | grep '^PRESTO_' | sed 's/^/export /')"

RUNTIME=$(xcrun simctl list runtimes -j | python3 -c 'import json,sys; r=[x for x in json.load(sys.stdin)["runtimes"] if x["platform"]=="iOS" and x["isAvailable"]]; print(r[-1]["identifier"])')
UDID=""
for TYPE in ${PRESTO_SIM_TYPE:-} $(xcrun simctl list devicetypes -j | python3 -c 'import json,sys; print(" ".join(d["identifier"] for d in reversed(json.load(sys.stdin)["devicetypes"]) if "iPhone" in d["identifier"]))'); do
  UDID=$(xcrun simctl create "Presto AutoFill Test" "$TYPE" "$RUNTIME" 2>/dev/null) && break || UDID=""
done
[ -n "$UDID" ] || { echo "no simulator type works with $RUNTIME" >&2; exit 1; }
xcrun simctl boot "$UDID"
xcrun simctl bootstatus "$UDID" >/dev/null

cd "$IOS"
xcodegen generate -q
TEST_RUNNER_PRESTO_TEST_VAULT=$PRESTO_TEST_VAULT \
TEST_RUNNER_PRESTO_TEST_SECRET=$PRESTO_TEST_SECRET \
TEST_RUNNER_PRESTO_TEST_PASSWORD=$PRESTO_TEST_PASSWORD \
  xcodebuild test -project PrestoAutofill.xcodeproj -scheme PrestoAutofillHost \
  -destination "id=$UDID" -derivedDataPath build/DerivedData -quiet

[ "${1:-}" = "--shots" ] && "$IOS/scripts/shots.sh" "$UDID" "$PRESTO_TEST_VAULT" "$PRESTO_TEST_SECRET" "$PRESTO_TEST_PASSWORD"
echo "iOS tests passed"
