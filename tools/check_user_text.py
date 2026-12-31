"""Check the text that a user reads for words from the work on the library.

A user cannot look up a task name, the words "plan row", or the name of a
private file. This check reads the pages and the citation fields of spec/
and fails, with file and line, on:

  - "plan row" and "plan rows";
  - a task name: THINFILM- followed by at least three more capital words;
  - "Row " or "task " before a capital word that starts with THINFILM-.

It skips code blocks in Markdown. It does not read cobol/, PROVENANCE.md,
PLAN.md, docs/planning/, docs/expansion/ or docs/sources/: names such as
RM-...-OK are real COBOL names there.

Usage: python3 -I tools/check_user_text.py [--self-test]
"""

import re
import sys
from collections.abc import Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/*.md that no page links to, each with its reason. Empty: every
# docs/*.md file is checked.
UNLINKED_WORK_NOTES = {}

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"\bTHINFILM(?:-[A-Z0-9]+){3,}\b")
TASK_BEFORE = re.compile(r"\b(?:Row|task) THINFILM-[A-Z0-9-]*")
CITATION = re.compile(r"^\s*(?:-\s*)?(source|via|read|locator|note):\s*(.*)$")
REGISTRY_ABSENT = re.compile(
    r"\b(?:not on|not yet on|not in)\b.*\b(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)


def problems(line: str) -> list[str]:
    """Return the reasons that one line of user text fails."""
    found = []
    if PLAN_ROW.search(line):
        found.append("plan row")
    if TASK_NAME.search(line):
        found.append("task name")
    if TASK_BEFORE.search(line):
        found.append("Row or task before a task name")
    if not line.lstrip().startswith("|") and REGISTRY_ABSENT.search(line):
        found.append("registry absence wording")
    return found


def markdown_lines(text: str) -> Iterator[tuple[int, str]]:
    """Yield (number, line) of Markdown text, skipping fenced code blocks."""
    fenced = False
    for number, line in enumerate(text.splitlines(), 1):
        if line.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if not fenced:
            yield number, line


def source_lines(text: str) -> Iterator[tuple[int, str]]:
    """Yield (number, line) of the doc comments of a Rust file."""
    for number, line in enumerate(text.splitlines(), 1):
        stripped = line.lstrip()
        if stripped.startswith(("///", "//!")):
            yield number, line


def spec_lines(text: str) -> Iterator[tuple[int, str]]:
    """Yield (number, line) of the citation fields of a spec file (not the row key)."""
    for number, line in enumerate(text.splitlines(), 1):
        match = CITATION.match(line)
        if match:
            yield number, match.group(2)


def user_files() -> list[tuple[Path, str]]:
    """Return (path, kind) pairs of every file the check reads."""
    found = [(ROOT / name, "md") for name in ("README.md", "CHANGELOG.md")]
    found += [(path, "md") for path in sorted(ROOT.glob("*/README.md"))]
    found += [
        (path, "md")
        for path in sorted(ROOT.glob("docs/*.md"))
        if str(path.relative_to(ROOT)) not in UNLINKED_WORK_NOTES
    ]
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        found += [(path, "md") for path in sorted((ROOT / folder).rglob("*.md"))]
    found += [(path, "spec") for path in sorted((ROOT / "spec").rglob("*.yaml"))]
    found += [(path, "rs") for path in sorted((ROOT / "src").rglob("*.rs"))]
    return found


def check_file(path: Path, kind: str) -> list[str]:
    """Return a list of failure strings for one file."""
    text = path.read_text(encoding="utf-8")
    if kind == "md":
        lines = markdown_lines(text)
    elif kind == "rs":
        lines = source_lines(text)
    else:
        lines = spec_lines(text)
    failures = []
    for number, line in lines:
        for reason in problems(line):
            rel = path.relative_to(ROOT)
            failures.append(f"{rel}:{number}: {reason}: {line.strip()}")
    return failures


def self_test() -> None:
    """Show that the check fails on the bad words and passes on a COBOL name."""
    assert problems("see the plan row for this"), "plan row must fail"
    assert problems("the Plan Rows are listed"), "plan rows must fail"
    assert problems("named by THINFILM-ROUGH-INTERFACE-NEVOT-CROCE here"), "task name must fail"
    assert problems("Row THINFILM-ROUGH-X is done"), "Row before task name must fail"
    assert problems("a task THINFILM-A-B-C"), "task before task name must fail"
    assert not problems("the COBOL name RM-PRINT-LINE-OK is real"), "COBOL name must pass"
    assert not problems("(not read)"), "a plain citation must pass"
    assert not problems("source: the multilayer notes; not read"), "a plain source must pass"
    assert problems("The package is not on NuGet yet"), "registry absence must fail"
    assert problems("Not yet on Maven Central"), "registry absence must fail"
    assert not problems("| Free-threaded Python 3.14t | Wheel | Not on PyPI yet |"), (
        "platform table row must pass"
    )
    # The code block is skipped in Markdown.
    fenced = "```\nplan row\n```\n"
    assert not [n for n, _ in markdown_lines(fenced) if n == 2], "code block must be skipped"
    print("check_user_text: self-test passed")


def main(argv: list[str]) -> int:
    """Run the self-test and the check; return 0 when no internal words are found."""
    if "--self-test" in argv:
        self_test()
        return 0
    self_test()
    failures = []
    for path, kind in user_files():
        if path.exists():
            failures.extend(check_file(path, kind))
    for failure in failures:
        print(failure)
    if failures:
        print(f"check_user_text: {len(failures)} failure(s)")
        return 1
    print("check_user_text: no internal words in user text")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
