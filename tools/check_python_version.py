"""Fail when python/pyproject.toml has another version than the root Cargo.toml.

Run with: python3 -I tools/check_python_version.py [repo_root]
"""

import re
import sys
from pathlib import Path

VERSION = re.compile(r'^version\s*=\s*"([^"]+)"\s*$', re.MULTILINE)


def read_version(path: Path, section: str) -> str:
    """Return the version in the named TOML section of the file, or "" when it is absent."""
    text = path.read_text(encoding="utf-8")
    start = re.search(rf"^\[{re.escape(section)}\]\s*$", text, re.MULTILINE)
    if start is None:
        return ""
    rest = text[start.end():]
    nxt = re.search(r"^\[", rest, re.MULTILINE)
    body = rest[: nxt.start()] if nxt else rest
    found = VERSION.search(body)
    return "" if found is None else found.group(1)


def check(root: str) -> list[str]:
    """Return the list of problems; empty when both versions are equal."""
    base = Path(root)
    crate = read_version(base / "Cargo.toml", "package")
    python = read_version(base / "python" / "pyproject.toml", "project")
    if not crate or not python:
        return ["no version found in Cargo.toml or python/pyproject.toml"]
    if crate != python:
        return [f"python/pyproject.toml version {python} differs from Cargo.toml version {crate}"]
    return []


if __name__ == "__main__":
    problems = check(sys.argv[1] if len(sys.argv) > 1 else ".")
    for problem in problems:
        print(problem, file=sys.stderr)
    sys.exit(1 if problems else 0)
