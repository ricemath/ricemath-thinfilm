#!/usr/bin/env bash
# Gate of the Swift package: generator check, build, tests, example against the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

fail() { echo "swift gate: ERROR: $*" >&2; exit 1; }

python3 -I tools/gen_swift.py --check || fail "generated files differ: run python3 -I tools/gen_swift.py"

cargo build --release --offline --locked -p ricemath-thinfilm-capi
lib="$PWD/target/release"
[ -f "$lib/libricemath_thinfilm_capi.so" ] || fail "libricemath_thinfilm_capi.so was not built"

mkdir -p target/swift
# The replay data is the reference file that the Java replay reads; it is in the repository.
export RICEMATH_REPLAY_DATA="$PWD/tests/data/uncertain_reference.tsv"
[ -f "$RICEMATH_REPLAY_DATA" ] || fail "replay data is missing: $RICEMATH_REPLAY_DATA"

flags=(--package-path swift --scratch-path "$PWD/target/swift"
       -Xswiftc -warnings-as-errors -Xlinker "-L$lib" -Xlinker -rpath -Xlinker "$lib")

output=$(swift test "${flags[@]}" 2>&1) || { echo "$output"; fail "swift test failed"; }
echo "$output"
count=$(printf '%s\n' "$output" | sed -n 's/^.*Test Suite .All tests. passed.*$//p; s/^[[:space:]]*Executed \([0-9][0-9]*\) tests\{0,1\}, with 0 failures.*$/\1/p' | tail -n 1)
[ -n "$count" ] && [ "$count" -gt 0 ] || fail "no XCTest test was executed"
if printf '%s\n' "$output" | grep -qi "skipped"; then fail "a test was skipped"; fi
echo "swift gate: $count XCTest tests executed"

swift build "${flags[@]}" --product RiceMathThinfilmExample
example_out=$(swift run "${flags[@]}" RiceMathThinfilmExample 2>/dev/null)
EXAMPLE_OUT="$example_out" python3 -I - <<'PY'
import os
import re
import sys
from pathlib import Path

page = Path("swift/README.md").read_text()
source = Path("swift/Sources/RiceMathThinfilmExample/main.swift").read_text()
code = re.search(r"```swift\n(.*?)```", page, re.DOTALL)
shown = re.search(r"\nOutput:\n\n```text\n(.*?)```", page, re.DOTALL)
if code is None or shown is None:
    sys.exit("swift gate: ERROR: the page has no example or no output block")
if code.group(1).strip() != source.strip():
    sys.exit("swift gate: ERROR: the example of the page differs from the example program")
if shown.group(1).strip() != os.environ["EXAMPLE_OUT"].strip():
    sys.exit("swift gate: ERROR: the output of the example differs from the page")
print("swift gate: the example runs and agrees with the page")
PY

python3 tools/check_pages.py
echo "swift gate: ok"
