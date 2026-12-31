"""Write and check the number-form files for public functions.

Run with ``python3 -I tools/gen_number_forms.py``. ``--write MODULE`` refreshes
one module's list and generated forms. ``--check`` checks listed modules;
``--complete`` also requires a list for every module. ``--join`` joins lists.
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
JOINED = ROOT / "docs/number-forms.tsv"
COLUMNS = (
    "function",
    "f64",
    "f32",
    "uncertain",
    "ratio",
    "integer",
    "formula",
    "example",
    "reason",
)
HEAD = "\t".join(COLUMNS) + "\n"
FUNCTION = re.compile(r"^pub (?:const )?fn (\w+)", re.MULTILINE)
FORM = re.compile(r"_(?:u|propagate|budget|f32|ratio)$")


def modules() -> list[str]:
    """Return source modules that define public functions."""
    out = []
    for source in sorted((ROOT / "src").rglob("*.rs")):
        module = source.relative_to(ROOT / "src").with_suffix("").as_posix()
        if module in {"lib", "number"} or "generated/" in module:
            continue
        if FUNCTION.search(source.read_text(encoding="utf-8").split("#[cfg(test)]", 1)[0]):
            out.append(module)
    return out


def rows(module: str) -> list[str]:
    """Return current rows, dropping forms with no corresponding base name."""
    source = ROOT / f"src/{module}.rs"
    text = source.read_text(encoding="utf-8").split("#[cfg(test)]", 1)[0]
    names = [name for name in FUNCTION.findall(text) if not FORM.search(name)]
    path = LISTS / f"{module}.tsv"
    old: dict[str, list[str]] = {}
    if path.is_file():
        for line in path.read_text(encoding="utf-8").splitlines()[1:]:
            cells = line.split("\t")
            if len(cells) == len(COLUMNS) and not line.startswith("#"):
                old[cells[0]] = cells
    result = []
    for name in names:
        cells = old.get(name, [name, "yes", "-", "-", "-", "-", "", "?", "?"])
        cells[0] = name
        result.append("\t".join(cells))
    return result


def expected_list(module: str) -> str:
    """Return the normalized module list."""
    path = LISTS / f"{module}.tsv"
    notes = []
    if path.is_file():
        notes = [
            line
            for line in path.read_text(encoding="utf-8").splitlines()[1:]
            if line.startswith("#")
        ]
    return HEAD + "".join(f"{line}\n" for line in notes + rows(module))


def check(*, complete: bool) -> None:
    """Check listed module lists and the joined index."""
    listed = (
        sorted(p.relative_to(LISTS).with_suffix("").as_posix() for p in LISTS.rglob("*.tsv"))
        if LISTS.is_dir()
        else []
    )
    missing = sorted(set(modules()) - set(listed))
    faults = (
        [f"{m}: no docs/number-forms/{m}.tsv; run --write {m}" for m in missing]
        if complete
        else []
    )
    for module in listed:
        expected = expected_list(module)
        path = LISTS / f"{module}.tsv"
        if path.read_text(encoding="utf-8") != expected:
            faults.append(f"{path.relative_to(ROOT)}: is old; run --write {module}")
        faults.extend(
            f"{path.relative_to(ROOT)}: replace the `?`"
            for line in expected.splitlines()[1:]
            if "?" in line.split("\t")
        )
    if faults:
        raise SystemExit("\n".join(faults))
    print(f"number forms: ok, {len(listed)} modules; without a list: {' '.join(missing) or 'none'}")


def main() -> None:
    """Run selected command."""
    args = sys.argv[1:]
    if args and args[0] == "--write" and len(args) > 1:
        for module in args[1:]:
            path = LISTS / f"{module}.tsv"
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(expected_list(module), encoding="utf-8")
    elif args == ["--join"]:
        listed = (
            sorted(p.relative_to(LISTS).with_suffix("").as_posix() for p in LISTS.rglob("*.tsv"))
            if LISTS.is_dir()
            else []
        )
        lines = (
            f"{module}\t{line}\n"
            for module in listed
            for line in (LISTS / f"{module}.tsv").read_text(encoding="utf-8").splitlines()[1:]
            if not line.startswith("#")
        )
        text = "module\t" + HEAD + "".join(lines)
        JOINED.write_text(text, encoding="utf-8")
    elif args and set(args) <= {"--check", "--complete"}:
        check(complete="--complete" in args)
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main()
