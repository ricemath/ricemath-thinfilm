#!/usr/bin/env python3
"""List the functions with an uncertainty form in the C header but none in Ada.

Usage:
  python3 tests/test_ada_uncertainty_coverage.py --list-missing
  python3 tests/test_ada_uncertainty_coverage.py --self-test

The list is calculated from the sources on each run. Nothing is stored.
"""
import os
import re
import sys
import tempfile

C_FORM = re.compile(r"\brm_thinfilm_([a-z0-9_]+?)(?:_f32)?_(?:u|propagate)(?:_f32)?\s*\(")
ADA_FUNC = re.compile(r"\bfunction\s+([A-Za-z0-9_]+)\s*(\((?:[^;()]|\([^()]*\))*\))?\s*return\b", re.S | re.I)


def c_names(header_dir):
    """Base names with a _u or _propagate form (an _f32 form counts with its f64 form)."""
    names = set()
    for fn in sorted(os.listdir(header_dir)):
        if fn.endswith(".h"):
            with open(os.path.join(header_dir, fn), encoding="utf-8") as f:
                names.update(C_FORM.findall(f.read()))
    return names


def ada_names(ada_dir):
    """Lower-case names of the functions that have a Measured input."""
    names = set()
    for root, _dirs, files in os.walk(ada_dir):
        for fn in files:
            if fn.endswith(".ads"):
                with open(os.path.join(root, fn), encoding="utf-8") as f:
                    text = re.sub(r"--[^\n]*", "", f.read())
                for m in ADA_FUNC.finditer(text):
                    if m.group(2) and re.search(r":\s*Measured\b", m.group(2), re.I):
                        names.add(m.group(1).lower())
    return names


def missing(header_dir, ada_dir):
    """Sorted base names that the C header has and the Ada directory has not."""
    return sorted(c_names(header_dir) - ada_names(ada_dir))


def self_test():
    with tempfile.TemporaryDirectory() as d:
        h = os.path.join(d, "inc")
        a = os.path.join(d, "ada")
        os.mkdir(h)
        os.mkdir(a)
        with open(os.path.join(h, "x.h"), "w") as f:
            f.write("int rm_thinfilm_alpha_u(a);\nint rm_thinfilm_alpha_f32_u(a);\n"
                    "int rm_thinfilm_beta_propagate(a);\nint rm_thinfilm_beta_propagate_f32(a);\n"
                    "int rm_thinfilm_gamma_f32_u(a);\nint rm_thinfilm_plain(a);\n")
        with open(os.path.join(a, "p.ads"), "w") as f:
            f.write("function Alpha (X : Measured) return Measured_Result;\n"
                    "function Gamma (X : Real) return Result;\n"
                    "--  function Beta (X : Measured) return Measured_Result;\n")
        got = missing(h, a)
        assert got == ["beta", "gamma"], got
    print("self-test ok")


if __name__ == "__main__":
    here = os.path.dirname(os.path.abspath(__file__))
    root = os.path.dirname(here)
    if "--self-test" in sys.argv:
        self_test()
    elif "--list-missing" in sys.argv:
        for n in missing(os.path.join(root, "capi", "include"), os.path.join(root, "ada")):
            print(n)
    else:
        sys.exit(__doc__)
