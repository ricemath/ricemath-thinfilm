#!/usr/bin/env bash
# Gate of the PHP package: generator check, build, syntax, tests and the example of the page.
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || dirname "$(dirname "$(readlink -f "$0")")")"

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "gate: ERROR: PHP is older than 8.2"; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "gate: ERROR: the PHP extension ffi is not loaded"; exit 1; }

echo "PHP: generated files are current"
python3 -I tools/gen_php.py --check
cargo build --release --offline --locked -p ricemath-thinfilm-capi
mkdir -p target/php
LIB="$PWD/target/release/libricemath_thinfilm_capi.so"
[ -f "$LIB" ] || { echo "gate: ERROR: $LIB was not built"; exit 1; }

while IFS= read -r file; do php -l "$file" >/dev/null; done < <(find php -name '*.php' | sort)

for test in coverage replay errors loader page; do
  echo "PHP test: $test"
  RICEMATH_THINFILM_LIB="$LIB" php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 "php/tests/$test.php"
done
echo "PHP package tests passed"
