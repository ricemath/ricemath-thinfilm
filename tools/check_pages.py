"""Check the user pages: docs/pages/functions.md and every page with the user-page line.

Run `python3 tools/check_pages.py` from the repository root, or with `--self-test`.
"""

import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASE = "https://github.com/ricemath/ricemath-thinfilm/blob/main/"
_LINKS = [
    ("Rust", BASE + "README.md"),
    ("Go", BASE + "go/README.md"),
    ("Python", BASE + "python/README.md"),
    ("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
    ("C", BASE + "docs/c-api.md"),
    ("R", BASE + "r/README.md"),
    ("Perl", BASE + "docs/perl.md"),
    ("Java", BASE + "java/README.md"),
    ("Ada", BASE + "docs/ada.md"),
    ("Kotlin", BASE + "kotlin/README.md"),
    ("Fortran", BASE + "fortran/README.md"),
    ("MATLAB and Octave", BASE + "docs/matlab.md"),
    ("C# and .NET", BASE + "csharp/README.md"),
    ("Excel", BASE + "docs/excel.md"),
    ("PHP", BASE + "php/README.md"),
    ("Swift", BASE + "swift/README.md"),
    ("Visual Basic", BASE + "vb/README.md"),
    ("COBOL", BASE + "cobol/README.md"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in _LINKS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]"
    f"({BASE}LICENSE-MIT) or the [Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
PREP = "<!-- package: in preparation -->"
BANNED = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
]
PAGES = [
    "java/README.md",
    "csharp/README.md",
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "fortran/README.md",
    "r/README.md",
    "cobol/README.md",
    "kotlin/README.md",
    "php/README.md",
    "swift/README.md",
    "vb/README.md",
    "docs/guide/numbers-with-an-uncertainty.md",
]
PLAIN = "**In plain words:**"
NOT_IN = re.compile(r"^Not in this language:(.*)$", re.MULTILINE)


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def crate_functions(lib_text: str) -> list[str]:
    """Return the lowercase names that src/lib.rs re-exports."""
    names = []
    for m in re.finditer(r"pub use \w+::(?:\{([^}]*)\}|(\w+));", lib_text):
        for raw in (m.group(1) or m.group(2)).replace("\n", " ").split(","):
            n = raw.strip()
            if n and n[0].islower():
                names.append(n)
    return names


def plain_words(text: str) -> dict[str, str]:
    """Map function name -> its In plain words paragraph, from functions.md text."""
    out, name = {}, None
    paras = re.split(r"\n\s*\n", text)
    for p in paras:
        h = re.match(r"### `?(\w+)", p)
        if h:
            name = h.group(1)
        i = p.find(PLAIN)
        if name and i >= 0 and name not in out:
            out[name] = p[i:].strip()
            name = None
    return out


def check_functions_page(text: str, funcs: list[str]) -> list[str]:
    """Check one section and one plain-words paragraph for each function."""
    faults = []
    heads = re.findall(r"^### `?(\w+)", text, re.MULTILINE)
    plain = plain_words(text)
    for f in funcs:
        if heads.count(f) != 1:
            faults.append(f"no single section for {f}")
        elif f not in plain:
            faults.append(f"no In plain words paragraph for {f}")
    return faults


def split_technical(text: str) -> str:
    """Return the text before the last section Technical notes."""
    i = text.find("\n## Technical notes")
    return text if i < 0 else text[:i]


def check_coverage(text: str, funcs: list[str], plain: dict[str, str]) -> list[str]:
    """Check the functions that a language page documents or leaves out."""
    faults = []
    heads = re.findall(r"^#+ (.*)$", text, re.MULTILINE)
    ids = {norm(w) for h in heads for w in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", h)}
    ids |= {i[3:] for i in ids if i.startswith("new")}
    ids |= {i[len("rmthinfilm"):] for i in ids if i.startswith("rmthinfilm")}
    skipped = set()
    for m in NOT_IN.finditer(text):
        skipped |= {norm(w) for w in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", m.group(1))}
    for f in funcs:
        if norm(f) in ids:
            if plain[f] not in text:
                faults.append(f"plain words of {f} differ from functions.md")
        elif norm(f) not in skipped:
            faults.append(f"{f} is neither documented nor in a Not in this language line")
    return faults


def check_user_page(name: str, text: str, funcs: list[str], plain: dict[str, str]) -> list[str]:
    """Check one page that has the user-page line. Return the faults, each with the page."""
    if MARK not in text:
        return []
    faults = []
    if LANGUAGES not in text:
        faults.append("the Languages line is missing or changed")
    if FOOTER not in text:
        faults.append("the footer is missing or changed")
    ends = ("functions.md", "under-construction.md", "numbers-with-an-uncertainty.md")
    special = name.endswith(ends)
    if not special and "## Release notes" not in text:
        faults.append("## Release notes is missing")
    body = split_technical(text)
    faults += [f"banned text: {b}" for b in BANNED if b in body]
    if not special and PREP not in text:
        faults += check_coverage(text, funcs, plain)
    return [f"{name}: {f}" for f in faults]


def run(root: Path) -> list[str]:
    """Check all pages under root. Return the faults."""
    funcs = crate_functions((root / "src/lib.rs").read_text())
    # Generated number forms share their plain function's documentation.
    generated = {
        name
        for path in (root / "src/generated").rglob("*.rs")
        for name in re.findall(r"^pub (?:const )?fn (\w+)", path.read_text(), re.MULTILINE)
    }
    funcs = [name for name in funcs if name not in generated]
    fpath = root / "docs/pages/functions.md"
    ftext = fpath.read_text()
    faults = [f"docs/pages/functions.md: {f}" for f in check_functions_page(ftext, funcs)]
    plain = plain_words(ftext)
    paths = [root / p for p in PAGES]
    paths += sorted((root / "docs").glob("*.md")) + sorted((root / "docs/pages").glob("*.md"))
    for p in paths:
        if p.is_file():
            rel = str(p.relative_to(root))
            faults += check_user_page(rel, p.read_text(), funcs, plain)
    return faults


def self_test() -> None:
    """Check that each kind of fault is found."""
    funcs = ["rafter_length", "roof_pitch"]
    base = (
        "# t\n"
        + LANGUAGES
        + "\n\n## Group\n\n### rafter_length\n\n"
        + PLAIN
        + " Tells you a length.\n\n### roof_pitch\n\n"
        + PLAIN
        + " Tells you a slope.\n\n"
        + FOOTER
        + "\n"
    )
    plain = plain_words(base)
    assert set(plain) == set(funcs), plain
    page = (
        "# Go\n"
        + LANGUAGES
        + "\n\n## Release notes\n\n### NewRafterLength\n\n"
        + PLAIN
        + " Tells you a length.\n\nNot in this language: roof_pitch\n\n"
        + FOOTER
        + "\n"
    )
    assert check_functions_page(base, funcs) == []
    assert check_user_page("go/README.md", page, funcs, plain) == []
    cobol = page.replace("### NewRafterLength", "### rm_thinfilm_rafter_length")
    assert not check_user_page("cobol/README.md", cobol, funcs, plain)
    broken = cobol.replace("rm_thinfilm_rafter_length", "x")
    assert check_user_page("cobol/README.md", broken, funcs, plain)
    cases = {
        "missing function section": base.replace("### roof_pitch", "### other"),
        "missing plain words": base.replace(PLAIN + " Tells you a slope.", "x"),
    }
    for label, text in cases.items():
        assert check_functions_page(text, funcs), label
    user = {
        "changed plain words": page.replace("Tells you a length.", "Gives a length."),
        "missing footer": page.replace("Copyright", "Copy"),
        "banned text": page + "\nSee PLAN.md\n",
        "missing languages line": page.replace("**Languages:**", "**Tongues:**"),
        "missing release notes": page.replace("## Release notes", "## Notes"),
        "function left out": page.replace("Not in this language: roof_pitch", ""),
    }
    for label, text in user.items():
        assert check_user_page("go/README.md", text, funcs, plain), label
    ok = page + "\n## Technical notes\n\nSee PLAN.md\n"
    assert check_user_page("go/README.md", ok, funcs, plain) == [], "technical notes"
    prep = page.split("### NewRafterLength")[0] + PREP + "\n\n" + FOOTER + "\n"
    assert not check_user_page("kotlin/README.md", prep, funcs, plain), "in preparation"
    assert check_user_page("kotlin/README.md", prep.replace(PREP, ""), funcs, plain), "ready"
    assert check_user_page("x.md", "no marker, PLAN.md", funcs, plain) == []
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        (root / "src/generated").mkdir(parents=True)
        (root / "docs/pages").mkdir(parents=True)
        (root / "docs/pages/functions.md").write_text(base, encoding="utf-8")
        (root / "docs/uncertainty-scope.md").write_text(
            base.replace("## Group", "## Release notes"), encoding="utf-8"
        )
        lib = "pub use roof::{rafter_length, roof_pitch, rafter_length_ratio, roof_pitch_f32};"
        (root / "src/lib.rs").write_text(lib, encoding="utf-8")
        (root / "src/generated/roof.rs").write_text(
            "pub fn rafter_length_ratio() {}\npub fn roof_pitch_f32() {}\n", encoding="utf-8"
        )
        assert not run(root), "generated forms share the plain function's page"
        handwritten = lib.replace("roof_pitch_f32", "roof_pitch_f32, handmade_ratio, handmade_f32")
        (root / "src/lib.rs").write_text(handwritten, encoding="utf-8")
        faults = run(root)
        for name in ("handmade_ratio", "handmade_f32"):
            assert f"docs/pages/functions.md: no single section for {name}" in faults
            assert any(
                f"docs/uncertainty-scope.md: {name} is neither documented" in f for f in faults
            )
    print("self-test ok")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
        sys.exit(0)
    found = run(ROOT)
    for f in found:
        print("FAIL:", f)
    if found:
        sys.exit(1)
    print("pages ok")
