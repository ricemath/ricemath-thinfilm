"""The register of sources and methods of the public functions.

Usage: python3 -I tools/bibliography.py --check [--root DIR]
       python3 -I tools/bibliography.py --write [--root DIR]

The files are described in docs/bibliography/README.md. `--check` prints each fault with the
name and what to write, and exits 1 when there is one. `--write` makes the files that are
made from the register: docs/bibliography/works.bib, docs/pages/bibliography.md, the
`# References` part of the rustdoc of each registered function, and one `**Sources:**` line
for each function in docs/pages/functions.md.
"""

import re
import sys
import tomllib
from pathlib import Path

DEFAULT_ROOT = Path(__file__).resolve().parent.parent
COMPLETE_KINDS = {"definition", "derived"}
KINDS = {
    "published",
    "textbook",
    "derived",
    "definition",
    "algorithm",
    "constants",
    "same-as",
}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READS = {"direct": 2, "via": 1, "none": 0}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
READ_WORDS = {
    "direct": "read by the author of the specification",
    "via": "taken from another source that was read",
    "none": "not read; the entry names the work only",
}
PAGE_LINK = "https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/bibliography.md"
PAID = "only a paid standard; closed by the owner's decision of 2026-12-25"


def slug(heading: str) -> str:
    """Return the anchor that GitHub gives to a heading."""
    s = heading.strip().lower()
    s = re.sub(r"[^\w\- ]", "", s)
    return s.replace(" ", "-")


def public_functions(root: Path) -> dict[str, str]:
    """Map each public function of src/ (`name` or `Type::name`) to its file."""
    found: dict[str, str] = {}
    for path in sorted((root / "src").rglob("*.rs")):
        cur = None
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.startswith("#[cfg(test)]"):
                break
            m = re.match(r"impl(?:<[^>]*>)?\s+(\w+)(?:<[^>]*>)?\s*\{", line)
            if m:
                cur = m.group(1)
            elif re.match(r"impl\b", line) or line.startswith("}"):
                cur = None
            m = re.match(r"pub (?:const )?fn (\w+)", line)
            if m:
                found[m.group(1)] = str(path.relative_to(root))
            m = re.match(r"    pub (?:const )?fn (\w+)", line)
            if m and cur:
                found[f"{cur}::{m.group(1)}"] = str(path.relative_to(root))
    return found


def load(root: Path) -> tuple[dict, dict, dict[str, str], set[str]]:
    """Read the register files. Return works, functions, gaps (name -> reason), first."""
    b = root / "docs/bibliography"
    works = tomllib.loads((b / "works.toml").read_text(encoding="utf-8"))
    funcs = tomllib.loads((b / "functions.toml").read_text(encoding="utf-8"))
    gaps = {}
    gap_file = root / "docs/missing-citations.txt"
    for line in gap_file.read_text(encoding="utf-8").splitlines():
        if line.strip():
            name, _, reason = line.partition("\t")
            gaps[name] = reason
    first = set((b / "first-gaps.txt").read_text(encoding="utf-8").split())
    return works, funcs, gaps, first


def headings(root: Path, target: str) -> set[str] | None:
    """Return the anchors of a method file, or None when the file is missing."""
    path = root / target
    if not path.is_file():
        return None
    return {
        slug(m.group(1))
        for m in re.finditer(r"^#+ (.*)$", path.read_text(encoding="utf-8"), re.MULTILINE)
    }


def is_complete(name: str, funcs: dict, root: Path, seen: tuple = ()) -> bool:
    """Return True when the entry of a function is complete (see the README)."""
    e = funcs.get(name)
    if not e:
        return False
    if e.get("kind") == "same-as":
        of = e.get("of")
        return of not in seen and bool(of) and is_complete(of, funcs, root, (*seen, name))
    if e.get("kind") in COMPLETE_KINDS:
        return section_ok(e, root)
    return any(
        r.get("read") in ("direct", "via") and r.get("locator") not in (None, "", "missing")
        for r in e.get("refs", [])
    )


def section_ok(e: dict, root: Path) -> bool:
    """Return True when the method section of an entry exists."""
    target, _, anchor = e.get("method", "").partition("#")
    anchors = headings(root, target) if target else None
    return anchors is not None and anchor in anchors


def check_entry(name: str, e: dict, works: dict, root: Path) -> list[str]:
    """Return the faults of one entry of functions.toml."""
    faults: list[str] = []
    if e.get("kind") not in KINDS:
        faults.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if e.get("kind") != "same-as" and not section_ok(e, root):
        faults.append(f"{name}: write the section {e.get('method', '(no method key)')}")
    for r in e.get("refs", []):
        faults.extend(check_ref(name, r, works))
    return faults


