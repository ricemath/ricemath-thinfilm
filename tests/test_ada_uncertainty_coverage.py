"""List the functions with an uncertainty form in the C header but none in Ada.

Usage:
  python3 tests/test_ada_uncertainty_coverage.py --list-missing
  python3 tests/test_ada_uncertainty_coverage.py --self-test

The list is calculated from the sources on each run. Nothing is stored.
"""

import re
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
    print("self-test ok")


if __name__ == "__main__":
    root = Path(__file__).resolve().parent.parent
    if "--self-test" in sys.argv:
        self_test()
    elif "--list-missing" in sys.argv:
        for n in missing(root / "capi" / "include", root / "ada"):
            print(n)
    else:
        sys.exit(__doc__)
