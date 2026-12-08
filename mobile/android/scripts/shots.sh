#!/bin/bash
# Usage: ADB="adb -s emulator-5554" scripts/shots.sh <en|ko> <light|dark> [password]
# Needs the test app installed, a vault imported with SetupActivity and Presto set as the autofill service.
ADB=${ADB:-adb}; export ADB
HERE=$(cd "$(dirname "$0")" && pwd)
U="$HERE/ui.sh"
lang=$1; mode=$2; password=${3:-presto-test-pass}
out=$(cd "$HERE/../../.." && pwd)/docs/shots/mobile/android; mkdir -p "$out"
touch_mode() { $ADB shell input tap 900 503; }
shot() { sleep "${2:-3}"; $ADB exec-out screencap -p > "$out/$1-$mode-$lang.png"; echo "$1-$mode-$lang"; }
close() { $ADB shell input tap 540 200; sleep 2; }
unlock() { $U tap 'password="true"'; sleep 1; $ADB shell input text "$password"; $ADB shell input keyevent 66; sleep 16; touch_mode; }
$ADB shell cmd locale set-app-locales dev.presto.testapp --locales "$([ "$lang" = ko ] && echo ko-KR || echo en-US)"
$ADB shell cmd uimode night "$([ "$mode" = dark ] && echo yes || echo no)" >/dev/null
$ADB shell am force-stop dev.presto.testapp; sleep 1
$ADB shell am start -W --activity-clear-task -n dev.presto.testapp/.LoginActivity >/dev/null; sleep 4
$U tap 'EditText.*bounds="\[63,372\]'; shot inline 10
$ADB shell am start -W -n dev.presto.testapp/.DemoActivity --es screen unlock --es web https://nid.naver.com >/dev/null; sleep 2; touch_mode; shot unlock 2
unlock; shot picker 2; close
sleep 2; shot dropdown 3
$ADB shell am start -W -n dev.presto.testapp/.DemoActivity --es screen codes --es web https://github.com >/dev/null; sleep 3
unlock; shot codes 2; close
$ADB shell am start -W -n dev.presto.testapp/.DemoActivity --es screen passkey >/dev/null; sleep 2; touch_mode; shot passkey-save 2; close
$ADB shell am start -W -n dev.presto.testapp/.DemoActivity --es screen bio >/dev/null; sleep 2; touch_mode; shot bio-offer 2; close
