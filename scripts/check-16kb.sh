#!/usr/bin/env bash
# Builds the debug and release APKs and checks that their native libraries support 16 KB pages:
# - every LOAD segment is aligned to 16 KB or more
# - every uncompressed library starts on a 16 KB boundary inside the APK
set -euo pipefail
cd "$(dirname "$0")/.."

sdk=${ANDROID_HOME:-$(sed -n 's/^sdk\.dir=//p' local.properties)}
ndk=$(sed -n 's/^ *ndkVersion = "\(.*\)"$/\1/p' app/build.gradle.kts)
objdump=$(echo "$sdk/ndk/$ndk"/toolchains/llvm/prebuilt/*/bin/llvm-objdump)
zipalign=$(printf '%s\n' "$sdk"/build-tools/*/zipalign | sort -V | tail -n 1)

./gradlew :app:assembleDebug :app:assembleRelease

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failed=0

for apk in app/build/outputs/apk/{debug,release}/*.apk; do
    echo "$apk"
    "$zipalign" -c -P 16 4 "$apk" >/dev/null || { echo "  FAIL not aligned in the APK, see: zipalign -c -v -P 16 4"; failed=1; }

    libs=$work/$(basename "$apk")
    unzip -q "$apk" 'lib/*' -d "$libs"
    while read -r lib; do
        if "$objdump" -p "$lib" | awk '$1 == "LOAD" { n++; sub(/.*\*/, ""); if ($0 + 0 < 14) bad = 1 } END { exit bad || !n }'; then
            echo "  ok   ${lib#"$libs"/}"
        else
            echo "  FAIL ${lib#"$libs"/} has a segment aligned to less than 16 KB"
            failed=1
        fi
    done < <(find "$libs" -name '*.so')
done

exit "$failed"
