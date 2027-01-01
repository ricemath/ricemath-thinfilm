#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
export GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
# Match the tool locations used by the language gates before checking prerequisites.
export PATH="$PATH:$HOME/.local/opt/gnatcheck/gate-bin:$HOME/.local/rlang/bin"
J="-j 2"

step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || { printf 'MISSING TOOL: %s\n' "$1" >&2; exit 1; }; }

# Report every absent prerequisite before generating files or starting a build.
require_tools() {
  local missing=0 tool installed='' target module component name
  for tool in "$@"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      printf 'MISSING TOOL: %s\n' "$tool" >&2
      missing=1
    fi
  done
  if command -v rustup >/dev/null 2>&1; then
    if installed=$(rustup target list --installed); then
      for target in thumbv7em-none-eabihf wasm32-unknown-unknown aarch64-unknown-linux-gnu x86_64-pc-windows-gnu; do
        case " ${installed//$'\n'/ } " in
          *" $target "*) ;;
          *) printf 'MISSING TOOL: %s\n' "$target" >&2; missing=1 ;;
        esac
      done
    else
      printf 'MISSING TOOL: rustup target list --installed\n' >&2
      missing=1
    fi
  fi
  if command -v cargo >/dev/null 2>&1; then
    for component in fmt clippy; do
      name=$component
      [ "$component" != fmt ] || name=rustfmt
      if ! cargo "$component" --version >/dev/null 2>&1; then
        printf 'MISSING TOOL: %s\n' "$name" >&2; missing=1
      fi
    done
  fi
  if command -v perl >/dev/null 2>&1; then
    for module in FFI::Platypus Test2::V0; do
      if ! perl -M"$module" -e1 >/dev/null 2>&1; then
        printf 'MISSING TOOL: %s\n' "$module" >&2; missing=1
      fi
    done
  fi
  if command -v python3 >/dev/null 2>&1; then
    for module in pytest pip venv; do
      if ! python3 -c "import $module" >/dev/null 2>&1; then
        printf 'MISSING TOOL: %s\n' "$module" >&2; missing=1
      fi
    done
  fi
  for module in @types/node typescript-eslint; do
    if [ ! -d "$JS_TOOLS/node_modules/$module" ]; then
      printf 'MISSING TOOL: %s\n' "$module" >&2; missing=1
    fi
  done
  if command -v Rscript >/dev/null 2>&1; then
    for module in testthat codetools; do
      if ! Rscript -e "if (!requireNamespace('$module', quietly = TRUE)) quit(status = 1)" >/dev/null 2>&1; then
        printf 'MISSING TOOL: %s\n' "$module" >&2; missing=1
      fi
    done
  fi
  if command -v gprls >/dev/null 2>&1 && ! gprls -P aunit >/dev/null 2>&1; then
    printf 'MISSING TOOL: AUnit\n' >&2; missing=1
  fi
  if command -v php >/dev/null 2>&1 && ! php -r 'exit(extension_loaded("ffi") ? 0 : 1);' >/dev/null 2>&1; then
    printf 'MISSING TOOL: PHP ffi\n' >&2; missing=1
  fi
  [ "$missing" -eq 0 ] || exit 1
}

require_tools c++ cargo cc clang-tidy cppcheck g++ gcc go gofmt gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker prove \
  python3 ruff rustup staticcheck tsc eslint prettier qemu-aarch64 aarch64-linux-gnu-gcc \
  gprbuild gprls gnatformat gnatcheck gnatprove gfortran cobc maturin R Rscript \
  x86_64-w64-mingw32-gcc wine java javac javadoc jar dotnet kotlinc php swift \
  bash sh dirname readlink git find sort grep sed awk head tail cut tee cat cmp diff \
  mkdir mktemp cp mv ln tar gzip env pkg-config make rustc nm

cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "basics: files, versions, workflows, links, words, crate file"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "retired macOS runners: no workflow file names macos-13 or macos-14"
python3 -I tools/check_wheels_runners.py
python3 -I tools/test_check_wheels_runners.py

step "python/pyproject.toml version equals the root Cargo.toml version"
python3 -I tools/check_python_version.py
python3 -I tools/test_check_python_version.py

step "bibliography: sources and methods of the public functions"
python3 -I tests/bibliography/test_bibliography.py
python3 -I tools/bibliography.py --check

step "user text: no plan row, task name or private file name in user pages and citations"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
node --input-type=module - <<'JS'
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const folder = '.github/workflows';
if (existsSync(folder)) {
  const pin = /^\s*(?:-\s*)?uses:\s+[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)*@[0-9a-fA-F]{40} # \S.*$/;
  for (const file of readdirSync(folder).filter((name) => name.endsWith('.yml'))) {
    const lines = readFileSync(`${folder}/${file}`, 'utf8').split('\n');
    for (const [index, line] of lines.entries()) {
      if (/^\s*(?:-\s*)?uses:/.test(line) && !pin.test(line)) {
        console.error(`gate: ERROR: ${folder}/${file}:${index + 1}: action must use a full commit hash and # TAG`);
        process.exitCode = 1;
      }
    }
  }
}
JS

step "PyPI publish job: py-v* tag trigger, publish needs the build, pypi environment, id-token only in publish"
python3 -I - <<'PYTHON'
import re
import sys
from pathlib import Path

path = Path(".github/workflows/wheels.yml")
try:
    text = path.read_text(encoding="utf-8")
