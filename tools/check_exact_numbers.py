# Exact fractions stay integer ratios; accept only binary-exact decimals unless marked.
# cited: source (or cited-begin:/cited-end) marks measurements; exact-ok: reason marks limits.
# exact-ok-begin: formula or generator / exact-ok-end marks mathematical constant tables.
"""Check Rust decimal tokens for exact binary values using only the standard library."""

from __future__ import annotations

import argparse
import re
import sys
from collections import defaultdict
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NUMBER = re.compile(
    r"(?:0[xX][0-9a-fA-F_]+|0[oO][0-7_]+|0[bB][01_]+)(?:[iu](?:8|16|32|64|128|size))?"
    r"|[0-9][0-9_]*(?:\.(?![.a-zA-Z_])[0-9_]*)?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:_?(?:f(?:32|64)|[iu](?:8|16|32|64|128|size)))?"
)
IDENTIFIER = re.compile(r"[a-zA-Z_][a-zA-Z_0-9]*")
RAW = re.compile(r'(?:br|cr|r)(\#*)"')
CHAR = re.compile(r"'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])'")
CUTOFF = re.compile(r"[ \t]*#\[cfg\(test\)\][ \t]*(?:\r?\n|$)")
MARKS = ("cited", "exact-ok", "cited-begin", "exact-ok-begin")


def block_end(text: str, start: int) -> int:
    """Skip a block comment, including nested comments."""
    depth, pos = 1, start + 2
    while pos < len(text) and depth:
        if text.startswith("/*", pos):
            depth += 1
            pos += 2
        elif text.startswith("*/", pos):
            depth -= 1
            pos += 2
        else:
            pos += 1
    return pos


def string_end(text: str, start: int) -> int:
    """Skip an ordinary quoted string and its escaped characters."""
    pos = start + 1
    while pos < len(text):
        if text[pos] == '"':
            return pos + 1
        pos += 2 if text[pos] == "\\" else 1
    return pos


def ignored_end(text: str, pos: int) -> int:
    """Return the end of a comment or quoted token, or the unchanged position."""
    if text.startswith("/*", pos):
        return block_end(text, pos)
    raw = RAW.match(text, pos)
    if raw:
        terminator = '"' + raw[1]
        end = text.find(terminator, raw.end())
        return len(text) if end < 0 else end + len(terminator)
    if text[pos] == '"':
        return string_end(text, pos)
    char = CHAR.match(text, pos)
    return char.end() if char else pos


def tokens(text: str) -> tuple[dict[int, list[str]], dict[int, str]]:
    """Collect numeric tokens and line comments before the test-only section."""
    numbers: dict[int, list[str]] = defaultdict(list)
    comments: dict[int, str] = {}
    pos, line = 0, 1
    previous = ""
    while pos < len(text):
        if (pos == 0 or text[pos - 1] == "\n") and CUTOFF.match(text, pos):
            break
        if text.startswith("//", pos):
            end = text.find("\n", pos)
            end = len(text) if end < 0 else end
            comments[line] = text[pos + 2:end].strip()
        else:
            end = ignored_end(text, pos)
            if end == pos:
                number = NUMBER.match(text, pos)
                identifier = IDENTIFIER.match(text, pos)
                end = number.end() if number else identifier.end() if identifier else pos + 1
                if text.startswith("..", pos):
                    end = pos + 2
                if number and previous != ".":
                    numbers[line].append(number[0])
                if not text[pos:end].isspace():
                    previous = text[pos:end]
        line += text.count("\n", pos, end)
        pos = end
    return numbers, comments


def is_exact(literal: str) -> bool:
    """Test decimal values as rational numbers, without a float conversion."""
    if literal.lower().startswith(("0x", "0o", "0b")):
        return True
    value = literal.replace("_", "")
    if re.search(r"[iu](?:8|16|32|64|128|size)$", value):
        return True
    value = re.sub(r"f(?:32|64)$", "", value)
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def line_mark(comment: str) -> tuple[str, str]:
    """Read a supported annotation only at the start of a line comment."""
    for mark in MARKS:
        prefix = mark + ":"
        if comment.startswith(prefix):
            return mark, comment[len(prefix):].strip()
    return "", ""


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for inexact decimal literals in Rust source text."""
    numbers, comments = tokens(text)
    errors: list[str] = []
    active: set[str] = set()
    for line in sorted(numbers.keys() | comments.keys()):
        comment = comments.get(line, "")
        mark, reason = line_mark(comment)
        if mark and not reason:
            errors.append(f"{path}:{line}: {mark} mark requires text after the colon")
        if mark.endswith("-begin") and reason:
            active.add(mark.removesuffix("-begin"))
        for name in ("cited", "exact-ok"):
            if comment == name + "-end":
                active.discard(name)
        permitted = bool(active) or (mark in {"cited", "exact-ok"} and bool(reason))
        errors.extend(
            f"{path}:{line}: literal {literal} is not exact; use a fraction or mark"
            for literal in numbers.get(line, [])
            if not permitted and not is_exact(literal)
        )
    return errors


def self_test() -> int:
    """Exercise each required lexical form and annotation entirely in memory."""
    passes = (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7 + 0xFF + 0b1 + 0o7 + 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1\n/* 0.1 /* 0.2 */ 0.3 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'0'; '\\x31'; '\\u{31}'; b'1'; br##\"0.1\"##",
        '"escaped \\" 0.1"; r###"line\n0.1"###; 2u64; 0xff_u8',
        "/*\n#[cfg(test)]\n*/ 1.0",
        '"\n#[cfg(test)]\n"; 1.0',
        "1..=2; 1.foo(); pair.0.1; 1.; 2_f64; 0.0e-7; pair. 0; pair./*x*/1",
    )
    fails = (
        "0.3333333333333333", "0.1_f64", "0.1f32", "1e-7", "2.5e-3",
        "3.1_41", "1_000.1", "1.1e0", "0.1; // cited:", "0.1; // exact-ok:",
        "// cited-begin:", "// cited-begin: source\n// cited-end\n0.1",
        "0.1; // note: cited: x", "// exact-ok-begin:",
        "// exact-ok-begin: formula\n// exact-ok-end\n0.1",
        "fn f<'a>() { 0.1; }", "/*\n#[cfg(test)]\n*/ 0.1",
        'r#"\n#[cfg(test)]\n"#; 0.1',
        "1.0..0.1", "1..=0.1", "0.1..2.0",
    )
    for text in passes:
        assert not check_text(text, "case.rs"), f"expected pass: {text!r}"
    for text in fails:
        assert check_text(text, "case.rs"), f"expected failure: {text!r}"
    expected = "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    assert check_text("\n0.3333333333333333", "case.rs") == [expected]
    print("check_exact_numbers self-test: ok")
    return 0


def check_scope() -> int:
    """Check each file listed relative to the repository root; fail on missing paths."""
    errors: list[str] = []
    for name in (ROOT / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not name:
            continue
        path = ROOT / name
        if not path.is_file():
            errors.append(f"{name}: not a file")
        else:
            errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print("check_exact_numbers: ok")
    return 0


def main() -> int:
    """Select the in-memory regression suite or the repository scope check."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true", help="test source text in memory")
    args = parser.parse_args()
    return self_test() if args.self_test else check_scope()


if __name__ == "__main__":
    sys.exit(main())
