"""Check the Python user page, its API sections and every printed example."""

from __future__ import annotations

import ast
import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

import pyrmaththinfilm as thinfilm
import pytest

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text()
EXAMPLES = re.findall(r"```python\n(.*?)```\s*```text\n(.*?)```", README, re.DOTALL)


@pytest.mark.parametrize(("code", "expected"), EXAMPLES)
def test_example_runs_and_matches(code: str, expected: str, tmp_path: Path) -> None:
    """Given each page example, when Python runs it, then its printed output matches."""
    script = tmp_path / "readme_example.py"
    script.write_text(code)
    buffer = io.StringIO()
    with contextlib.redirect_stdout(buffer):
        runpy.run_path(str(script))
    assert buffer.getvalue() == expected


def test_every_python_block_has_output() -> None:
    """Given all Python blocks, when counted, then each has checked output."""
    assert EXAMPLES
    assert len(EXAMPLES) == len(re.findall(r"^```python$", README, re.MULTILINE))


def test_function_sections() -> None:
    """Given the public API, when sections are read, then every function has all details."""
    names = {name.removesuffix("_f32") for name in thinfilm.__all__ if name[0].islower()}
    sections = dict(
        re.findall(r"^### (\w+)\n(.*?)(?=^### |^## |\Z)", README, re.MULTILINE | re.DOTALL)
    )
    assert names <= sections.keys()
    checker = runpy.run_path(str(ROOT / "tools/check_pages.py"))
    shared = (ROOT / "docs/pages/functions.md").read_text()
    for name, words in checker["plain_words"](shared).items():
        assert f"**In plain words:** {words}" in sections[name]
    assert checker["LANGUAGES"] in README
    assert README.rstrip().endswith(checker["FOOTER"])
    stub = ast.parse((ROOT / "python/pyrmaththinfilm/__init__.pyi").read_text())
    signatures = {}
    for node in stub.body:
        if isinstance(node, ast.FunctionDef):
            signatures[node.name] = node
        elif isinstance(node, ast.Assign) and isinstance(node.value, ast.Name):
            for target in node.targets:
                if isinstance(target, ast.Name) and node.value.id in signatures:
                    signatures[target.id] = signatures[node.value.id]
    for name in names:
        section = sections[name]
        assert f"[{name}](#{name})" in README
        for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"**{label}:**" in section, (name, label)
        assert f"{name}_f32" in section
        assert "| Name | Type | Unit | Meaning | Limits |" in section
        call = re.search(r"```text\n(def .*?)```", section, re.DOTALL)
        assert call is not None, name
        node = ast.parse(call[1]).body[0]
        assert isinstance(node, ast.FunctionDef)
        assert node.name == name
        assert ast.dump(node.args) == ast.dump(signatures[name].args)
        assert ast.dump(node.returns) == ast.dump(signatures[name].returns)
        rows = re.findall(r"^\| (\w+) \|", section, re.MULTILINE)
        assert rows == ["Name", *(arg.arg for arg in node.args.args)]
        assert "```python" in section


def test_section_order_and_footer() -> None:
    """Given the page, when read in order, then setup precedes the API and help ends it."""
    assert README.startswith("# pyrmaththinfilm\n\n**Languages:**")
    assert re.findall(r"^## (.*)$", README, re.MULTILINE) == [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    assert README.rstrip().endswith("<!-- user-page -->")
    assert "https://justanyone.com" in README
    assert "Copyright (c) 2026 Kevin J. Rice" in README
    assert "LICENSE-MIT" in README
    assert "LICENSE-APACHE" in README
    assert "https://github.com/ricemath/ricemath-thinfilm/issues" in README


def test_pyproject_readme() -> None:
    """Given package metadata, when read, then it describes and links the Python package."""
    project = tomllib.loads((ROOT / "python/pyproject.toml").read_text())["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert project["keywords"]
    assert not any(value.startswith("License ::") for value in project["classifiers"])
    base = "https://github.com/ricemath/ricemath-thinfilm"
    for key, suffix in {
        "Homepage": "",
        "Repository": "",
        "Documentation": "/blob/main/docs/python.md",
        "Issues": "/issues",
        "Changelog": "/blob/main/CHANGELOG.md",
    }.items():
        assert project["urls"][key] == base + suffix


def test_links_are_absolute() -> None:
    """Given page links, when listed, then each is absolute or a valid local anchor."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    anchors = {
        heading.lower().replace(" ", "-")
        for heading in re.findall(r"^#+ (.*)$", README, re.MULTILINE)
    }
    assert links
    for link in links:
        assert link.startswith("https://") or (link.startswith("#") and link[1:] in anchors)


def test_no_repository_text() -> None:
    """Given the page, when searched, then no development or binding internals occur."""
    for text in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3", "Rust core"):
        assert text not in README
