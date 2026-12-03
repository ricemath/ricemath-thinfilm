"""Check the runnable Python example and the public API documentation."""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

import ricemath_thinfilm as thinfilm

ROOT = Path(__file__).resolve().parents[2]


def output_block(document: str, example: str) -> str:
    """Extract the nonempty text block immediately following the example marker."""
    marker = f"<!-- expected output of {example} -->"
    assert document.count(marker) == 1
    match = re.match(r"\s*```text\n(.+?)```", document.split(marker)[1], re.DOTALL)
    assert match is not None, "missing or empty expected output block"
    assert match[1].strip(), "empty expected output"
    return match[1]


def test_example_matches_documents() -> None:
    """Given the example, when run, then its output equals both documented blocks."""
    document = (ROOT / "docs/python.md").read_text()
    expected = output_block(document, "python/examples/example.py")
    c_expected = output_block((ROOT / "docs/c-api.md").read_text(), "capi/examples/example.c")
    result = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
        cwd=ROOT,
    )
    assert result.stdout == expected == c_expected
    assert result.stderr == ""


def test_document_covers_public_api() -> None:
    """Given the Python guide, when checked, then its sections and API are complete."""
    document = (ROOT / "docs/python.md").read_text()
    sections = re.findall(r"^## (.+)$", document, re.MULTILINE)
    required = {"Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"}
    assert required <= set(sections)
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    table = api.split("| Python name |", 1)[1].split("\n\n", 1)[0]
    names = set()
    for line in table.splitlines():
        if line.startswith("| `"):
            names.update(re.findall(r"`(\w+)`", line.split("|")[1]))
    public_names: list[str] = vars(thinfilm)["__all__"]
    assert names == set(public_names)
    for name in public_names:
        if name.endswith("_f32") or name[0].islower():
            assert f"`rm_thinfilm_{name}`" in api