except OSError as error:
    sys.exit(f"PyPI publish job: {error}")


def fail(message):
    sys.exit(f"PyPI publish job: {message}")


trigger = re.search(r"^on:\n  push:\n    tags: \[(.*?)\]\n  workflow_dispatch:\n", text, re.M)
if not trigger:
    fail("the trigger must be push tags and workflow_dispatch")
tags = [item.strip().strip('"') for item in trigger.group(1).split(",") if item.strip()]
if tags != ["py-v*"]:
    fail(f"the tag trigger must be exactly py-v*, found {tags}")
if not re.search(r"^  wheels:\s*$", text, re.M):
    fail("the build job wheels is missing")
publish = re.search(r"^  publish:\s*$(.*?)(?=^  \S|\Z)", text, re.M | re.S)
if not publish:
    fail("the job publish is missing")
block = publish.group(0)
if not re.search(r"^    needs: wheels\s*$", block, re.M):
    fail("publish must need the build job wheels")
if "startsWith(github.ref, 'refs/tags/py-v')" not in block:
    fail("publish must run only for refs/tags/py-v")
if not re.search(r"^      name: pypi\s*$", block, re.M):
    fail("publish must use environment pypi")
if not re.search(r"^      url: https://pypi\.org/p/pyrmaththinfilm\s*$", block, re.M):
    fail("the environment url must be https://pypi.org/p/pyrmaththinfilm")
if text.count("id-token: write") != 1 or block.count("id-token: write") != 1:
    fail("id-token: write must appear only in publish")
if "pyproject.toml" not in block or "TAG#py-v" not in block:
    fail("publish must check the version of python/pyproject.toml against the tag")
if "pypa/gh-action-pypi-publish@" not in block or "packages-dir: dist" not in block:
    fail("publish must publish dist with pypa/gh-action-pypi-publish")
print("PyPI publish job: trigger, needs, environment, id-token and version check are in place")
PYTHON

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PYTHON'
import json
import re
import sys
from pathlib import Path

try:
    citation = Path("CITATION.cff").read_text(encoding="utf-8")
    fields = {}
    for line in citation.splitlines():
        match = re.match(r"^(cff-version|title|license):\s*(.*?)\s*$", line)
        if match:
            key, value = match.groups()
            if key in fields:
                raise ValueError(f"duplicate CITATION.cff {key}")
            fields[key] = json.loads(value) if value.startswith('"') else value
        owner = re.match(r"^\s*(?:-\s*)?(orcid|doi|date-released)\s*:\s*(.*?)\s*$", line)
        if owner and owner[2] != '""':
            raise ValueError(f"CITATION.cff {owner[1]} must be absent or \"\"")
    if fields.get("cff-version") != "1.2.0":
        raise ValueError("CITATION.cff requires cff-version: 1.2.0")
    if not isinstance(fields.get("title"), str) or not fields["title"].strip():
        raise ValueError("CITATION.cff requires a title")
    if fields.get("license") != "MIT OR Apache-2.0":
        raise ValueError("CITATION.cff requires license MIT OR Apache-2.0")
    zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
    if not isinstance(zenodo, dict):
        raise ValueError(".zenodo.json must be an object")
    if zenodo.get("title") != fields["title"]:
        raise ValueError("release titles must match")
    if zenodo.get("license") != "MIT OR Apache-2.0":
        raise ValueError(".zenodo.json requires license MIT OR Apache-2.0")
    for key in ("doi", "publication_date"):
        if zenodo.get(key) != "":
            raise ValueError(f".zenodo.json {key} must be empty")
    creators = zenodo.get("creators")
    if not isinstance(creators, list) or not creators:
        raise ValueError(".zenodo.json requires creators")
    for creator in creators:
        if not isinstance(creator, dict) or creator.get("orcid") != "":
            raise ValueError("each .zenodo.json creator orcid must be empty")
except (OSError, ValueError) as error:
    sys.exit(f"release files: {error}")
PYTHON

step "crates.io package: file list and size"
python3 -I - <<'PYTHON'
import os
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

FIXED = ("Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
         "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff")
FOLDERS = ("src/", "tests/", "examples/")
# Extra paths of the Cargo.toml include list; a name that ends in "/" is a folder.
EXTRA = ("docs/validation-report.json", "docs/release-checklist-0.1.md", "spec/")
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def allowed(path):
    if path in FIXED or path.startswith(FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


try:
    result = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                            capture_output=True, text=True, check=False)
except OSError as error:
    sys.exit(f"crates.io package: cargo package --list failed: {error}")
if result.returncode != 0:
    sys.exit(f"crates.io package: cargo package --list failed (exit {result.returncode}):\n"
             f"{result.stderr.strip()}")
files = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in files:
    if not allowed(path):
        sys.exit(f"crates.io package: path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in files:
        sys.exit(f"crates.io package: required file missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in files:
            if Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    sys.exit(f"crates.io package: archive is {size} bytes, larger than {LIMIT} bytes")
print(f"crates.io package: {len(files)} files, archive {size} bytes")
PYTHON

step "crates.io package: cargo test in the unpacked package (no python3, node or git on PATH)"
# The crate needs ricemath-core 0.1.3, which is not on crates.io yet, and cargo ignores [patch.crates-io]
# of a package. So the --config below sets the patch, and the copy of vendor/generated/num-core into the
# unpacked folder is only for this test.
(
  patch='patch.crates-io.ricemath-core.path="vendor/generated/num-core"'
  repo="$PWD"
  # cargo runs first, so a failure of cargo ends this step with the exit code of cargo.
  cargo package --no-verify --allow-dirty --offline --config "$patch" >/dev/null
  work=$(mktemp -d /tmp/ricemath-thinfilm-package.XXXXXX)
  trap 'find "$work" -depth -delete' EXIT
  crates=("$repo"/target/package/ricemath-thinfilm-*.crate)
  [ "${#crates[@]}" -eq 1 ] && [ -f "${crates[0]}" ] || fail "package test: expected exactly one .crate file"
  tar -xzf "${crates[0]}" -C "$work"
  unpacked=("$work"/ricemath-thinfilm-*/)
  [ "${#unpacked[@]}" -eq 1 ] || fail "package test: expected one unpacked folder"
  mkdir -p "${unpacked[0]}vendor/generated" "$work/bin"
  cp -R "$repo/vendor/generated/num-core" "${unpacked[0]}vendor/generated/num-core"
  for tool in cargo rustc cc gcc ld as ar; do
    ln -s "$(command -v "$tool")" "$work/bin/$tool" || fail "package test: tool $tool not found"
  done
  mkdir -p "$repo/target/package-test"
  (
    cd "${unpacked[0]}"
    env -u RICEMATH_REPO_TESTS PATH="$work/bin" CARGO_TARGET_DIR="$repo/target/package-test" \
      cargo test --offline --config "$patch" 2>&1 | tee "$work/test.log"
  ) || fail "package test: cargo test failed in the unpacked package"
  passed=$(sed -n 's/^test result: ok\. \([0-9][0-9]*\) passed.*/\1/p' "$work/test.log" | awk '{ n += $1 } END { print n + 0 }')
  [ "${passed:-0}" -gt 0 ] || fail "package test: no test ran in the unpacked package"
  echo "package test: $passed tests passed in the unpacked package"
)

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "NOTICE has the licence texts of the compiled crates (third_party_notices --check)"
python3 -I tools/third_party_notices.py --check || fail "NOTICE is old; run python3 -I tools/third_party_notices.py --write"

step "GitHub Actions pins are 40-hex shas, no nonexistent publish pin (standard-library check)"
python3 -I tools/check_action_pins.py
python3 -I tools/check_action_pins.py --self-test

step "npm workflow: publish only on npm-v tag from environment npm, manual run is a dry run (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "user pages: plain words, Languages line, footer (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "Ada uncertainty coverage (C header against ada/)"
python3 -I tests/test_ada_uncertainty_coverage.py --self-test
python3 -I tests/test_ada_uncertainty_coverage.py --check
python3 -I tests/test_ada_uncertainty_coverage.py --check-copy-removed

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  echo "old Python name prefix: rename to pyrmath" >&2
  exit 1
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "go/ coverage: every _u and _propagate form of the C header has a go/ form"
cargo test --offline --locked $J --test go_uncertain_coverage

step "cargo test"
cargo test --offline --locked $J --workspace

step "cargo test and clippy with the feature simd"
cargo test --offline --locked $J -p ricemath-thinfilm --features simd
cargo clippy --offline --locked $J -p ricemath-thinfilm --all-targets --features simd -- -D warnings

step "plain scalar benchmark document checks"
cargo test --offline --locked $J -p ricemath-thinfilm --bench plain_calls

step "batch benchmark document and README checks"
cargo test --offline --locked $J -p ricemath-thinfilm --bench batch --features simd

step "ARM64 NEON clippy and batch tests"
if rustup target list --installed | grep -qx aarch64-unknown-linux-gnu; then
  cargo clippy --offline --locked $J -p ricemath-thinfilm --all-targets \
    --target aarch64-unknown-linux-gnu --features simd -- -D warnings
  if command -v qemu-aarch64 >/dev/null 2>&1 && \
     command -v aarch64-linux-gnu-gcc >/dev/null 2>&1; then
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER=qemu-aarch64 \
    QEMU_LD_PREFIX="${QEMU_LD_PREFIX:-/usr/aarch64-linux-gnu}" \
      cargo test --offline --locked $J -p ricemath-thinfilm \
        --target aarch64-unknown-linux-gnu --features simd --test batch
  else
    require_tool qemu-aarch64
    require_tool aarch64-linux-gnu-gcc
  fi
else
  printf 'MISSING TOOL: aarch64-unknown-linux-gnu\n' >&2; exit 1
fi
node --test tests/simd-gate.mjs

step "validation report is current"
cargo run --offline --locked -j 2 --example validation_report | diff - docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-thinfilm-capi
mkdir -p target/capi

step "C library: parts list, pkg-config file, example built with the flags of pkg-config"
sbom_dir=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-thinfilm-capi "$sbom_dir/capi.cdx.json"
test -s "$sbom_dir/capi.cdx.json"
pc_dir=$(mktemp -d)
mkdir -p "$pc_dir/include" "$pc_dir/lib"
cp capi/include/*.h "$pc_dir/include/"
cp target/release/libricemath_thinfilm_capi.so "$pc_dir/lib/"
python3 -I tools/c_pkg_config.py "$pc_dir" ricemath_thinfilm_capi
PKG_CONFIG_PATH="$pc_dir/lib/pkgconfig" pkg-config --exists ricemath_thinfilm_capi
# shellcheck disable=SC2046
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c \
  $(PKG_CONFIG_PATH="$pc_dir/lib/pkgconfig" pkg-config --cflags --libs ricemath_thinfilm_capi) -o "$pc_dir/example"
LD_LIBRARY_PATH="$pc_dir/lib" "$pc_dir/example" > /dev/null

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_thinfilm_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-thinfilm-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_thinfilm_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_thinfilm_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_thinfilm_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath RICEMATH_REPO_TESTS=1

step "Java: Java 22 FFM compile, header coverage, replay, threads and user page"
require_tool javac
require_tool java
require_tool javadoc
mkdir -p target/java/classes
javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/thinfilm/*.java java/src/test/java/com/ricemath/thinfilm/*.java
cargo run --offline --locked $J --quiet -p ricemath-thinfilm-wasm --example fixture_results > target/java/fixture_results.tsv
java --enable-native-access=ALL-UNNAMED -Dricemath.thinfilm.lib="$PWD/target/release/libricemath_thinfilm_capi.so" -cp target/java/classes com.ricemath.thinfilm.BindingTest target/java/fixture_results.tsv
java --enable-native-access=ALL-UNNAMED -Dricemath.thinfilm.lib="$PWD/target/release/libricemath_thinfilm_capi.so" -cp target/java/classes com.ricemath.thinfilm.LoaderTest
java --enable-native-access=ALL-UNNAMED -Dricemath.thinfilm.lib="$PWD/target/release/libricemath_thinfilm_capi.so" -cp target/java/classes com.ricemath.thinfilm.PropagateTest
java --enable-native-access=ALL-UNNAMED -Dricemath.thinfilm.lib="$PWD/target/release/libricemath_thinfilm_capi.so" -cp target/java/classes com.ricemath.thinfilm.MeasuredOverloadTest
java --enable-native-access=ALL-UNNAMED -Dricemath.thinfilm.lib="$PWD/target/release/libricemath_thinfilm_capi.so" -cp target/java/classes com.ricemath.thinfilm.AmbiguityTest
java --enable-native-access=ALL-UNNAMED -Dricemath.thinfilm.lib="$PWD/target/release/libricemath_thinfilm_capi.so" -cp target/java/classes com.ricemath.thinfilm.ReplayTest tests/data/uncertain_reference.tsv
javadoc --release 22 -Xdoclint:all -Werror -quiet -d target/java/doc java/src/main/java/com/ricemath/thinfilm/*.java
python3 -I - <<'PYTHON'
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ns = {"m": "http://maven.apache.org/POM/4.0.0"}
pom = ET.parse("java/pom.xml").getroot()


def text(path):
    node = pom.find(path, ns)
    return (node.text or "").strip() if node is not None else ""


for path in ("m:groupId", "m:artifactId", "m:version", "m:name", "m:description", "m:url",
             "m:licenses/m:license/m:name", "m:developers/m:developer/m:name", "m:scm/m:url",
             "m:scm/m:connection", "m:scm/m:developerConnection"):
    if not text(path):
        sys.exit("gate: ERROR: java/pom.xml lacks " + path)
if len(pom.findall("m:licenses/m:license", ns)) != 2 or pom.find("m:dependencies", ns) is not None:
    sys.exit("gate: ERROR: java/pom.xml needs both licences and no dependency")
cargo = re.search(r'^version = "([^"]*)"', Path("Cargo.toml").read_text(), re.M).group(1)
if text("m:version") != cargo:
    sys.exit("gate: ERROR: java/pom.xml version is not the Cargo.toml version " + cargo)
workflow = Path(".github/workflows/maven.yml").read_text()
uses = [line for line in workflow.splitlines() if line.strip().lstrip("- ").startswith("uses:")]
if not uses or any("ricemath/" in line for line in uses):
    sys.exit("gate: ERROR: maven.yml uses a workflow of another repository")
if "tags: ['v*']" not in workflow or "environment: maven-central" not in workflow:
    sys.exit("gate: ERROR: maven.yml must publish on v* tags from maven-central")
PYTHON
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) platform=linux-x86_64 ;;
  Linux-aarch64) platform=linux-aarch64 ;;
  *) platform= ;;
esac
if [ -n "$platform" ]; then
  rm -rf target/java/jar-stage target/java/jar-test
  mkdir -p "target/java/jar-stage/native/$platform" target/java/jar-test
  cp target/release/libricemath_thinfilm_capi.so "target/java/jar-stage/native/$platform/"
  jar --create --file target/java/ricemath-thinfilm.jar -C target/java/classes com -C target/java/jar-stage native
  javac --release 22 -cp target/java/ricemath-thinfilm.jar -d target/java/jar-test java/src/test/java/com/ricemath/thinfilm/BindingTest.java
  env -u RICEMATH_THINFILM_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED -Djava.library.path=/nonexistent -cp target/java/ricemath-thinfilm.jar:target/java/jar-test com.ricemath.thinfilm.BindingTest target/java/fixture_results.tsv
fi

step "C#: build with no package source, format check, header coverage, replay, threads and user page"
require_tool dotnet
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
dotnet build csharp/tests/Tests.csproj -c Debug --configfile csharp/NuGet.config -warnaserror
dotnet format csharp/tests/Tests.csproj --verify-no-changes --no-restore
mkdir -p target/csharp
cargo run --offline --locked $J --quiet -p ricemath-thinfilm-wasm --example fixture_results > target/csharp/fixture_results.tsv
RICEMATH_THINFILM_LIB="$PWD/target/release/libricemath_thinfilm_capi.so" dotnet target/csharp/bin/Tests/Debug/net10.0/Tests.dll target/csharp/fixture_results.tsv

step "C#: NuGet package for this platform, replay from the local package with no library variable"
python3 -I - <<'PYTHON'
import re, sys
from pathlib import Path
import xml.etree.ElementTree as ET
cargo = re.search(r'^version = "([^"]*)"', Path("Cargo.toml").read_text(), re.M).group(1)
root = ET.parse("csharp/src/RiceMath.Thinfilm.csproj").getroot()
def prop(name):
    for node in root.iter(name):
        return (node.text or "").strip()
    return ""
if prop("Version") != cargo:
    sys.exit("gate: ERROR: csharp version is not the Cargo.toml version " + cargo)
for name, want in (("PackageId", "RiceMath.Thinfilm"), ("PackageLicenseExpression", "MIT OR Apache-2.0"),
                   ("PackageProjectUrl", "https://ricemath.com"), ("PackageReadmeFile", "README.md")):
    if prop(name) != want:
        sys.exit("gate: ERROR: csharp package field %s is not %s" % (name, want))
for name in ("RepositoryUrl", "Description", "GenerateDocumentationFile"):
    if not prop(name):
        sys.exit("gate: ERROR: csharp package field %s is missing" % name)
if list(root.iter("PackageReference")):
    sys.exit("gate: ERROR: the csharp package needs no package dependency")
workflow = Path(".github/workflows/nuget.yml").read_text()
uses = [l for l in workflow.splitlines() if l.strip().lstrip("- ").startswith("uses:")]
if not uses or any("ricemath/" in l for l in uses):
    sys.exit("gate: ERROR: nuget.yml uses a workflow of another repository")
if any(not re.search(r"@[0-9a-f]{40}\b", l) for l in uses):
    sys.exit("gate: ERROR: nuget.yml has an action that is not pinned to a full commit id")
if "tags: ['v*']" not in workflow or "nuget-package" not in workflow:
    sys.exit("gate: ERROR: nuget.yml must build on v* tags and upload the artifact nuget-package")
if re.search(r"environment:|secrets\.|nuget push|dotnet nuget|NUGET_API", workflow):
    sys.exit("gate: ERROR: nuget.yml must not publish and must hold no key")
PYTHON
bash csharp/pack.sh

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
for copy in go/testdata/fixtures/*; do
  original="tests/fixtures/${copy##*/}"
  cmp -s "$copy" "$original" || fail "fixture copies differ: $copy and $original"
done
(cd go && go build ./... && CGO_ENABLED=1 go vet -tags ricemath_capi ./...)

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
(
  tmp=$(mktemp -d)
  trap 'find "$tmp" -depth -delete' EXIT
  git archive --format=tar --output="$tmp/go.tar" HEAD go
  tar -xf "$tmp/go.tar" -C "$tmp"
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/thinfilm
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)

step "Ada: alire.toml version equals Cargo.toml"
test "$(sed -n 's/^version = "\(.*\)"$/\1/p' ada/alire.toml | head -n 1)" = "$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)"

export RICEMATH_ADA_OBJ="$PWD/target/ada"
export GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"

step "Ada: build with warnings as errors (ada/)"
if command -v gprbuild >/dev/null 2>&1; then
  gprbuild -q -P ada/ricemath_thinfilm.gpr
else
  printf \'MISSING TOOL: gprbuild\n\' >&2; exit 1
fi

step "Ada: gnatformat --check"
if command -v gnatformat >/dev/null 2>&1; then
  gnatformat --check -P ada/ricemath_thinfilm.gpr
else
  printf \'MISSING TOOL: gnatformat\n\' >&2; exit 1
fi

step "Ada: gnatcheck"
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
  export PATH
fi
if command -v gnatcheck >/dev/null 2>&1; then
  # gnatcheck -q prints nothing on a finding; its report is gnatcheck.out in the object folder.
  gnat_out="target/ada/lib/gnatcheck.out"
  rm -f "$gnat_out"
  gnat_rc=0
  gnat_log=$(gnatcheck -q -P ada/ricemath_thinfilm.gpr -rules -from="$PWD/ada/gnatcheck.rules" 2>&1) || gnat_rc=$?
  if [ "$gnat_rc" -ne 0 ]; then
    if [ -f "$gnat_out" ] && grep -E -q '^[^[:space:]]+:[0-9]+:[0-9]+:' "$gnat_out"; then
      grep -E '^[^[:space:]]+:[0-9]+:[0-9]+:' "$gnat_out"
    else
      printf 'gnatcheck output:\n%s\n' "$gnat_log"
      printf 'no finding with a file, line and column in: %s\n' "$gnat_out"
    fi
    fail "gnatcheck failed (exit $gnat_rc); findings are listed above"
  fi
else
  printf \'MISSING TOOL: gnatcheck\n\' >&2; exit 1
fi

step "Ada: gnatprove level 2, silver"
if command -v gnatprove >/dev/null 2>&1; then
  gnatprove -P ada/ricemath_thinfilm.gpr --level=2 --mode=silver -j2
else
  printf \'MISSING TOOL: gnatprove\n\' >&2; exit 1
fi

step "Ada: AUnit tests (Float and Long_Float)"
if command -v gprbuild >/dev/null 2>&1; then
  # Ask only for the test library; a fault in the test sources must fail the gate, not skip it.
  if ! gprls -P aunit >/dev/null 2>&1; then
    printf 'MISSING TOOL: AUnit\n' >&2; exit 1
  fi
  gprbuild -q -P ada/examples/example.gpr
  gprbuild -q -P ada/tests/ricemath_thinfilm_tests.gpr
  out=$(target/ada/bin/test_runner)
  printf '%s\n' "$out"
  printf '%s\n' "$out" | grep -q 'Failed Assertions: 0'
  printf '%s\n' "$out" | grep -q 'Unexpected Errors: 0'
else
  printf 'MISSING TOOL: gprbuild\n' >&2; exit 1
fi

test -z "$(git ls-files --others --exclude-standard -- ada)" || fail "the Ada steps left files under ada/"

step "Fortran: uncertain calls through generic names (fortran/)"
if command -v gfortran >/dev/null 2>&1; then
  python3 fortran/gen/gen_uncertain.py
  git diff --quiet -- fortran/src fortran/test || fail "fortran/gen/gen_uncertain.py changed a generated file"
  cargo build --offline --locked $J --release -p ricemath-thinfilm-capi
  bash tools/fortran_uncertain.sh
else
  printf \'MISSING TOOL: gfortran\n\' >&2; exit 1
fi

step "COBOL: uncertain calls through -U entries (cobol/)"
if command -v cobc >/dev/null 2>&1; then
  python3 -I cobol/tools/gen_uncertain.py
  git diff --quiet -- cobol/copy cobol/src || fail "cobol/tools/gen_uncertain.py changed a generated file"
  cargo build --offline --locked $J --release -p ricemath-thinfilm-capi
  bash tools/cobol_uncertain.sh
else
  printf \'MISSING TOOL: cobc\n\' >&2; exit 1
fi

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-thinfilm-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_thinfilm_wasm.wasm target/wasm/thinfilm.wasm
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-thinfilm-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs
node --test wasm/tests/readme.mjs
node --test wasm/tests/uncertain.mjs
node --test wasm/tests/forms.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
node wasm/js/example.mjs target/wasm/thinfilm.wasm > target/wasm/example.actual
diff -u target/wasm/example.expected target/wasm/example.actual

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python

step "Python: licence files and NOTICE copied from the root into python/ (kept out of git)"
bash tools/python/stage_licences.sh
cmp -s NOTICE python/NOTICE || fail "python/NOTICE differs from NOTICE after the copy"

step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-thinfilm-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_THINFILM_LIB="$PWD/target/release/libricemath_thinfilm_capi.so" RICEMATH_THINFILM_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: pyo3 package build, clippy, maturin develop and tests (python/pyo3)"
command -v maturin >/dev/null 2>&1 || { printf 'MISSING TOOL: maturin\n' >&2; exit 1; }
cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml
cargo clippy --offline --locked $J --all-targets --manifest-path python/pyo3/Cargo.toml -- -D warnings
cargo test --offline --locked $J --quiet --manifest-path python/pyo3/Cargo.toml
test -x target/pyo3-venv/bin/python || python3 -m venv --system-site-packages target/pyo3-venv
VIRTUAL_ENV="$PWD/target/pyo3-venv" CARGO_NET_OFFLINE=true maturin develop --release --locked -m python/pyo3/Cargo.toml
env -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 RICEMATH_THINFILM_LIB="$PWD/target/release/libricemath_thinfilm_capi.so" \
  target/pyo3-venv/bin/python -m pytest -q -p no:cacheprovider --rootdir python/pyo3 python/pyo3/tests

step "Python: wheel build (maturin, pyo3), install and replay"
# The wheel of python/pyproject.toml holds the pyo3 module pyrmaththinfilm._native_pyo3 and the ctypes
# layer. The ctypes layer of the installed wheel finds the C library through RICEMATH_THINFILM_LIB.
WHEEL_DIR="$PWD/target/wheels"
mkdir -p "$WHEEL_DIR"
find "$WHEEL_DIR" -maxdepth 1 -name 'pyrmaththinfilm-*.whl' -delete
bash tools/python/stage_licences.sh
(cd python && CARGO_NET_OFFLINE=true maturin build --release --locked --quiet -o "$WHEEL_DIR")
WHEELS=$(find "$WHEEL_DIR" -maxdepth 1 -name 'pyrmaththinfilm-0.1.2-cp311-abi3-*.whl')
test "$(printf '%s\n' "$WHEELS" | grep -c .)" = 1 || fail "expected exactly one pyrmaththinfilm-0.1.2-cp311-abi3-*.whl, found: $WHEELS"
python3 -I tools/python/check_wheel_licences.py "$WHEEL_DIR" || fail "wheel licence files differ from the root LICENSE-MIT, LICENSE-APACHE and NOTICE"
test ! -e target/wheel-venv || find target/wheel-venv -mindepth 1 -delete
python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install -q --no-deps --no-index "$WHEELS"
mkdir -p target/wheel-run
(
  cd target/wheel-run
  env -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 PYRMATHTHINFILM_WHEEL="$WHEELS" \
    RICEMATH_THINFILM_LIB="$OLDPWD/target/release/libricemath_thinfilm_capi.so" \
    RICEMATH_THINFILM_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
    "$OLDPWD/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --rootdir . \
    "$OLDPWD/python/tests/test_replay.py" "$OLDPWD/python/tests/test_pyo3_wheel.py"
  env -u PYTHONPATH -u RICEMATH_THINFILM_LIB "$OLDPWD/target/wheel-venv/bin/python" -c \
    'import pyrmaththinfilm, sys; sys.exit(0 if pyrmaththinfilm._layer.__name__ == "pyrmaththinfilm._native_pyo3" and "wheel-venv" in pyrmaththinfilm._layer.__file__ else 1)' \
    || fail "installed pyrmaththinfilm does not use its compiled module pyrmaththinfilm._native_pyo3"
)

step "Python: source package, free-threaded check, keep.rs and extra- artifacts"
python3 -I tools/gen_keep.py --check
cargo check --offline $J --no-default-features --features free-threaded --manifest-path python/pyo3/Cargo.toml
python3 -I - <<'PYTHON'
import re
import sys
from pathlib import Path

text = Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
for job in ("sdist", "freethreaded"):
    block = re.search(rf"^  {job}:\s*$(.*?)(?=^  \S|\Z)", text, re.M | re.S)
    if not block:
        sys.exit(f"wheels.yml: the job {job} is missing")
    if not re.search(r"^          name: extra-", block.group(1), re.M):
        sys.exit(f"wheels.yml: the artifacts of {job} must be named extra-*")
PYTHON
SDIST_DIR="$PWD/target/sdist-out"
mkdir -p "$SDIST_DIR"
find "$SDIST_DIR" -maxdepth 1 -name 'pyrmaththinfilm-*.tar.gz' -delete
CARGO_NET_OFFLINE=true bash tools/python/build_sdist.sh "$SDIST_DIR"
python3 -I - "$SDIST_DIR" <<'PYTHON'
import sys
import tarfile
from pathlib import Path

archive = next(Path(sys.argv[1]).glob("pyrmaththinfilm-*.tar.gz"))
with tarfile.open(archive) as tar:
    names = tar.getnames()
if not any(name.endswith("/vendor/generated/num-core/Cargo.toml") for name in names):
    sys.exit("source package misses vendor/generated/num-core/Cargo.toml")
for name in names:
    if name.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd")):
        sys.exit(f"source package holds a built file: {name}")
for needed in ("src/lib.rs", "capi/src/lib.rs", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
               "Cargo.lock", "python/pyo3/Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE"):
    if not any(name.endswith("/" + needed) for name in names):
        sys.exit(f"source package misses {needed}")
PYTHON
CARGO_NET_OFFLINE=true bash tools/python/sdist_install_check.sh "$SDIST_DIR" "$PWD/target/python/fixture_results.tsv"

PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do
  perl -Iperl/lib -c "$f"
done
for f in $(find perl -type f -name '*.pm' | sort); do
  if out=$(podchecker -warnings -warnings "$f" 2>&1); then
    if printf '%s\n' "$out" | grep -E '\*\*\* (ERROR|WARNING)' >/dev/null; then
      printf '%s\n' "$out"; exit 1
    fi
  else
    printf '%s\n' "$out"; exit 1
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
# Enforce documented, policy-specific exceptions.
perl -ne '
  if (/\#\# \s* no \s+ critic\b/x
      && !/\#\# \s* no \s+ critic \s* \( \s* [A-Za-z]\w*(?:::\w+)+
            (?: \s*,\s* [A-Za-z]\w*(?:::\w+)+)* \s* \) \s+ -- \s+ \S/x) {
    print STDERR "$ARGV:$.: lint exception needs a named policy and -- reason\n";
    $bad = 1;
  }
  END { exit($bad ? 1 : 0) }
' $PERL_FILES
perlcritic --profile perl/.perlcriticrc $PERL_FILES

step "Perl: perltidy -st shows no change"
for f in $PERL_FILES; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-thinfilm-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-thinfilm-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_THINFILM_LIB="$PWD/target/release/libricemath_thinfilm_capi.so" RICEMATH_THINFILM_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "R: build and install the package into a temporary library, run testthat (r/)"
R_BIN="$HOME/.local/rlang/bin"
export PATH="$PATH:$R_BIN"
require_tool Rscript
Rscript -e 'if (!requireNamespace("testthat", quietly = TRUE)) quit(status = 1)' >/dev/null 2>&1 || { printf 'MISSING TOOL: testthat\n' >&2; exit 1; }
cargo build --offline --locked $J --release -p ricemath-thinfilm-capi
mkdir -p target/r/lib
cargo run --offline --locked $J --quiet -p ricemath-thinfilm-wasm --example fixture_results > target/r/fixture_results.tsv
RICEMATH_THINFILM_INCLUDE_DIR="$PWD/capi/include" RICEMATH_THINFILM_LIB_DIR="$PWD/target/release" \
  R CMD INSTALL --no-docs --library=target/r/lib r
RICEMATH_THINFILM_RESULTS="$PWD/target/r/fixture_results.tsv" LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
  R_LIBS="$PWD/target/r/lib" Rscript -e 'library(testthat); library(ricemaththinfilm); r <- as.data.frame(test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)); if (sum(r$failed) > 0 || any(r$error)) quit(status = 1)'

step "Perl: standalone CPAN tarball smoke test"
python3 -I - <<'PY_PERL_DIST'
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

root = Path.cwd()
names = ("libricemath_thinfilm_capi.so", "libricemath_thinfilm_capi.dylib",
         "ricemath_thinfilm_capi.dll", "libricemath_thinfilm_capi.dll")
library = next(path for name in names if (path := root / "target/release" / name).is_file())
env = {key: value for key, value in os.environ.items()
       if not (key.startswith("RICEMATH_") and key.endswith("_RESULTS"))}
env["RICEMATH_THINFILM_LIB"] = str(library)
with tempfile.TemporaryDirectory(prefix="thinfilm-cpan-build-") as build_temp, \
     tempfile.TemporaryDirectory(prefix="thinfilm-cpan-test-") as test_temp:
    build = Path(build_temp) / "dist"
    shutil.copytree(root / "perl", build)
    for command in (["perl", "Makefile.PL"], ["make", "distcheck"], ["make", "dist"]):
        subprocess.run(command, cwd=build, env=env, check=True)
    archive = build / "Math-RiceMath-Thinfilm-v0.1.2.tar.gz"
    subprocess.run(["tar", "-xzf", str(archive), "-C", test_temp], check=True)
    unpacked = Path(test_temp) / "Math-RiceMath-Thinfilm-v0.1.2"
    for command in (["perl", "Makefile.PL"], ["make", "test"]):
        subprocess.run(command, cwd=unpacked, env=env, check=True)
PY_PERL_DIST

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
perl -ne 'if ((/mh:ignore_style/ && !/mh:ignore_style\s+--\s+\S/) || (/pragma Justify/ && !/pragma Justify\([^,]+,\s*"[^"]+",\s*"[^"\s][^"]*"\)/)) { die "$ARGV:$.: lint exception needs a reason\n"; }' $(find matlab -name '*.m' | sort)
for tool in mh_style mh_lint mh_metric; do
  if "$tool" --help | grep -q -- '--ci'; then "$tool" --single --ci matlab/; else "$tool" --single matlab/; fi
done
step "MATLAB: MEX gateway C lint"
MATLAB_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
MATLAB_SYS=$(mkoctfile -p OCTINCLUDEDIR)
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $MATLAB_INC -isystem "$MATLAB_SYS" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MATLAB_INC -isystem "$MATLAB_SYS"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $MATLAB_INC -i"$MATLAB_SYS" matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-thinfilm-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_thinfilm_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_thinfilm_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-thinfilm-wasm --example fixture_results > target/matlab/fixture_results.tsv
# The package isolation test rejects output inside the checkout, including caller TMPDIR.
MATLAB_TMP=$(mktemp -d /tmp/ricemath-thinfilm-matlab.XXXXXX)
TMPDIR="$MATLAB_TMP" RICEMATH_THINFILM_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "Excel: generated _U functions match the generator"
python3 -I tools/excel/gen_uncertain.py --check

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "excel/tools/addin.mjs does not exist yet; functions.json check"
fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --noEmit --strict --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --allowJs --module nodenext --moduleResolution nodenext --target es2022 --skipLibCheck --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
if grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE 'eslint-disable-next-line [@A-Za-z0-9/_-]+(, *[@A-Za-z0-9/_-]+)* -- [^ ]'; then
  echo "lint exception needs a named rule and -- reason" >&2
  exit 1
fi
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "excel/manifest.xml does not exist yet; manifest check"
fi

step "Excel: custom functions under Node over the wasm module"
if [ ! -f target/wasm/thinfilm.wasm ] || [ ! -f target/wasm/fixture_results.tsv ]; then
  fail "target/wasm/thinfilm.wasm is missing; Excel custom functions under Node"
else
  RICEMATH_THINFILM_WASM="$PWD/target/wasm/thinfilm.wasm" RICEMATH_THINFILM_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
fi

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "excel/tools/addin.mjs does not exist yet; add-in build"
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_ready() {
  if ! command -v "$XLL_CC" >/dev/null 2>&1; then
    printf 'MISSING TOOL: %s\n' "$XLL_CC" >&2; exit 1
  fi
  if ! rustup target list --installed 2>/dev/null | grep -qx "$XLL_TARGET"; then
    printf 'MISSING TOOL: %s\n' "$XLL_TARGET" >&2; exit 1
  fi
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
if xll_ready "capi static library"; then
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-thinfilm-capi
fi
step "XLL: cross build with -Werror"
if xll_ready "cross build"; then
  mkdir -p target/xll
  NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-thinfilm-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
  NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  XLL_LIB="target/$XLL_TARGET/release/libricemath_thinfilm_capi.a"
  $XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_thinfilm.xll
  $XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c excel-xll/tests/replay.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
fi
step "XLL: clang-tidy and cppcheck"
if command -v "$XLL_CC" >/dev/null 2>&1; then
  XLL_INCLUDE=$(dirname "$($XLL_CC -print-file-name=libmingw32.a)")/../include
  clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c -- -std=c11 --target=x86_64-w64-mingw32 -isystem "$XLL_INCLUDE" -Icapi/include -Iexcel-xll/src
  cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c
else
  require_tool "$XLL_CC"
fi
step "XLL: UDF harness under wine"
require_tool wine
if xll_ready "UDF harness under wine"; then
  cargo run --offline --locked $J --quiet -p ricemath-thinfilm-wasm --example fixture_results > target/xll/fixture_results.tsv
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_thinfilm.xll target/xll/fixture_results.tsv tests/fixtures
fi
step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
