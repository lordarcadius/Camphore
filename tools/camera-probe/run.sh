#!/usr/bin/env bash
# Builds the camera probe, runs it on an attached phone and saves the report as JSON.
# Usage: ./tools/camera-probe/run.sh [output folder]
# If more than one phone is attached, set ANDROID_SERIAL to the one to use.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
build=$root/tools/camera-probe/build
out=${1:-$build/report}
app=com.vipuljha.camphore.probe
report=capability-report.json

adb get-state >/dev/null
"$root/gradlew" -p "$root" -q :tools:camera-probe:assembleDebug
adb install -r "$build/outputs/apk/debug/camera-probe-debug.apk" >/dev/null
adb shell pm grant $app android.permission.CAMERA || echo "Tap Allow on the phone."
adb shell run-as $app rm -f files/$report
adb shell am start -S -n $app/.ProbeActivity >/dev/null

for _ in $(seq 60); do
    if adb shell run-as $app test -f files/$report; then
        mkdir -p "$out"
        adb exec-out run-as $app cat files/$report >"$out/$report"
        # This dump names other apps on the phone, so it stays in the build folder.
        adb shell dumpsys media.camera >"$build/media.camera.txt"
        echo "Saved $out/$report"
        exit 0
    fi
    sleep 1
done

echo "No report after 60 seconds. Unlock the phone and look at the probe's screen." >&2
adb logcat -d -s CamphoreProbe >&2
exit 1
