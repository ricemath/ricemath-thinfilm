"""Tests of tools/bibliography.py: each failure of --check on a small sample tree.

Run: python3 -I tests/bibliography/test_bibliography.py (standard library only).
"""

import importlib.util
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
SPEC = importlib.util.spec_from_file_location("bibliography", ROOT / "tools/bibliography.py")
bib = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(bib)

SRC = "/// Doc.\npub fn alpha(x: f64) -> f64 {\n    x\n}\n\n/// Doc.\npub fn beta(x: f64) -> f64 {\n    x\n}\n"
WORKS = '[smith2000]\nkind = "paper"\nauthors = ["Smith, A."]\ntitle = "T"\nyear = 2000\nchecked = "no"\n'
FUNCS = (
    '["alpha"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\n\n'
    '["beta"]\nkind = "published"\nmethod = "docs/methods/m.md#beta"\n'
    'refs = [{ work = "smith2000", locator = "eq. 1", read = "direct", role = "formula" }]\n'
)
METHODS = "# M\n\n## alpha\n\nDefinition.\n\n## beta\n\nFormula.\n"


def sample(root: Path, src=SRC, works=WORKS, funcs=FUNCS, gaps="", first="", methods=METHODS):
    """Write a small tree and its generated files."""
    files = {
        "src/m.rs": src,
        "docs/bibliography/works.toml": works,
        "docs/bibliography/functions.toml": funcs,
        "docs/bibliography/first-gaps.txt": first,
        "docs/missing-citations.txt": gaps,
        "docs/methods/m.md": methods,
    }
    for rel, text in files.items():
        path = root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    (root / "spec").mkdir(exist_ok=True)
    bib.write(root)


class CheckTest(unittest.TestCase):
    def faults(self, **kw):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            sample(root, **kw)
            return bib.check(root)

    def has(self, faults, *words):
        self.assertTrue(any(all(w in f for w in words) for f in faults), faults)

    def test_clean_sample_passes(self):
        self.assertEqual(self.faults(), [])

    def test_new_public_function_without_entry_fails_and_names_it(self):
        src = SRC + "\npub fn gamma() -> f64 {\n    1.0\n}\n"
        self.has(self.faults(src=src), "gamma", "no entry")

    def test_gap_name_not_in_first_gaps_fails(self):
        src = SRC + "\npub fn gamma() -> f64 {\n    1.0\n}\n"
        self.has(self.faults(src=src, gaps="gamma\tnext part\n"), "gamma", "first-gaps")

    def test_gap_name_in_first_gaps_passes(self):
        src = SRC + "\npub fn gamma() -> f64 {\n    1.0\n}\n"
        self.assertEqual(self.faults(src=src, gaps="gamma\tnext part\n", first="gamma\n"), [])

    def test_complete_function_in_gap_list_fails(self):
        self.has(self.faults(gaps="alpha\tx\n", first="alpha\n"), "alpha", "complete")

    def test_incomplete_function_must_be_in_gap_list(self):
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace("eq. 1", "missing")
        self.has(self.faults(funcs=funcs), "beta", "not complete")
        self.assertEqual(self.faults(funcs=funcs, gaps="beta\tnot read\n", first="beta\n"), [])

    def test_gap_name_missing_in_src_fails(self):
        self.has(self.faults(gaps="nothing\tx\n", first="nothing\n"), "nothing", "src/")

    def test_entry_name_missing_in_src_fails(self):
        funcs = FUNCS + '\n["delta"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\n'
        self.has(self.faults(funcs=funcs), "delta", "no such public function")

    def test_ref_without_work_fails(self):
        self.has(self.faults(funcs=FUNCS.replace('"smith2000"', '"nobody1"')), "nobody1")

    def test_via_missing_fails(self):
        funcs = FUNCS.replace('read = "direct"', 'read = "via"')
        self.has(self.faults(funcs=funcs), "beta", "via")

    def test_heading_missing_fails(self):
        self.has(self.faults(methods="# M\n\n## alpha\n"), "beta", "docs/methods/m.md#beta")

    def test_direct_ref_without_locator_fails(self):
        funcs = FUNCS.replace("eq. 1", "missing")
        self.has(self.faults(funcs=funcs, gaps="beta\tx\n", first="beta\n"), "beta", "locator")

    def test_written_file_that_differs_fails(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            sample(root)
            (root / "docs/bibliography/works.bib").write_text("changed\n", encoding="utf-8")
            self.has(bib.check(root), "works.bib", "differs")

    def test_rustdoc_has_references_and_write_is_stable(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            sample(root)
            text = (root / "src/m.rs").read_text(encoding="utf-8")
            self.assertIn("/// # References", text)
            self.assertEqual(text.count("/// # References"), 2)
            bib.write(root)
            self.assertEqual((root / "src/m.rs").read_text(encoding="utf-8"), text)

    def test_spec_citation_may_not_say_more_than_the_register(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace("eq. 1", "missing")
            sample(root, funcs=funcs, gaps="beta\tx\n", first="beta\n")
            spec = '  - source: "S"\n    work: smith2000\n    locator: "x"\n    read: direct\n'
            (root / "spec/m.yaml").write_text(spec, encoding="utf-8")
            self.has(bib.check(root), "smith2000", "more than the register")

    def test_same_as_follows_the_complete_function(self):
        funcs = FUNCS + '\n["beta_u"]\nkind = "same-as"\nof = "alpha"\n'
        src = SRC + "\npub fn beta_u(x: f64) -> f64 {\n    x\n}\n"
        self.assertEqual(self.faults(src=src, funcs=funcs), [])


if __name__ == "__main__":
    unittest.main()
