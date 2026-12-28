#!/usr/bin/env bash
# Gate of the Visual Basic package: build, tests and the example of the page.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
fail() { echo "vb/gate.sh: ERROR: $*" >&2; exit 1; }

OUT=target/vb
mkdir -p "$OUT/nosrc" "$OUT/example"

cargo build --release --offline --locked -p ricemath-thinfilm-capi
LIB="$PWD/target/release/libricemath_thinfilm_capi.so"
[ -f "$LIB" ] || fail "the native library was not built"

# The replay data: the same command as the C# step of tools/gate.sh, with its output in target/vb/.
cargo run --offline --locked --quiet -p ricemath-thinfilm-wasm --example fixture_results > "$OUT/fixture_results.tsv"
[ -s "$OUT/fixture_results.tsv" ] || fail "the replay data is empty"

for project in vb/example/Example.vbproj vb/tests/RiceMath.Thinfilm.Vb.Tests.vbproj; do
  dotnet restore "$project" "-p:RestoreSources=$PWD/$OUT/nosrc"
  dotnet build "$project" -c Release --no-restore -warnaserror
done

export RICEMATH_THINFILM_LIB="$LIB"
dotnet "$OUT/bin/RiceMath.Thinfilm.Vb.Tests/Release/net10.0/RiceMath.Thinfilm.Vb.Tests.dll" \
  "$OUT/fixture_results.tsv" tests/data/uncertain_reference.tsv

# The example and its output come from the page.
awk '/^## Example$/{s=1;next} s&&/^```vb$/{c=1;next} c&&/^```$/{exit} c{print}' vb/README.md > "$OUT/example/Program.vb"
awk '/^## Example$/{s=1;next} s&&/^```text$/{c=1;next} c&&/^```$/{exit} c{print}' vb/README.md > "$OUT/example/expected.txt"
[ -s "$OUT/example/Program.vb" ] || fail "the page has no example"
[ -s "$OUT/example/expected.txt" ] || fail "the page has no example output"
diff -u "$OUT/example/Program.vb" vb/example/Program.vb || fail "the example of the page differs from vb/example/Program.vb"
dotnet "$OUT/bin/Example/Release/net10.0/Example.dll" > "$OUT/example/actual.txt"
diff -u "$OUT/example/expected.txt" "$OUT/example/actual.txt" || fail "the example output differs from the page"
echo "Visual Basic gate ok"
