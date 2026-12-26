#!/usr/bin/env bash
# Runs the checks that need no device: format, lint, unit tests, and schemas/ against the Rust types.
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/tools-env.sh

./scripts/lint-kotlin.sh
cargo fmt --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
./gradlew test lintDebug
