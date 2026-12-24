#!/usr/bin/env bash
# Checks that every commit in base..head has a Signed-off-by line of its author (git commit -s).
# - merge commits are skipped
# - checks the whole history of head if base is not a known commit, as after a force push
# Usage: check-dco.sh <base> <head>
set -euo pipefail
cd "$(dirname "$0")/.."

range=$2
if git cat-file -e "$1^{commit}" 2>/dev/null; then
    range=$1..$2
fi
commits=$(git rev-list --no-merges "$range")
failed=0

for commit in $commits; do
    author=$(git show -s --format='%an <%ae>' "$commit")
    signoffs=$(git show -s --format='%(trailers:key=Signed-off-by,valueonly)' "$commit")
    if ! grep -qixF -- "$author" <<<"$signoffs"; then
        echo "FAIL no sign-off by the author: $(git show -s --format='%h %s' "$commit")"
        failed=1
    fi
done

echo "Checked $(wc -w <<<"$commits") commits."
if [ "$failed" = 1 ]; then
    echo "See the sign-off section in CONTRIBUTING.md."
fi
exit "$failed"
