"""Tests of tools/bibliography.py: each failure of --check on a small sample tree.

Run: python3 -I tests/bibliography/test_bibliography.py (standard library only).
"""

import importlib.util
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
SPEC = importlib.util.spec_from_file_location("bibliography", ROOT / "tools/bibliography.py")
assert SPEC is not None
assert SPEC.loader is not None
bib = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(bib)

FN = "/// Doc.\npub fn {}(x: f64) -> f64 {{\n    x\n}}\n"
SRC = FN.format("alpha") + "\n" + FN.format("beta")
GAMMA = "\n" + FN.format("gamma")
WORKS = '[smith2000]\nkind = "paper"\nauthors = ["Smith, A."]\ntitle = "T"\nyear = 2000\n'
BETA_REF = 'refs = [{ work = "smith2000", locator = "eq. 1", read = "direct", role = "formula" }]\n'
FUNCS = (
    '["alpha"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\n\n'
    '["beta"]\nkind = "published"\nmethod = "docs/methods/m.md#beta"\n' + BETA_REF
)
UNREAD = FUNCS.replace('read = "direct"', 'read = "none"').replace("eq. 1", "missing")
METHODS = "# M\n\n## alpha\n\nDefinition.\n\n## beta\n\nFormula.\n"
DEFAULTS = {
    "src": SRC,
    "works": WORKS,
    "funcs": FUNCS,
    "gaps": "",
    "first": "",
    "methods": METHODS,
}


def sample(root: Path, **kw: str) -> None:
    """Write a small tree and its generated files."""
    given = DEFAULTS | kw
    files = {
        "src/m.rs": given["src"],
        "docs/bibliography/works.toml": given["works"],
        "docs/bibliography/functions.toml": given["funcs"],
        "docs/bibliography/first-gaps.txt": given["first"],
        "docs/missing-citations.txt": given["gaps"],
        "docs/methods/m.md": given["methods"],
    }
    for rel, text in files.items():
        path = root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    (root / "spec").mkdir(exist_ok=True)
    bib.write(root)


def faults_of(**kw: str) -> list[str]:
    """Return the faults that --check finds in a sample tree."""
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        sample(root, **kw)
        return bib.check(root)


def has(faults: list[str], *words: str) -> bool:
    """Return True when one fault has all the words."""
    return any(all(w in f for w in words) for f in faults)


def test_clean_sample_passes() -> None:
    """A sample with entries, sections and a read ref has no fault."""
    assert not faults_of()


def test_generated_forms_inherit_plain_citations() -> None:
    """Given generated forms, the check uses the plain function's citation only."""
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        sample(root)
        generated = root / "src/generated/forms.rs"
        generated.parent.mkdir()
        generated.write_text(FN.format("alpha_ratio") + FN.format("alpha_f32"), encoding="utf-8")
        assert not bib.check(root)
        # Hand-written forms still need their own entries.
        (root / "src/hand.rs").write_text(FN.format("gamma_ratio"), encoding="utf-8")
        assert has(bib.check(root), "gamma_ratio", "no entry")


def test_new_public_function_without_entry_fails_and_names_it() -> None:
    """Given a new public function with no entry, then the check names it."""
    assert has(faults_of(src=SRC + GAMMA), "gamma", "no entry")


def test_gap_name_not_in_first_gaps_fails() -> None:
    """Given a gap name that is not in first-gaps.txt, then the check fails."""
    assert has(faults_of(src=SRC + GAMMA, gaps="gamma\tnext part\n"), "gamma", "first-gaps")


def test_gap_name_in_first_gaps_passes() -> None:
    """Given a gap name that is in first-gaps.txt, then the check passes."""
    assert not faults_of(src=SRC + GAMMA, gaps="gamma\tnext part\n", first="gamma\n")


def test_complete_function_in_gap_list_fails() -> None:
    """Given a complete function in the gap list, then the check fails."""
    assert has(faults_of(gaps="alpha\tx\n", first="alpha\n"), "alpha", "complete")


