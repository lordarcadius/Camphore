#!/usr/bin/env bash
# Installs the pinned Halide, CMake and Ninja into .kernel-tools/.
# The packages hold programs, not Python code, so any Python 3 with pip can fetch them.
set -euo pipefail
cd "$(dirname "$0")/.."

if cmp -s kernels/requirements.txt .kernel-tools/requirements.txt; then
    echo "Halide, CMake and Ninja are up to date in .kernel-tools/"
    exit
fi

# On Windows, python3 can be missing or only a link to the Microsoft Store.
python=python3
"$python" -m pip --version >/dev/null 2>&1 || python=python

"$python" -m pip install --upgrade --target .kernel-tools \
    --only-binary :all: --python-version 3.12 --ignore-requires-python \
    --require-hashes -r kernels/requirements.txt
cp kernels/requirements.txt .kernel-tools/
