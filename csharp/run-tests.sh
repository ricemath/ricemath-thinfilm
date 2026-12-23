#!/usr/bin/env bash
# Run the C# tests from the repository root against the release C library.
set -euo pipefail
cd "$(dirname "$0")/.."
export RICEMATH_THINFILM_LIB="$PWD/target/release/libricemath_thinfilm_capi.so"
dotnet target/csharp/bin/Tests/Debug/net10.0/Tests.dll target/csharp/fixture_results.tsv
