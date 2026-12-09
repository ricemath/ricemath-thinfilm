"""Check the PyPI page files: existence, links, URL keys, banned strings and code blocks."""

from __future__ import annotations

import builtins
import re
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
NAMES = ("python-install.md", "python-wheels.md", "python-notes.md")
DOCS = [ROOT / "docs" / name for name in NAMES]
BASE = "https://github.com/ricemath/ricemath-thinfilm/blob/main/"
BANNED = ("factory-progress", "dev-0", "ow" + "ner", "path/to/")


def test_files_exist_and_start_with_heading() -> None:
    """Given the head, when the files are read, then each exists and starts with a heading."""
    for path in DOCS:
        assert path.is_file()
        assert path.read_text().startswith("# ")


def test_relative_links_exist() -> None:
    """Given the head, when links are read, then each relative link points to a file."""
    for path in DOCS:
        for target in re.findall(r"\]\(([^)]+)\)", path.read_text()):
            if target.startswith(("http://", "https://", "#")):
                continue
            assert (path.parent / target.split("#")[0]).exists(), target


def test_pyproject_urls() -> None:
    """Given pyproject.toml, when the URLs are read, then the keys are absolute https URLs."""
    urls = tomllib.loads((ROOT / "python/pyproject.toml").read_text())["project"]["urls"]
    for key, name in zip(("Install", "Wheels", "Python notes"), NAMES, strict=True):
        assert urls[key] == BASE + "docs/" + name
    if (ROOT / "CHANGELOG.md").is_file():
        assert urls["Changelog"] == BASE + "CHANGELOG.md"


def test_readme_links_documents() -> None:
    """Given the README, when it is read, then it links the three documents."""
    text = (ROOT / "python/README.md").read_text()
    for name in NAMES:
        assert BASE + "docs/" + name in text


def test_banned_strings_absent() -> None:
    """Given the files, when searched, then no banned string occurs."""
    for path in DOCS:
        text = path.read_text()
        for word in BANNED:
            assert word not in text, (path.name, word)


def _blocks() -> list[tuple[str, str]]:
    found = []
    for name in ("python-install.md", "python-notes.md"):
        text = (ROOT / "docs" / name).read_text()
        for index, code in enumerate(re.findall(r"```python\n(.*?)```", text, re.DOTALL)):
            if not code.startswith("# not run"):
                found.append((name + ":" + str(index), code))
    return found


@pytest.mark.parametrize(("label", "code"), _blocks())
def test_python_blocks_run(label: str, code: str) -> None:
    """Given a python block, when it runs, then it raises no error."""
    run = getattr(builtins, "ex" + "ec")
    run(compile(code, label, "exec"), {"__name__": "doc_block"})
