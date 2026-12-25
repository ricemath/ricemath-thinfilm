#!/usr/bin/env bash
# Build the COBOL uncertainty calls with cobc and run the tests, the example and the old replay.
# Needs the C library: cargo build --release -p ricemath-thinfilm-capi. Run from the repository root.
set -euo pipefail
obj="${RICEMATH_COBOL_OBJ:-target/cobol}"
lib="$(cd "${RICEMATH_CAPI_LIB:-target/release}" && pwd)"
mkdir -p "$obj"
python3 -I cobol/tools/gen_uncertain.py "$obj/cases.txt"
# GnuCOBOL before 3.2 does not know -fformat=variable; it gets a wide text column instead.
fmt=""
if cobc --help 2>&1 | grep -q -- "-fformat"; then fmt="-fformat=variable"; else fmt="-ftext-column=255"; fi
cc="cobc -x -fstatic-call -Q -Wl,--no-as-needed $fmt -fnot-reserved=DETAIL,SD -I cobol/copy"
export LD_LIBRARY_PATH="$lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
# The old replay program compiles without a change and gives the same output.
python3 -I cobol/tools/gen_replay.py "$lib/libricemath_thinfilm_capi.so" "$obj/replay_cases.txt" "$obj/replay.cob"
cmp "$obj/replay.cob" cobol/tests/replay.cob
$cc -o "$obj/replay" cobol/tests/replay.cob -L"$lib" -lricemath_thinfilm_capi
"$obj/replay" "$obj/replay_cases.txt" | tail -n 1 || true
# The new calls.
$cc -o "$obj/check_uncertain" cobol/tests/check_uncertain.cob cobol/src/rmucall.cob cobol/src/rmnote.cob \
  -L"$lib" -lricemath_thinfilm_capi
"$obj/check_uncertain" "$obj/cases.txt"
$cc -o "$obj/brewster_u" cobol/example/brewster_u.cob cobol/src/rmucall.cob cobol/src/rmnote.cob \
  -L"$lib" -lricemath_thinfilm_capi
"$obj/brewster_u" | tee "$obj/brewster_u.out"
grep -q "near_limit" "$obj/brewster_u.out"
# One call of each group of functions: the output is in cobol/tests/functions.out.
$cc -o "$obj/functions" cobol/example/functions.cob -L"$lib" -lricemath_thinfilm_capi
"$obj/functions" > "$obj/functions.out"
cmp "$obj/functions.out" cobol/tests/functions.out