def test_incomplete_function_must_be_in_gap_list() -> None:
    """Given a ref with read none, the function must be in the gap list."""
    assert has(faults_of(funcs=UNREAD), "beta", "not complete")
    assert not faults_of(funcs=UNREAD, gaps="beta\tnot read\n", first="beta\n")


def test_gap_name_missing_in_src_fails() -> None:
    """Given a gap name that is not in src/, then the check fails."""
    assert has(faults_of(gaps="nothing\tx\n", first="nothing\n"), "nothing", "src/")


def test_entry_name_missing_in_src_fails() -> None:
    """Given an entry for a function that does not exist, then the check fails."""
    extra = '\n["delta"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\n'
    assert has(faults_of(funcs=FUNCS + extra), "delta", "no such public function")


def test_ref_without_work_fails() -> None:
    """Given a ref that names no work, then the check fails."""
    assert has(faults_of(funcs=FUNCS.replace('"smith2000"', '"nobody1"')), "nobody1")


def test_via_missing_fails() -> None:
    """Given read via with no via key, then the check fails."""
    assert has(faults_of(funcs=FUNCS.replace('read = "direct"', 'read = "via"')), "beta", "via")


def test_heading_missing_fails() -> None:
    """Given a method file without the heading, then the check names the section."""
    assert has(faults_of(methods="# M\n\n## alpha\n"), "beta", "docs/methods/m.md#beta")


def test_direct_ref_without_locator_fails() -> None:
    """Given a direct ref with locator missing, then the check fails."""
    funcs = FUNCS.replace("eq. 1", "missing")
    assert has(faults_of(funcs=funcs, gaps="beta\tx\n", first="beta\n"), "beta", "locator")


def test_written_file_that_differs_fails() -> None:
    """Given a rustdoc that was edited by hand, then the check fails."""
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        sample(root)
        path = root / "src/m.rs"
        text = path.read_text(encoding="utf-8").replace("- Method:", "- Edit:")
        path.write_text(text, encoding="utf-8")
        assert has(bib.check(root), "m.rs", "differs")


def test_check_writes_the_files_that_are_not_in_git() -> None:
    """Given a changed works.bib, then --check writes it again and does not compare it."""
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        sample(root)
        (root / "docs/bibliography/works.bib").write_text("changed\n", encoding="utf-8")
        (root / "docs/pages/bibliography.md").unlink(missing_ok=True)
        assert not bib.check(root)
        assert "@" in (root / "docs/bibliography/works.bib").read_text(encoding="utf-8")
        assert (root / "docs/pages/bibliography.md").is_file()


def test_rustdoc_has_references_and_write_is_stable() -> None:
    """Given a second --write, then the rustdoc does not change."""
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        sample(root)
        text = (root / "src/m.rs").read_text(encoding="utf-8")
        assert text.count("/// # References") == 2
        bib.write(root)
        assert (root / "src/m.rs").read_text(encoding="utf-8") == text


def test_spec_citation_may_not_say_more_than_the_register() -> None:
    """Given a spec read that is above the register, then the check fails."""
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        sample(root, funcs=UNREAD, gaps="beta\tx\n", first="beta\n")
        spec = '  - source: "S"\n    work: smith2000\n    locator: "x"\n    read: direct\n'
        (root / "spec/m.yaml").write_text(spec, encoding="utf-8")
        assert has(bib.check(root), "smith2000", "more than the register")


def test_same_as_follows_the_complete_function() -> None:
    """Given a same-as entry of a complete function, then the check passes."""
    funcs = FUNCS + '\n["gamma"]\nkind = "same-as"\nof = "alpha"\n'
    assert not faults_of(src=SRC + GAMMA, funcs=funcs)


def main() -> int:
    """Run every test function; return 1 on the first failure."""
    count = 0
    for name, fn in sorted(globals().items()):
        if name.startswith("test_") and callable(fn):
            fn()
            count += 1
    sys.stdout.write(f"bibliography tests: {count} passed\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
