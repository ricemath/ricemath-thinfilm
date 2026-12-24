#!/usr/bin/env bash
# Build the COBOL uncertainty calls with cobc and run the tests, the example and the old replay.
# Needs the C library: cargo build --release -p ricemath-thinfilm-capi. Run from the repository root.
set -euo pipefail
obj="${RICEMATH_COBOL_OBJ:-target/cobol}"
lib="$(cd "${RICEMATH_CAPI_LIB:-target/release}" && pwd)"
mkdir -p "$obj"
python3 -I cobol/tools/gen_uncertain.py "$obj/cases.txt"
git diff --quiet -- cobol/copy || { echo "cobol/tools/gen_uncertain.py changed a generated copybook"; exit 1; }
cc="cobc -x -Q -Wl,--no-as-needed -fformat=variable -fnot-reserved=DETAIL,SD -I cobol/copy"
export LD_LIBRARY_PATH="$lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
# The old replay program compiles without a change and gives the same output.
python3 -I cobol/tools/gen_replay.py "$lib/libricemath_thinfilm_capi.so" "$obj/replay_cases.txt" "$obj/replay.cob"
cmp "$obj/replay.cob" cobol/tests/replay.cob
$cc -o "$obj/replay" cobol/tests/replay.cob -L"$lib" -lricemath_thinfilm_capi
"$obj/replay" "$obj/replay_cases.txt" | tail -n 1
# The new calls.
$cc -o "$obj/check_uncertain" cobol/tests/check_uncertain.cob cobol/src/rmucall.cob cobol/src/rmnote.cob \
  -L"$lib" -lricemath_thinfilm_capi
"$obj/check_uncertain" "$obj/cases.txt"
$cc -o "$obj/brewster_u" cobol/example/brewster_u.cob cobol/src/rmucall.cob cobol/src/rmnote.cob \
  -L"$lib" -lricemath_thinfilm_capi
"$obj/brewster_u" | tee "$obj/brewster_u.out"
grep -q "near_limit" "$obj/brewster_u.out"
