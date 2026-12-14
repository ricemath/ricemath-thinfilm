"""Check that python/README.md runs, matches its output and has no repository text."""

from __future__ import annotations

import contextlib
import io
import re
import runpy
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text()


FENCE = "`" * 3
BLOCK = re.compile(
    rf"^(?P<ind>[ ]*){FENCE}python\n(?P<code>(?:(?!{FENCE}).)*?)^(?P=ind){FENCE}\n\s*"
    rf"^(?P=ind){FENCE}text\n(?P<out>(?:(?!{FENCE}).)*?)^(?P=ind){FENCE}",
    re.DOTALL | re.MULTILINE,
)


def _dedent(text: str, indent: str) -> str:
    return "".join(line.removeprefix(indent) for line in text.splitlines(keepends=True))


def test_example_runs_and_matches(tmp_path: Path) -> None:
    """Given the README, when each example runs, then the output equals the output block."""
    blocks = list(BLOCK.finditer(README))
    assert len(blocks) > 60
    for number, block in enumerate(blocks):
        indent = block["ind"]
        script = tmp_path / f"readme_example_{number}.py"
        script.write_text(_dedent(block["code"], indent))
        buffer = io.StringIO()
        with contextlib.redirect_stdout(buffer):
            runpy.run_path(str(script))
        assert buffer.getvalue() == _dedent(block["out"], indent), block["code"]


def test_pyproject_readme() -> None:
    """Given pyproject.toml, when read, then it names README.md as the readme."""
    assert 'readme = "README.md"' in (ROOT / "python/pyproject.toml").read_text()


def test_links_are_absolute() -> None:
    """Given the README, when links are listed, then each is absolute or an in-page link."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    assert links
    assert all(link.startswith(("https://", "#")) for link in links)


def test_no_repository_text() -> None:
    """Given the README, when searched, then no work text occurs."""
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert text not in README
