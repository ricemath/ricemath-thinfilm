#!/usr/bin/env bash
# Build the Python source package into OUT_FOLDER. maturin takes LICENSE-MIT, LICENSE-APACHE and NOTICE
# from the root crate and stops when python/ holds copies of them ("was already added"). So the copies
# are moved out of python/ before maturin runs, and put back by a trap at EXIT, also after a failure.
# Usage: build_sdist.sh OUT_FOLDER     (MATURIN overrides the command, for example "python -m maturin")
set -euo pipefail
if [ "$#" -ne 1 ]; then
  echo "usage: build_sdist.sh OUT_FOLDER" >&2
  exit 2
fi
repo=$(cd "$(dirname "$0")/../.." && pwd)
mkdir -p "$1"
out=$(cd "$1" && pwd)
stash=$(mktemp -d "${TMPDIR:-/tmp}/build-sdist.XXXXXX")
moved=()
restore() {
  local name
  for name in ${moved[@]+"${moved[@]}"}; do
    mv -f "$stash/$name" "$repo/python/$name"
  done
  rm -rf "$stash"
}
trap restore EXIT
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ -e "$repo/python/$name" ]; then
    mv "$repo/python/$name" "$stash/$name"
    moved+=("$name")
  fi
done
cd "$repo/python"
${MATURIN:-maturin} sdist --out "$out"
