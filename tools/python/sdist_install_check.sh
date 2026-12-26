#!/usr/bin/env bash
# Install the source package in a new virtual environment with no built C library, then replay.
# Usage: sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail
sdist_dir=$(cd "$1" && pwd)
results=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
repo=$(cd "$(dirname "$0")/../.." && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")
trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$work"' EXIT
unset RICEMATH_THINFILM_LIB PYTHONPATH
archive=$(find "$sdist_dir" -maxdepth 1 -name 'pyrmaththinfilm-*.tar.gz' | head -n 1)
[ -n "$archive" ] || { echo "sdist_install_check: no .tar.gz in $sdist_dir" >&2; exit 1; }
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
if "$py" -c "import maturin" 2>/dev/null; then
  "$py" -m pip install --quiet --no-deps --no-build-isolation "$archive"
else
  mkdir "$work/src" "$work/wheels"
  tar -xzf "$archive" -C "$work/src"
  top=$(find "$work/src" -mindepth 1 -maxdepth 1 -type d | head -n 1)
  # The checked copy of the shared number crate is kept out of the package; until ricemath-core 0.1.3
  # is published, the patch lines need it next to the unpacked source.
  mkdir -p "$top/vendor/generated"
  cp -R "$repo/vendor/generated/num-core" "$top/vendor/generated/num-core"
  (cd "$top" && maturin build --release --offline -o "$work/wheels")
  "$py" -m pip install --quiet --no-deps --no-index "$work"/wheels/pyrmaththinfilm-*.whl
fi
site=$("$py" -c "import importlib.util, pathlib; print(pathlib.Path(importlib.util.find_spec('pyrmaththinfilm').origin).parent)")
if [ -e "$site/_lib" ]; then
  echo "sdist_install_check: _lib/ exists in the install: $site/_lib" >&2
  exit 1
fi
"$py" -c '
import sys
from pathlib import Path
import pyrmaththinfilm._native as n
name = Path(n.lib._name).name
if "_native_pyo3" not in name:
    sys.exit("ctypes layer loaded " + name + ", not the module file")
'
mkdir "$work/run"
cd "$work/run"
PYRMATHTHINFILM_WHEEL="$archive" RICEMATH_THINFILM_RESULTS="$results" PYTHONDONTWRITEBYTECODE=1 \
  "$py" -m pytest -q -p no:cacheprovider --rootdir . "$repo/python/tests/test_replay.py"
