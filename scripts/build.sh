#!/usr/bin/env bash
# Builds Camphore. Works on Linux, on macOS, and on Windows in Git Bash.
# Usage: build.sh [debug | release | probe | all] [--install]
# - debug: the app for development (default)
# - release: the optimized app. It is not signed, so a phone does not accept it.
# - probe: the app that tests the cameras of a phone
# - all: these three
# - --install: also installs the app on the attached phone, for debug and probe
set -euo pipefail
cd "$(dirname "$0")/.."

usage() {
    sed -n '3,8s/^# //p' "$0"
    exit 2
}

what=debug
install=
for argument in "$@"; do
    case $argument in
        debug | release | probe | all) what=$argument ;;
        --install) install=yes ;;
        *) usage ;;
    esac
done

app=app/build/outputs/apk
probe=tools/camera-probe/build/outputs/apk/debug/camera-probe-debug.apk
case $what$install in
    debug) tasks=:app:assembleDebug apks=$app/debug/app-debug.apk ;;
    debugyes) tasks=:app:installDebug apks=$app/debug/app-debug.apk ;;
    release) tasks=:app:assembleRelease apks=$app/release/app-release-unsigned.apk ;;
    probe) tasks=:tools:camera-probe:assembleDebug apks=$probe ;;
    probeyes) tasks=:tools:camera-probe:installDebug apks=$probe ;;
    all)
        tasks=":app:assembleDebug :app:assembleRelease :tools:camera-probe:assembleDebug"
        apks="$app/debug/app-debug.apk $app/release/app-release-unsigned.apk $probe"
        ;;
    *) usage ;;
esac

. scripts/tools-env.sh
# shellcheck disable=SC2086
if ! ./gradlew $tasks; then
    echo
    echo "The build failed. These are the tools it needs:"
    ./scripts/setup.sh --check || true
    exit 1
fi

echo
# shellcheck disable=SC2086
ls -l $apks | awk '{ printf "%5.1f MB  %s\n", $5 / 1000000, $NF }'
