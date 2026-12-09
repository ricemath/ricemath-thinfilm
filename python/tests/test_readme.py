"""Check that python/README.md runs, matches its output and has no repository text."""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text()


def test_example_runs_and_matches() -> None:
    """Given the README, when its example runs, then the output equals the output block."""
    code = re.search(r"```python\n(.*?)```\s*```text\n(.*?)```", README, re.DOTALL)
    assert code is not None
    result = subprocess.run(
        [sys.executable, "-c", code[1]],
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
        cwd=ROOT,
    )
    assert result.stdout == code[2]


def test_pyproject_readme() -> None:
    """Given pyproject.toml, when read, then it names README.md as the readme."""
    assert 'readme = "README.md"' in (ROOT / "python/pyproject.toml").read_text()


def test_links_are_absolute() -> None:
    """Given the README, when links are listed, then each starts with https://."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    assert links
    assert all(link.startswith("https://") for link in links)


def test_no_repository_text() -> None:
    """Given the README, when searched, then no work text occurs."""
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert text not in README
