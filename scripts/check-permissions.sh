#!/usr/bin/env bash
# Builds the app and the camera probe and checks that none of the APKs asks for the INTERNET permission (SEC-001).
# It reads the APK and not the source, so a permission that a library adds is found too.
set -euo pipefail
cd "$(dirname "$0")/.."

sdk=${ANDROID_HOME:-$(sed -n 's/^sdk\.dir=//p' local.properties)}
aapt2=$(printf '%s\n' "$sdk"/build-tools/*/aapt2 | sort -V | tail -n 1)

./gradlew :app:assembleDebug :app:assembleRelease :tools:camera-probe:assembleDebug

failed=0
for apk in app/build/outputs/apk/{debug,release}/*.apk tools/camera-probe/build/outputs/apk/debug/*.apk; do
    manifest=$("$aapt2" dump xmltree --file AndroidManifest.xml "$apk")
    if grep -qF '"android.permission.INTERNET"' <<<"$manifest"; then
        echo "FAIL $apk asks for the INTERNET permission"
        failed=1
    else
        echo "ok   $apk"
    fi
done

exit "$failed"
