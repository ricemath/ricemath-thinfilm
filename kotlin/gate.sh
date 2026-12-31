#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, build, tests and the example of the page.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."

command -v kotlinc >/dev/null 2>&1 || { printf 'MISSING TOOL: kotlinc\n' >&2; exit 1; }
fail() { echo "kotlin/gate.sh: ERROR: $*" >&2; exit 1; }
command -v javac >/dev/null 2>&1 || { printf 'MISSING TOOL: javac\n' >&2; exit 1; }
command -v java >/dev/null 2>&1 || { printf 'MISSING TOOL: java\n' >&2; exit 1; }
STDLIB="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || { printf 'MISSING TOOL: kotlin-stdlib.jar\n' >&2; exit 1; }

python3 tools/gen_kotlin.py --check || fail "tools/gen_kotlin.py --check found a difference; run tools/gen_kotlin.py"

cargo build --release --offline --locked -p ricemath-thinfilm-capi
LIB="$PWD/target/release/libricemath_thinfilm_capi.so"
[ -f "$LIB" ] || fail "the native library was not built"

OUT=target/kotlin
mkdir -p "$OUT/java" "$OUT/main" "$OUT/test" "$OUT/example"
javac --release 22 -d "$OUT/java" java/src/main/java/com/ricemath/thinfilm/*.java
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" kotlin/src/main/kotlin -d "$OUT/main"
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/main" kotlin/src/test/kotlin -d "$OUT/test"

run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.thinfilm.lib="$LIB" "$@"
}
CP="$OUT/java:$OUT/main:$OUT/test:$STDLIB"
for name in coverage replay errors page; do
  run -cp "$CP" com.ricemath.thinfilm.kotlin.TestMainKt "$name"
done

# The example and its output come from the page.
awk '/^## Example$/{s=1;next} s&&/^```kotlin$/{c=1;next} c&&/^```$/{exit} c{print}' kotlin/README.md > "$OUT/example/Example.kt"
awk '/^## Example$/{s=1;next} s&&/^Output:$/{o=1;next} o&&/^```text$/{c=1;next} c&&/^```$/{exit} c{print}' kotlin/README.md > "$OUT/example/expected.txt"
[ -s "$OUT/example/Example.kt" ] || fail "the page has no example"
[ -s "$OUT/example/expected.txt" ] || fail "the page has no example output"
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/main" "$OUT/example/Example.kt" -d "$OUT/example/classes"
run -cp "$OUT/java:$OUT/main:$OUT/example/classes:$STDLIB" ExampleKt > "$OUT/example/actual.txt"
diff -u "$OUT/example/expected.txt" "$OUT/example/actual.txt" || fail "the example output differs from the page"
echo "Kotlin gate ok"
