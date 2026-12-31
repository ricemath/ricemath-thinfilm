"""Require Usage, Examples, See also and fallible-function Errors rustdoc sections.

Run with python3 -I tools/lint/check_fn_docs.py. Scan src recursively, including public
methods and const functions; restricted visibility is not part of the public API.
This source check complements rustdoc's syntax and intra-doc link validation in the gate.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
FUNCTION = re.compile(
    r"^[ \t]*pub\s+(?:(?:const|async|unsafe)\s+|extern\s+(?:\"[^\"]*\"\s+)?)*"
    r"fn\s+(\w+)\b([^{};]*)",
    re.MULTILINE,
)
LITERALS = re.compile(
    r'//[^\n]*|/\*.*?\*/|(?:br|r)(\#*)".*?"\1|b?"(?:\\.|[^"\\])*"',
    re.DOTALL,
)


def sections_above(source: str, start: int) -> set[str]:
    """Read the outer line-doc block, allowing intervening item attributes."""
    lines = source[:start].splitlines()
    docs: list[str] = []
    attribute_depth = 0
    for line in reversed(lines):
        text = line.strip()
        if text.startswith("///") and not text.startswith("////") and not attribute_depth:
            docs.append(text[3:].strip())
        elif attribute_depth or text.endswith("]"):
            attribute_depth += text.count("]") - text.count("[")
        elif text:
            break
    sections: set[str] = set()
    fence = ""
    for text in reversed(docs):
        if text.startswith(("```", "~~~")):
            marker = text[:3]
            if not fence:
                fence = marker
            elif fence == marker:
                fence = ""
        elif not fence and re.fullmatch(r"# (Usage|Examples|See also|Errors)", text):
            sections.add(text)
    return sections


def check_source(source: str, where: str) -> list[str]:
    """Return file:line diagnostics for public functions missing required sections."""
    # Number-form documentation is generated from the checked plain function.
    if pathlib.PurePath("src/generated") in pathlib.PurePath(where).parents:
        return []
    code = LITERALS.sub(lambda m: re.sub(r"[^\n]", " ", m.group()), source)
    errors = []
    for match in FUNCTION.finditer(code):
        required = ["# Usage", "# Examples", "# See also"]
        signature = match[2]
        # A Result argument alone does not make the function fallible.
        if re.search(r"->\s*(?:(?:core|std)::result::)?Result\b", signature):
            required.append("# Errors")
        sections = sections_above(source, match.start())
        missing = [section for section in required if section not in sections]
        if missing:
            line = source.count("\n", 0, match.start()) + 1
            errors.append(f"{where}:{line}: {match[1]} missing {', '.join(missing)}")
    return errors


def main() -> int:
    """Check all Rust source files and return a failing status for missing sections."""
    errors = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        errors.extend(check_source(path.read_text(encoding="utf-8"), str(path.relative_to(ROOT))))
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print("check_fn_docs: all public functions have required rustdoc sections")
    return 0


if __name__ == "__main__":
    sys.exit(main())