def check_ref(name: str, r: dict, works: dict) -> list[str]:
    """Return the faults of one ref of a function."""
    faults: list[str] = []
    if r.get("work") not in works:
        faults.append(f"{name}: ref names no work: {r.get('work')}; add it to works.toml")
    if r.get("read") not in READS:
        faults.append(f"{name}: read must be direct, via or none")
    if r.get("role") not in ROLES:
        faults.append(f"{name}: role must be one of {sorted(ROLES)}")
    if r.get("read") == "via" and r.get("via") not in works:
        faults.append(f"{name}: read via needs `via` = the key of the work that was read")
    if r.get("read") in ("direct", "via") and r.get("locator") in (None, "", "missing"):
        faults.append(f"{name}: a direct or via ref needs a locator; write one you read")
    return faults


def has_entry(name: str, funcs: dict) -> bool:
    """Return True when a name has an entry, or its type has a `Type::*` entry."""
    return name in funcs or f"{name.split('::', maxsplit=1)[0]}::*" in funcs


def check_gaps(public: dict, funcs: dict, gaps: dict, first: set, root: Path) -> list[str]:
    """Return the faults of the gap list against the entries and src/."""
    faults: list[str] = []
    faults.extend(
        f"{name}: public function with no entry; add it to docs/bibliography/"
        "functions.toml, or to docs/missing-citations.txt with a reason"
        for name in sorted(public)
        if not has_entry(name, funcs) and name not in gaps
    )
    for name, reason in gaps.items():
        if name not in public:
            faults.append(f"{name}: gap name does not exist in src/; remove the line")
        if name not in first:
            faults.append(f"{name}: not in first-gaps.txt; the gap list only gets shorter")
        if not reason.strip():
            faults.append(f"{name}: write the reason after the tab in missing-citations.txt")
        if name in funcs and is_complete(name, funcs, root):
            faults.append(f"{name}: complete, so remove it from docs/missing-citations.txt")
    faults.extend(
        f"{name}: not complete; add it to docs/missing-citations.txt with a reason"
        for name in sorted(funcs)
        if name not in gaps and not is_complete(name, funcs, root)
    )
    return faults


def check(root: Path) -> list[str]:
    """Return the faults of the register."""
    faults: list[str] = []
    works, funcs, gaps, first = load(root)
    public = public_functions(root)
    faults.extend(
        f"work {key}: kind must be one of {sorted(WORK_KINDS)}"
        for key, w in works.items()
        if w.get("kind") not in WORK_KINDS
    )
    for name, e in funcs.items():
        wild = name.endswith("::*") and any(p.startswith(name[:-1]) for p in public)
        if name not in public and not wild:
            faults.append(f"{name}: no such public function in src/; remove the entry")
        if e.get("kind") == "same-as" and e.get("of") not in funcs:
            faults.append(f"{name}: same-as needs `of` = an entry of the register")
        faults.extend(check_entry(name, e, works, root))
    faults.extend(check_gaps(public, funcs, gaps, first, root))
    faults.extend(check_specs(root, works, funcs))
    faults.extend(check_written(root))
    return faults


def check_specs(root: Path, works: dict, funcs: dict) -> list[str]:
    """Check that a spec citation with `work:` says no more than the register."""
    best: dict[str, int] = {}
    for e in funcs.values():
        for r in e.get("refs", []):
            best[r.get("work")] = max(best.get(r.get("work"), 0), READS.get(r.get("read"), 0))
    faults = []
    for spec in sorted((root / "spec").glob("*.yaml")):
        text = spec.read_text(encoding="utf-8")
        pattern = r"^\s+work:\s*(\S+)\s*\n(?:.*\n)*?\s+read:\s*(\S+)"
        for m in re.finditer(pattern, text, re.MULTILINE):
            key, read = m.group(1), m.group(2)
            if key not in works:
                faults.append(f"{spec.name}: citation names no work: {key}")
            elif READS.get(read, 0) > best.get(key, 0):
                faults.append(f"{spec.name}: read {read} of {key} says more than the register")
    return faults


def outputs(root: Path) -> dict[Path, str]:
    """Return the text of each written file, by path."""
    works, funcs, gaps, _ = load(root)
    out: dict[Path, str] = {}
    out[root / "docs/bibliography/works.bib"] = make_bib(works)
    out[root / "docs/pages/bibliography.md"] = make_page(works, funcs, gaps, root)
    out.update(rustdoc_outputs(root, works, funcs, gaps))
    fpath = root / "docs/pages/functions.md"
    if fpath.is_file():
        out[fpath] = functions_page(fpath.read_text(encoding="utf-8"), works, funcs, gaps)
    readme = root / "README.md"
    if readme.is_file():
        out[readme] = readme_text(readme.read_text(encoding="utf-8"), funcs, gaps, root)
    return out


