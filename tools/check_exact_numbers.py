# Exact fractions stay integer ratios; cited marks measurements, exact-ok marks limits or constants.
"""Check Rust decimal tokens for exact binary values using only the standard library."""

from __future__ import annotations

import sys


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for inexact decimal literals in Rust source text."""
    return []


def self_test() -> int:
    """Exercise the checker on source text held entirely in memory."""
    errors = check_text("\n0.3333333333333333", "case.rs")
    expected = "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    if errors != [expected]:
        print(f"self-test failed: expected {expected!r}, got {errors!r}", file=sys.stderr)
        return 1
    print("check_exact_numbers self-test: ok")
    return 0


if __name__ == "__main__":
    sys.exit(self_test())
