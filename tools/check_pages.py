#!/usr/bin/env python3
"""Check the user pages: docs/pages/functions.md and every page with the user-page line.

Run `python3 tools/check_pages.py` from the repository root, or with `--self-test`.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASE = "https://github.com/ricemath/ricemath-thinfilm/blob/main/"
_UC = BASE + "docs/pages/under-construction.md#"
_LINKS = [
    ("Rust", BASE + "README.md"), ("Go", BASE + "go/README.md"),
    ("Python", BASE + "python/README.md"),
    ("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
    ("C", BASE + "docs/c-api.md"), ("R (under construction)", _UC + "r"),
    ("Perl", BASE + "docs/perl.md"), ("Java (under construction)", _UC + "java"),
    ("Ada (under construction)", _UC + "ada"), ("Kotlin (under construction)", _UC + "kotlin"),
    ("Fortran (under construction)", _UC + "fortran"),
    ("MATLAB and Octave", BASE + "docs/matlab.md"),
    ("C# and .NET (under construction)", _UC + "csharp"), ("Excel", BASE + "docs/excel.md"),
    ("PHP (under construction)", _UC + "php"), ("Swift (under construction)", _UC + "swift"),
    ("Visual Basic (under construction)", _UC + "vb"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in _LINKS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]"
    f"({BASE}LICENSE-MIT) or the [Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
PLAIN = "**In plain words:**"
NOT_IN = re.compile(r"^Not in this language:(.*)$", re.M)


def norm(name):
    return name.replace("_", "").lower()


def crate_functions(lib_text):
    names = []
    for m in re.finditer(r"pub use \w+::(?:\{([^}]*)\}|(\w+));", lib_text):
        for n in (m.group(1) or m.group(2)).replace("\n", " ").split(","):
            n = n.strip()
            if n and n[0].islower():
                names.append(n)
    return names


def plain_words(text):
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


def check_functions_page(text, funcs):
    faults = []
    heads = re.findall(r"^### `?(\w+)", text, re.M)
    plain = plain_words(text)
    for f in funcs:
        if heads.count(f) != 1:
            faults.append(f"no single section for {f}")
        elif f not in plain:
            faults.append(f"no In plain words paragraph for {f}")
    return faults


def split_technical(text):
    i = text.find("\n## Technical notes")
    return text if i < 0 else text[:i]


def check_user_page(name, text, funcs, plain):
    if MARK not in text:
        return []
    faults = []
    if LANGUAGES not in text:
        faults.append("the Languages line is missing or changed")
    if FOOTER not in text:
        faults.append("the footer is missing or changed")
    special = name.endswith(("functions.md", "under-construction.md"))
    if not special and "## Release notes" not in text:
        faults.append("## Release notes is missing")
    body = split_technical(text)
    faults += [f"banned text: {b}" for b in BANNED if b in body]
    if name.endswith("under-construction.md"):
        return [f"{name}: {f}" for f in faults]
    heads = [h for h in re.findall(r"^#+ (.*)$", text, re.M)]
    ids = {norm(w) for h in heads for w in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", h)}
    ids |= {i[3:] for i in ids if i.startswith("new")}
    skipped = set()
    for m in NOT_IN.finditer(text):
        skipped |= {norm(w) for w in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", m.group(1))}
    if not name.endswith("functions.md"):
        for f in funcs:
            if norm(f) in ids:
                if plain[f] not in text:
                    faults.append(f"plain words of {f} differ from functions.md")
            elif norm(f) not in skipped:
                faults.append(f"{f} is neither documented nor in a Not in this language line")
    return [f"{name}: {f}" for f in faults]


def run(root):
    funcs = crate_functions((root / "src/lib.rs").read_text())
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


def self_test():
    funcs = ["rafter_length", "roof_pitch"]
    base = ("# t\n" + LANGUAGES + "\n\n## Group\n\n### rafter_length\n\n" + PLAIN + " Tells you a length.\n\n"
            "### roof_pitch\n\n" + PLAIN + " Tells you a slope.\n\n" + FOOTER + "\n")
    plain = plain_words(base)
    assert set(plain) == set(funcs), plain
    page = ("# Go\n" + LANGUAGES + "\n\n## Release notes\n\n### NewRafterLength\n\n" + PLAIN +
            " Tells you a length.\n\nNot in this language: roof_pitch\n\n" + FOOTER + "\n")
    assert check_functions_page(base, funcs) == []
    assert check_user_page("go/README.md", page, funcs, plain) == []
    cases = {
        "missing function section": (check_functions_page, base.replace("### roof_pitch", "### other"), funcs),
        "missing plain words": (check_functions_page, base.replace(PLAIN + " Tells you a slope.", "x"), funcs),
    }
    for label, (fn, text, fl) in cases.items():
        assert fn(text, fl), label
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
    assert check_user_page("x.md", "no marker, PLAN.md", funcs, plain) == []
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
