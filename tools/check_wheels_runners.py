"""Fail when a file under .github/workflows/ names a retired macOS runner.

GitHub retired the runners macos-13 and macos-14; a job on them never starts.
Run with: python3 -I tools/check_wheels_runners.py [repo_root]
"""

import re
import sys
from pathlib import Path

RETIRED = re.compile(r"macos-1[34](?![0-9])")


def find_retired(root: str) -> list[str]:
    """Return 'path:line: text' strings for every retired runner name found."""
    hits: list[str] = []
    folder = Path(root) / ".github" / "workflows"
    if not folder.is_dir():
        return hits
    for path in sorted(folder.glob("*.yml")):
        lines = path.read_text(encoding="utf-8").splitlines()
        for number, line in enumerate(lines, start=1):
            if RETIRED.search(line):
                hits.append(f"{path.as_posix()}:{number}: {line.strip()}")
    return hits


def main(argv: list[str]) -> int:
    """Print each retired runner hit to stderr and return the exit status."""
    root = argv[1] if len(argv) > 1 else "."
    hits = find_retired(root)
    for hit in hits:
        print(f"gate: ERROR: retired macOS runner: {hit}", file=sys.stderr)
    return 1 if hits else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
