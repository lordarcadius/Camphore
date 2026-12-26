#!/usr/bin/env bash
# Checks all Kotlin files with ktlint (format) and detekt (code problems).
# - fetches both tools into .lint-tools/ once, pinned by SHA-256
# - needs Java 17 or later (tried with 17, 21, 24 and 25). detekt fails on Java 25 if it gets --jdk-home.
# Usage: lint-kotlin.sh [--fix]   --fix lets ktlint correct the format
set -euo pipefail
cd "$(dirname "$0")/.."

# The sha256sum of macOS has no --status and no --quiet.
has_sha256() {
    [ "$(sha256sum "$1" 2>/dev/null | cut -d ' ' -f 1)" = "$2" ]
}

fetch() {
    local file=.lint-tools/$1 url=$2 sha256=$3
    if ! has_sha256 "$file" "$sha256"; then
        mkdir -p .lint-tools
        curl --fail --silent --show-error --location --output "$file" "$url"
        has_sha256 "$file" "$sha256" || { echo "$file has a wrong SHA-256" >&2; exit 1; }
    fi
}

fetch ktlint-2.0.0.jar \
    https://github.com/ktlint/ktlint/releases/download/2.0.0/ktlint \
    863fb449dff3d682a28eef9d00efec86e7da80228a413a11d235eda7472478e5
fetch detekt-1.23.8.jar \
    https://repo1.maven.org/maven2/io/gitlab/arturbosch/detekt/detekt-cli/1.23.8/detekt-cli-1.23.8-all.jar \
    3afe89a11120303c73c9bdda3d8fe558dd9070a6937d27819ddc04b275381245

format=
if [ "${1:-}" = --fix ]; then
    format=--format
fi
failed=0

java -jar .lint-tools/ktlint-2.0.0.jar ${format:+"$format"} --log-level=error '**/*.kt' '**/*.kts' '!**/build/**' || failed=1
java -jar .lint-tools/detekt-1.23.8.jar --build-upon-default-config --config detekt.yml --baseline detekt-baseline.xml \
    --base-path . --input . --includes '**/*.kt,**/*.kts' --excludes '**/build/**' || failed=1

exit "$failed"
