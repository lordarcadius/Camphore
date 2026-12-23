#!/usr/bin/env bash
# Builds the camera probe, runs it on an attached phone and saves its two JSON files.
# Usage: ./tools/camera-probe/run.sh [output folder]
# - ANDROID_SERIAL: the phone to use, if more than one is attached
# - TESTS: run only these stream tests, for example TESTS=A1,A3
# - RING_SECONDS: length of test A9, 300 by default. A shorter run cannot pass.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
build=$root/tools/camera-probe/build
out=${1:-$build/report}
ring=${RING_SECONDS:-300}
app=com.vipuljha.camphore.probe

adb get-state >/dev/null
"$root/gradlew" -p "$root" -q :tools:camera-probe:assembleDebug
adb install -r "$build/outputs/apk/debug/camera-probe-debug.apk" >/dev/null
adb shell am force-stop $app
adb shell pm grant $app android.permission.CAMERA || echo "Tap Allow on the phone."
adb shell run-as $app rm -f files/capability-report.json files/stream-tests.json

adb logcat -v raw -T "$(adb shell "date '+%m-%d %H:%M:%S.000'")" -s CamphoreProbe &
trap 'kill $! 2>/dev/null' EXIT
adb shell am start -W -n $app/.ProbeActivity --ei ringSeconds "$ring" ${TESTS:+--es tests "$TESTS"} >/dev/null

failed=
end=$((SECONDS + ring + 900))
until adb shell "run-as $app grep -q '\"complete\": true' files/stream-tests.json 2>/dev/null"; do
    if ! adb shell pidof $app >/dev/null; then
        failed="The probe app stopped."
    elif ((SECONDS > end)); then
        failed="The probe takes too long."
    fi
    [[ -z $failed ]] || break
    sleep 2
done

mkdir -p "$out"
for file in capability-report.json stream-tests.json; do
    if adb shell run-as $app test -f files/$file; then
        adb exec-out run-as $app cat files/$file >"$out/$file"
        echo "Saved $out/$file"
    fi
done
# This dump names other apps on the phone, so it stays in the build folder.
adb shell dumpsys media.camera >"$build/media.camera.txt"

if [[ -n $failed ]]; then
    echo "$failed Look at the phone's screen and at: adb logcat -s CamphoreProbe AndroidRuntime" >&2
    exit 1
fi
