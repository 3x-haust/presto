#!/bin/bash
ADB=${ADB:-adb}
dump() { $ADB shell uiautomator dump /sdcard/ui.xml >/dev/null; $ADB shell cat /sdcard/ui.xml | tr '>' '\n'; }
center() { dump | grep -E "$1" | head -1 | grep -oE 'bounds="\[[0-9]+,[0-9]+\]\[[0-9]+,[0-9]+\]"' | sed -E 's/bounds="\[([0-9]+),([0-9]+)\]\[([0-9]+),([0-9]+)\]"/echo $(( (\1+\3)\/2 )) $(( (\2+\4)\/2 ))/' | bash; }
tap() { local c; c=$(center "$1"); [ -z "$c" ] && { echo "not found: $1" >&2; return 1; }; $ADB shell input tap $c; }
"$@"
