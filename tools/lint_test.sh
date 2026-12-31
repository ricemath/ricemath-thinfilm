#!/bin/sh
# Test of tools/lint.sh in a temporary git repository with two language folders and a false linter.
# Run: sh tools/lint_test.sh   (it needs no lint tool: the false tools are made here)
set -u
here=$(cd "$(dirname "$0")/.." && pwd)
[ -f "$here/tools/lint.sh" ] || { echo "lint_test: tools/lint.sh is not here; skipped"; exit 0; }
T=$(mktemp -d) || exit 1
trap 'rm -rf "$T"' EXIT
mkdir "$T/bin" "$T/repo" "$T/home"
# Own small PATH: the basic tools by link, and false linters.
for tool in sh git mktemp cut sort grep printf rm dirname cat touch tee env sed test; do
    p=$(command -v "$tool") && [ -x "$p" ] && ln -s "$p" "$T/bin/$tool"
done
for tool in cc c++ tsc; do
    printf '#!/bin/sh\nfor a; do case "$a" in *.c|*.h) grep -q FINDING "$a" && { echo "finding in $a" >&2; exit 1; } ;; esac; done\nexit 0\n' >"$T/bin/$tool"
    chmod +x "$T/bin/$tool"
done
printf '#!/bin/sh\nfor a; do [ -f "$a" ] && grep -q FINDING "$a" && { echo "finding in $a" >&2; exit 1; }; done\nexit 0\n' >"$T/bin/node"
chmod +x "$T/bin/node"

fail() { echo "lint_test: FAIL: $1" >&2; exit 1; }
run() { (cd "$T/repo" && HOME="$T/home" PATH="$T/bin" sh tools/lint.sh "$@" 2>&1); }

cd "$T/repo" || exit 1
git init -q . || exit 1
git config user.email t@example.invalid
git config user.name test
mkdir tools capi wasm
cp "$here/tools/lint.sh" tools/lint.sh
echo 'int x;' >capi/a.c
echo 'var x;' >wasm/a.js
git add -A
git commit -q -m base || exit 1
git update-ref refs/remotes/origin/main HEAD

out=$(run) || fail "clean branch must exit 0: $out"
case "$out" in *"is done"*) fail "clean branch must name no language: $out" ;; esac

echo 'int y;' >capi/b.c
out=$(run) || fail "new capi file must pass: $out"
case "$out" in *"lint: capi is done"*) ;; *) fail "new capi file must lint capi: $out" ;; esac
case "$out" in *wasm*) fail "new capi file must not lint wasm: $out" ;; esac

echo 'int FINDING;' >capi/b.c
out=$(run); rc=$?; (cd "$T/repo"; echo "LS: $(git ls-files --cached --others --exclude-standard -- "capi/*.c")" >&2; PATH=$T/bin command -v cc >&2)
[ "$rc" -eq 1 ] || fail "a finding must exit 1, got $rc: $out"
case "$out" in *"lint: capi has findings"*) ;; *) fail "a finding must name the language: $out" ;; esac

rm "$T/bin/cc"
out=$(run); rc=$?; (cd "$T/repo"; echo "LS: $(git ls-files --cached --others --exclude-standard -- "capi/*.c")" >&2; PATH=$T/bin command -v cc >&2)
[ "$rc" -eq 1 ] || fail "a missing tool must exit 1, got $rc"
echo "lint_test: all pass"