def readme_text(text: str, funcs: dict, gaps: dict, root: Path) -> str:
    """Return the README with the one line of true counts and the link to the page."""
    complete = sum(1 for n in funcs if is_complete(n, funcs, root))
    line = (
        f"- Sources and methods: {len(public_functions(root))} public functions; "
        f"{complete} have a complete entry, {len(gaps)} are in the list of gaps. "
        f"[The page of sources]({PAGE_LINK}) lists each work and the functions that use it."
    )
    return re.sub(r"(?m)^- Sources and methods: .*$", lambda _: line, text)


def check_written(root: Path) -> list[str]:
    """Check that each written file equals what --write gives."""
    faults: list[str] = []
    try:
        wanted = outputs(root)
    except (OSError, KeyError, ValueError) as err:
        return [f"cannot make the written files: {err}"]
    for path, text in wanted.items():
        have = path.read_text(encoding="utf-8") if path.is_file() else None
        if have != text:
            faults.append(
                f"{path.relative_to(root)}: differs from the register; run "
                "python3 -I tools/bibliography.py --write",
            )
    return faults


def author_text(w: dict) -> str:
    """Return the authors of a work as one text."""
    return "; ".join(w.get("authors", []))


def short(w: dict) -> str:
    """Return one citation line of a work."""
    parts = [author_text(w), f"({w.get('year', 'year missing')})", w.get("title", "")]
    keys = ("container", "volume", "issue", "pages", "publisher", "edition")
    parts.extend(f"{k} {w[k]}" for k in keys if k in w)
    if "doi" in w:
        parts.append(f"doi:{w['doi']}")
    return ", ".join(p for p in parts if p)


BIB_KINDS = {
    "paper": "article",
    "book": "book",
    "report": "techreport",
    "standard": "misc",
    "dataset": "misc",
    "web": "misc",
    "code": "misc",
}
BIB_FIELDS = (
    ("container", "journal"),
    ("volume", "volume"),
    ("issue", "number"),
    ("pages", "pages"),
    ("publisher", "publisher"),
    ("edition", "edition"),
    ("doi", "doi"),
    ("url", "url"),
)


def make_bib(works: dict) -> str:
    """Return the text of works.bib."""
    out = ["% Made by tools/bibliography.py --write from docs/bibliography/works.toml.\n"]
    for key in sorted(works):
        w = works[key]
        out.append(f"@{BIB_KINDS[w['kind']]}{{{key},")
        out.append(f"  author = {{{' and '.join(w.get('authors', []))}}},")
        out.append(f"  title = {{{w.get('title', '')}}},")
        out.append(f"  year = {{{w.get('year', 'missing')}}},")
        out.extend(f"  {b} = {{{w[k]}}}," for k, b in BIB_FIELDS if k in w)
        out.append(f"  note = {{checked: {w.get('checked', 'no')}}}")
        out.append("}\n")
    return "\n".join(out)


def users(funcs: dict) -> dict[str, list[tuple[str, dict]]]:
    """Map each work key to the functions that cite it, with the ref."""
    by: dict[str, list[tuple[str, dict]]] = {}
    for name in sorted(funcs):
        for r in funcs[name].get("refs", []):
            by.setdefault(r["work"], []).append((name, r))
    return by


def make_page(works: dict, funcs: dict, gaps: dict, root: Path) -> str:
    """Return the text of docs/pages/bibliography.md."""
    complete = sum(1 for n in funcs if is_complete(n, funcs, root))
    out = [
        "# Sources of the functions",
        "",
        "Made by `tools/bibliography.py --write`. Do not edit by hand.",
        "",
        (
            f"{len(funcs)} functions have an entry; {complete} are complete; {len(gaps)} are in "
            "the list of functions with a missing source or method "
            "(`docs/missing-citations.txt`)."
        ),
        "",
    ]
    by = users(funcs)
    for key in sorted(works):
        w = works[key]
        out += [
            f"## {key}",
            "",
            short(w),
            "",
            f"Publication data checked: {w.get('checked', 'no')}.",
            "",
        ]
        out.extend(
            f"- `{name}`: {r.get('role')}; locator {r.get('locator', 'missing')}; "
            f"{READ_WORDS[r['read']]}."
            for name, r in by.get(key, [])
        )
        if not by.get(key):
            out.append("- No function uses this work.")
        out.append("")
    out += ["## Functions with a method but no cited work", ""]
    out.extend(
        f"- `{name}` ({e['kind']}): see `{e['method']}`."
        for name, e in sorted(funcs.items())
        if not e.get("refs") and e.get("kind") != "same-as"
    )
    out.append("")
    return "\n".join(out)


