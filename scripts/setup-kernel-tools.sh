#!/usr/bin/env bash
# Installs the pinned Halide, CMake and Ninja into .kernel-tools/.
# The packages hold programs, not Python code, so any Python 3 with pip can fetch them.
set -euo pipefail
cd "$(dirname "$0")/.."

python3 -m pip install --upgrade --target .kernel-tools \
    --only-binary :all: --python-version 3.12 --ignore-requires-python \
    --require-hashes -r kernels/requirements.txt
