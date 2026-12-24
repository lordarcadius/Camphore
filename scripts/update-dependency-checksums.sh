#!/usr/bin/env bash
# Writes the SHA-256 of all Gradle libraries and plugins to gradle/verification-metadata.xml,
# and the libraries that ship in the app to app/gradle.lockfile.
# Run it when a version changes, and read the diff before you commit it.
# - builds and checks everything, because Gradle only writes the files that a task needs
# - refreshes the dependencies, because Gradle leaves out some files that are in its cache already
# - adds the aapt2 of macOS and Windows, because Gradle only downloads the one for this computer
# - deletes the settings-gradle.lockfile that Gradle writes too, because it is empty
# - needs GNU sed, so it runs on Linux and in Git Bash on Windows, and not on macOS
set -euo pipefail
cd "$(dirname "$0")/.."
metadata=gradle/verification-metadata.xml

if [[ $(sed --version 2>/dev/null) != *GNU* ]]; then
    echo "This script needs GNU sed." >&2
    exit 1
fi

./gradlew --write-verification-metadata sha256 --write-locks --rerun-tasks --refresh-dependencies \
    test lintDebug assembleDebug :app:assembleRelease assembleDebugAndroidTest
rm -f settings-gradle.lockfile

versions=$(sed -n 's/.*group="com.android.tools.build" name="aapt2" version="\([^"]*\)".*/\1/p' "$metadata")
for version in $versions; do
    for os in linux osx windows; do
        file=aapt2-$version-$os.jar
        if ! grep -qF "name=\"$file\"" "$metadata"; then
            sha256=$(curl --fail --silent --show-error "https://dl.google.com/android/maven2/com/android/tools/build/aapt2/$version/$file" | sha256sum | cut -d ' ' -f 1)
            entry="         <artifact name=\"$file\">\n            <sha256 value=\"$sha256\" origin=\"Added by $(basename "$0")\"/>\n         </artifact>"
            sed -i "/<artifact name=\"aapt2-$version.pom\">/i\\$entry" "$metadata"
        fi
    done
done