def reference_lines(name: str, e: dict, works: dict, gaps: dict) -> list[str]:
    """Return the doc comment lines of one function."""
    lines = ["# References", ""]
    if e.get("kind") == "same-as":
        lines.append(f"Same method as `{e['of']}`.")
        return lines
    lines.append(f"- Method: `{e['method']}`.")
    for r in e.get("refs", []):
        w = works.get(r["work"], {})
        via = f" (via {r.get('via', 'missing')})" if r.get("read") == "via" else ""
        lines.append(
            f"- {author_text(w)}, {w.get('title', '')}; locator: "
            f"{r.get('locator', 'missing')}; read: {r['read']}{via}; role: {r['role']}.",
        )
    if name in gaps:
        lines.append(f"- Gap: {gaps[name]}.")
    return lines


def doc_block(lines: list[str], i: int, indent: str) -> tuple[int, int]:
    """Return the start and end index of the doc comment above the function at line i."""
    end = i
    while end > 0 and lines[end - 1].lstrip().startswith("#["):
        end -= 1
    start = end
    while start > 0 and lines[start - 1].startswith(f"{indent}///"):
        start -= 1
    return start, end


def insert_references(text: str, entries: dict, works: dict, gaps: dict) -> str:
    """Insert or replace the `# References` part in the rustdoc of each entry of one file."""
    lines = text.split("\n")
    cur = None
    i = 0
    while i < len(lines):
        line = lines[i]
        if line.startswith("#[cfg(test)]"):
            break
        m = re.match(r"impl(?:<[^>]*>)?\s+(\w+)(?:<[^>]*>)?\s*\{", line)
        if m:
            cur = m.group(1)
        elif re.match(r"impl\b", line) or line.startswith("}"):
            cur = None
        m = re.match(r"(    )?pub (?:const )?fn (\w+)", line)
        name = None
        if m and (not m.group(1) or cur):
            name = f"{cur}::{m.group(2)}" if m.group(1) else m.group(2)
        if name in entries:
            indent = m.group(1) or ""
            start, end = doc_block(lines, i, indent)
            block = lines[start:end]
            for k, b in enumerate(block):
                if b.strip() == "/// # References":
                    block = block[:k]
                    while block and block[-1].strip() == "///":
                        block.pop()
                    break
            new = [f"{indent}///"] if block else []
            new += [
                f"{indent}/// {t}".rstrip()
                for t in reference_lines(name, entries[name], works, gaps)
            ]
            lines[start:end] = block + new
            i = start + len(block) + len(new)
            entries = {k: v for k, v in entries.items() if k != name}
            continue
        i += 1
    return "\n".join(lines)


def rustdoc_outputs(root: Path, works: dict, funcs: dict, gaps: dict) -> dict[Path, str]:
    """Return the text of each src file with the `# References` part of its entries."""
    by_file: dict[str, dict[str, dict]] = {}
    for name, rel in public_functions(root).items():
        if name in funcs:
            by_file.setdefault(rel, {})[name] = funcs[name]
    return {
        root / rel: insert_references(
            (root / rel).read_text(encoding="utf-8"),
            entries,
            works,
            gaps,
        )
        for rel, entries in by_file.items()
    }


def functions_page(text: str, works: dict, funcs: dict, gaps: dict) -> str:
    """Put one **Sources:** line at the end of each section of a registered function."""
    out = []
    for part in re.split(r"(?m)^(?=#{2,3} )", text):
        m = re.match(r"### `?(\w+)", part)
        e = funcs.get(m.group(1)) if m else None
        if m and e is not None:
            body = re.sub(r"(?m)^\*\*Sources:\*\*.*\n\n?", "", part).rstrip("\n")
            out.append(body + "\n\n" + sources_line(m.group(1), e, works, gaps) + "\n\n")
        else:
            out.append(part)
    return "".join(out)


def sources_line(name: str, e: dict, works: dict, gaps: dict) -> str:
    """Return the **Sources:** line of one function."""
    if e.get("kind") == "same-as":
        return f"**Sources:** same method as `{e['of']}`."
    cited = "; ".join(
        f"{works.get(r['work'], {}).get('title', r['work'])} ({READ_WORDS[r['read']]})"
        for r in e.get("refs", [])
    )
    base = f"**Sources:** method in `{e['method']}`"
    if cited:
        base += f"; {cited}"
    if name in gaps:
        base += f". Gap: {gaps[name]}"
    return base + "."


def write(root: Path) -> None:
    """Write every generated file."""
    for path, text in outputs(root).items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")


def main(argv: list[str]) -> int:
    """Run --check or --write; return the exit code."""
    root = DEFAULT_ROOT
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1])
    if "--write" in argv:
        write(root)
        return 0
    if "--check" in argv:
        faults = check(root)
        for f in faults:
            print(f"bibliography: {f}")
        if not faults:
            print("bibliography: ok")
        return 1 if faults else 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
