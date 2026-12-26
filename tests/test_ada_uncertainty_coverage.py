"""List the functions with an uncertainty form in the C header but none in Ada.

Usage:
  python3 tests/test_ada_uncertainty_coverage.py --check
  python3 tests/test_ada_uncertainty_coverage.py --check-copy-removed
  python3 tests/test_ada_uncertainty_coverage.py --list-missing
  python3 tests/test_ada_uncertainty_coverage.py --self-test

The list is calculated from the sources on each run. Nothing is stored.
"""

import re
import shutil
import sys
import tempfile
from pathlib import Path

C_FORM = re.compile(r"\brm_thinfilm_([a-z0-9_]+?)(?:_f32)?_(?:u|propagate)(?:_f32)?\s*\(")
ADA_FUNC = re.compile(
    r"\bfunction\s+([A-Za-z0-9_]+)\s*(\((?:[^()]|\([^()]*\))*\))?\s*return\b",
    re.DOTALL | re.IGNORECASE,
)


# Functions that cannot have an Ada uncertainty form: base name -> technical reason.
# The list is empty: every function with a C form has an Ada form.
ADA_EXCEPTIONS: dict[str, str] = {}


def c_names(header_dir: Path) -> set[str]:
    """Return the base names with a _u or _propagate form (an _f32 form counts with its f64)."""
    names: set[str] = set()
    for path in sorted(Path(header_dir).glob("*.h")):
        names.update(C_FORM.findall(path.read_text(encoding="utf-8")))
    return names


def ada_names(ada_dir: Path) -> set[str]:
    """Return the lower-case names of the functions that have a Measured input."""
    names: set[str] = set()
    for path in Path(ada_dir).rglob("*.ads"):
        text = re.sub(r"--[^\n]*", "", path.read_text(encoding="utf-8"))
        for m in ADA_FUNC.finditer(text):
            if m.group(2) and re.search(r":\s*Measured\b", m.group(2), re.IGNORECASE):
                names.add(m.group(1).lower())
    return names


def missing(header_dir: Path, ada_dir: Path) -> list[str]:
    """Return the sorted base names that the C header has and the Ada directory has not."""
    return sorted(c_names(header_dir) - ada_names(ada_dir) - set(ADA_EXCEPTIONS))


def exception_errors(header_dir: Path, ada_dir: Path) -> list[str]:
    """Return one message for each bad exception: no reason, not in the C header, or has an Ada form."""
    errors: list[str] = []
    c = c_names(header_dir)
    ada = ada_names(ada_dir)
    for name, reason in sorted(ADA_EXCEPTIONS.items()):
        if not reason.strip() or reason.strip().lower() == "not written yet":
            errors.append(f"exception {name}: no valid reason")
        if name not in c:
            errors.append(f"exception {name}: not in the C header")
        if name in ada:
            errors.append(f"exception {name}: has an uncertainty form in ada/")
    return errors


def check(header_dir: Path, ada_dir: Path) -> list[str]:
    """Return all failure messages of the real-tree check (empty list means pass)."""
    errors = [f"missing Ada uncertainty form: {n}" for n in missing(header_dir, ada_dir)]
    return errors + exception_errors(header_dir, ada_dir)


def removed_form_test(root: Path) -> None:
    """Copy ada/ to a temporary directory, remove one overload there, and check the failure names it."""
    with tempfile.TemporaryDirectory() as d:
        copy = Path(d) / "ada"
        shutil.copytree(root / "ada", copy, ignore=shutil.ignore_patterns("obj", "lib", "bin"))
        names = sorted(ada_names(copy) & c_names(root / "capi" / "include"))
        if not names:
            sys.exit("removed-form test failed: no form to remove")
        victim = names[0]
        for path in copy.rglob("*.ads"):
            text = path.read_text(encoding="utf-8")
            # Rename the function in each declaration that has a Measured input.
            def rename(m: "re.Match[str]") -> str:
                if (
                    m.group(1).lower() == victim
                    and m.group(2)
                    and re.search(r":\s*Measured\b", m.group(2), re.IGNORECASE)
                ):
                    return m.group(0).replace(m.group(1), "Removed_" + m.group(1), 1)
                return m.group(0)

            new = ADA_FUNC.sub(rename, text)
            if new != text:
                path.write_text(new, encoding="utf-8")
        got = check(root / "capi" / "include", copy)
        if not any(victim in e for e in got):
            sys.exit(f"removed-form test failed: {victim} not reported: {got!r}")
    print("removed-form test ok: " + victim)


def self_test() -> None:
    """Check the comparison on small temporary directories."""
    with tempfile.TemporaryDirectory() as d:
        h = Path(d) / "inc"
        a = Path(d) / "ada"
        h.mkdir()
        a.mkdir()
        (h / "x.h").write_text(
            "int rm_thinfilm_alpha_u(a);\nint rm_thinfilm_alpha_f32_u(a);\n"
            "int rm_thinfilm_beta_propagate(a);\nint rm_thinfilm_beta_propagate_f32(a);\n"
            "int rm_thinfilm_gamma_f32_u(a);\nint rm_thinfilm_plain(a);\n",
        )
        (a / "p.ads").write_text(
            "function Alpha (X : Measured) return Measured_Result;\n"
            "function Gamma (X : Real) return Result;\n"
            "--  function Beta (X : Measured) return Measured_Result;\n",
        )
        got = missing(h, a)
        reasons = [r.strip().lower() for r in ADA_EXCEPTIONS.values()]
        bad = [r for r in reasons if not r or r == "not written yet"]
        if bad:
            sys.exit("self-test failed: bad exception reason")
        if got != ["beta", "gamma"]:
            sys.exit("self-test failed: " + repr(got))
        saved = ADA_EXCEPTIONS.copy()
        try:
            ADA_EXCEPTIONS.update({"alpha": "reason", "nothere": "reason"})
            errs = exception_errors(h, a)
        finally:
            ADA_EXCEPTIONS.clear()
            ADA_EXCEPTIONS.update(saved)
        if not any("alpha" in e for e in errs) or not any("nothere" in e for e in errs):
            sys.exit("self-test failed: old exceptions: " + repr(errs))
    print("self-test ok")


if __name__ == "__main__":
    root = Path(__file__).resolve().parent.parent
    if "--self-test" in sys.argv:
        self_test()
    elif "--check" in sys.argv:
        errs = check(root / "capi" / "include", root / "ada")
        if errs:
            sys.exit("\n".join(errs))
        print("coverage ok")
    elif "--check-copy-removed" in sys.argv:
        removed_form_test(root)
    elif "--list-missing" in sys.argv:
        for n in missing(root / "capi" / "include", root / "ada"):
            print(n)
    else:
        sys.exit(__doc__)
