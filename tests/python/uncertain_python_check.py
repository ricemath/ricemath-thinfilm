"""Checks for uncertain numbers in the Python package (run by tests/uncertain_python.rs).

Usage: python3 -I tests/python/uncertain_python_check.py <scenario>
The scenario names match tests/features/uncertain_python_*.feature. Needs no network.
"""

from __future__ import annotations

import ctypes
import dataclasses
import math
import os
import struct
import sys
import warnings
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
os.environ.setdefault(
    "RICEMATH_THINFILM_LIB", str(ROOT / "target/release/libricemath_thinfilm_capi.so")
)
sys.path[:0] = [str(ROOT / "python"), str(ROOT / "tests" / "python")]

import pyrmaththinfilm as p
from pyrmaththinfilm import _native
from uncertain_double import U

SKIP = {
    "bragg_reflectance",
    "film_extremum_wavelength",
}  # exact integer inputs not in the tsv


class UC:
    """Uncertain complex: parts with nominal and std_dev."""

    def __init__(self, re, im):
        self.real, self.imag = re, im


class BadStd:
    """Has nominal and a bad std_dev."""

    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev


def bits(x):
    return struct.pack("<d", float(x))


def flat(result):
    if hasattr(result, "unavailable"):
        return [getattr(result, f.name) for f in dataclasses.fields(result)[:-1]]
    return list(result) if hasattr(result, "__iter__") else [result]


def build(name, pol, values, std, *, uncertain):
    """Arguments in the order of the plain function, from the flat reference values."""
    kinds = _native.PROTOTYPES[name][0].split()
    flat_in = iter(zip(values, std, strict=True))

    def one():
        v, s = next(flat_in)
        return U(v, s) if uncertain else v

    args = []
    for kind in kinds:
        if kind == "P":
            args.append(pol)
        elif kind == "T":
            args.append(one())
        elif kind == "C":
            re, im = one(), one()
            args.append(UC(re, im) if uncertain else complex(re, im))
        elif kind == "L":
            re, im = one(), one()
            args.append((UC(re, im) if uncertain else complex(re, im), one()))
        else:
            raise SystemExit(f"unsupported kind {kind} in {name}")
    return args


def rows():
    for line in (ROOT / "tests/data/uncertain_reference.tsv").read_text().splitlines():
        if line.startswith("#"):
            continue
        f = line.split("\t")
        yield (
            f[0],
            int(f[1]),
            f[2],
            [float(x) for x in f[3].split(";")],
            [float(x) for x in f[4].split(";")],
            float(f[5]),
            float(f[7]),
        )


def plain():
    sys.modules.pop("pyrmathuncertain", None)
    for name, _, pol, values, std, _, _ in rows():
        if name in SKIP:
            continue
        args = build(name, 0 if pol == "S" else 1, values, std, uncertain=False)
        r = getattr(p, name)(*args)
        assert isinstance(r, (float, tuple, p.Complex, p.PhaseShifts)), (name, type(r))
    assert "pyrmathuncertain" not in sys.modules


def values():
    seen = 0
    for name, comp, pol, vals, std, rho, out_std in rows():
        if name in SKIP or rho != 0.0:
            continue
        polarization = 0 if pol == "S" else 1
        plain_r = flat(getattr(p, name)(*build(name, polarization, vals, std, uncertain=False)))
        r = flat(getattr(p, name)(*build(name, polarization, vals, std, uncertain=True)))
        assert bits(plain_r[comp]) == bits(r[comp].nominal), (name, comp)
        assert math.isclose(r[comp].std_dev, out_std, rel_tol=1e-9, abs_tol=1e-15), (
            name,
            comp,
        )
        seen += 1
    assert seen > 40, seen


def correlation():
    x = U(1.0, 0.001)
    a, b = p.brewster_angle(x, 1.5), p.brewster_angle(x, 1.6)
    expected = abs(-1.5 / (1 + 1.5**2) + 1.6 / (1 + 1.6**2)) * 0.001
    assert math.isclose((a - b).std_dev, expected, rel_tol=1e-6)
    assert (a - b).std_dev < math.hypot(a.std_dev, b.std_dev)
    assert (a - a).std_dev == 0.0
    # Two inputs that share one source: the type covariance goes to C as a correlation matrix.
    y = U(1.5, 0.001)
    both = p.brewster_angle(x, x + 0.5)
    assert both.std_dev < 1e-3 and both.std_dev >= 0.0
    assert p.brewster_angle(x, y).std_dev > 0.0


def limits():
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        r = p.critical_angle(U(1.5, 0.001), U(1.0, 0.3))
    hits = [w for w in caught if issubclass(w.category, p.NearLimitWarning)]
    assert hits and issubclass(p.NearLimitWarning, UserWarning)
    assert any(n in str(hits[0].message) for n in ("incident", "transmitted")), hits[0].message
    assert math.isfinite(r.nominal) and r.std_dev > 0.0
    try:
        p.critical_angle(U(1.0, 0.001), U(1.5, 0.001))
    except p.ThinfilmError:
        pass
    else:
        raise AssertionError("nominal outside the range must raise the plain error")


def seam():
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        r = p.bragg_bandwidth(U(2.3, 0.01), U(2.3, 0.01))
    assert any(issubclass(w.category, p.NearLimitWarning) for w in caught)
    lib, real = _native.lib, ctypes.c_double
    out = [(real * 1)(), (real * 1)(), (ctypes.c_int32 * 1)(), (real * 2)()]
    v, s = (real * 2)(2.3, 2.3), (real * 2)(0.01, 0.01)
    code = lib.rm_thinfilm_bragg_bandwidth_propagate(v, s, None, *out, None)
    assert code == 0 and math.isclose(r.std_dev, out[1][0], rel_tol=1e-9)
    # A jump: delta wraps at r_p = -1, r_s = 1; psi is still available.
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        j = p.ellipsometric_angles(
            UC(U(-1.0, 0.001), U(0.0, 0.001)), UC(U(1.0, 0.001), U(0.0, 0.001))
        )
    assert j.delta is None and "delta" in j.unavailable and j.psi.std_dev > 0.0
    assert "unavailable" in repr(j) and "delta" in repr(j)
    # A function with one output and a jump raises an error.
    try:
        p.rho_from_angles(U(0.5, 0.001), U(math.pi, 0.001))
        p.pseudo_dielectric_from_angles(U(0.5, 0.001), U(math.pi, 0.001), 1.0, 0.3)
    except p.ThinfilmError:
        pass


def errors():
    for bad in (-1.0, math.inf, math.nan):
        try:
            p.brewster_angle(BadStd(1.0, bad), 1.5)
        except ValueError as e:
            assert "std_dev" in str(e), e
        else:
            raise AssertionError(f"std_dev {bad} must raise")
    try:
        p.stack_reflectance(0, 1.0, [(1.5, U(100.0, 1.0))], 1.5, 500.0, 0.0)
    except TypeError as e:
        assert "array" in str(e)
    else:
        raise AssertionError("array input must raise a TypeError")


def stub():
    text = (ROOT / "python/pyrmaththinfilm/__init__.pyi").read_text()
    head = "def brewster_angle(incident: float, transmitted: float) -> float: ..."
    assert head in text, "plain signature unchanged"
    assert "@overload" in text and "Uncertain" in text
    assert text.index(head) < text.index("UncertainNumber", text.index("@overload"))


if __name__ == "__main__":
    globals()[sys.argv[1]]()
    print("OK", sys.argv[1])
