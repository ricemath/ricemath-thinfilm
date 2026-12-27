#!/usr/bin/env bash
# Build the npm package contents of wasm/js/: the release module and the licence files.
# The copied files are git-ignored; a built .wasm file is never committed.
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"
cargo build --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml "$@"
cp target/wasm32-unknown-unknown/release/ricemath_thinfilm_wasm.wasm wasm/js/thinfilm.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
cmp NOTICE wasm/js/NOTICE || { echo "wasm/js/NOTICE differs from NOTICE" >&2; exit 1; }
echo "wasm/build-npm.sh: wasm/js/thinfilm.wasm and licence files ready"
