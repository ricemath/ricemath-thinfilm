"""Checks for uncertain numbers in the Python package (run by tests/uncertain_python.rs).

Usage: python3 -I python/tests/uncertain_python_check.py <scenario>
The scenario names match tests/features/uncertain_python_*.feature. Needs no network.
"""

from __future__ import annotations

import ctypes
import dataclasses
import importlib
import math
import os
import struct
import sys
import warnings
from pathlib import Path
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING:
    from collections.abc import Iterator

ROOT = Path(__file__).resolve().parents[2]
os.environ.setdefault(
    "RICEMATH_THINFILM_LIB", str(ROOT / "target/release/libricemath_thinfilm_capi.so")
)
sys.path[:0] = [str(ROOT / "python"), str(ROOT / "python" / "tests")]

p = importlib.import_module("pyrmaththinfilm")
_native = importlib.import_module("pyrmaththinfilm._native")
U = importlib.import_module("uncertain_double").U

SKIP = {
    "bragg_reflectance",
    "film_extremum_wavelength",
}  # exact integer inputs not in the tsv


class UC:
    """Uncertain complex: parts with nominal and std_dev."""

    def __init__(self, re: object, im: object) -> None:
        """Keep the two parts."""
        self.real, self.imag = re, im


class BadStd:
    """Has nominal and a bad std_dev."""

    def __init__(self, nominal: float, std_dev: float) -> None:
        """Keep both."""
        self.nominal, self.std_dev = nominal, std_dev


def bits(x: float) -> bytes:
    """Bits of a double."""
    return struct.pack("<d", float(x))


def flat(result: object) -> list[Any]:
    """List the output fields of a result."""
    if hasattr(result, "unavailable"):
        return [getattr(result, f.name) for f in dataclasses.fields(result)[:-1]]  # type: ignore[arg-type]
    return list(result) if hasattr(result, "__iter__") else [result]  # type: ignore[call-overload]


def build(
    name: str, pol: int, values: list[float], std: list[float], *, uncertain: bool
) -> list[Any]:
    """Arguments in the order of the plain function, from the flat reference values."""
    kinds = _native.PROTOTYPES[name][0].split()
    flat_in = iter(zip(values, std, strict=True))

    def pair() -> tuple[float, float]:
        return next(flat_in)

    def num() -> object:
        v, s = pair()
        return U(v, s) if uncertain else v

    def cplx() -> UC | complex:
        re, im = pair(), pair()
        if uncertain:
            return UC(U(*re), U(*im))
        return complex(re[0], im[0])

    args: list[Any] = []
    for kind in kinds:
        if kind == "P":
            args.append(pol)
        elif kind == "T":
            args.append(num())
        elif kind in "CL":
            z = cplx()
            args.append(z if kind == "C" else (z, num()))
        else:
            msg = f"unsupported kind {kind} in {name}"
            raise SystemExit(msg)
    return args


def rows() -> Iterator[tuple[str, int, str, list[float], list[float], float, float]]:
    """Rows of the reference file: function, component, polarization, inputs, rho, std_dev."""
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


def plain() -> None:
    """Scenario 'plain call unchanged'."""
    sys.modules.pop("pyrmathuncertain", None)
    for name, _, pol, values_, std, _, _ in rows():
        if name in SKIP:
            continue
        r = getattr(p, name)(*build(name, 0 if pol == "S" else 1, values_, std, uncertain=False))
        assert isinstance(r, (float, tuple, p.Complex, p.PhaseShifts)), (name, type(r))
    assert "pyrmathuncertain" not in sys.modules


def values() -> None:
    """Scenario 'value and std_dev match the reference'."""
    seen = 0
    warnings.simplefilter("ignore", p.NearLimitWarning)
    for name, comp, pol, vals, std, rho, out_std in rows():
        if name in SKIP or rho != 0.0:
            continue
        polarization = 0 if pol == "S" else 1
        function = getattr(p, name)
        plain_r = flat(function(*build(name, polarization, vals, std, uncertain=False)))
        r = flat(function(*build(name, polarization, vals, std, uncertain=True)))
        assert bits(plain_r[comp]) == bits(r[comp].nominal), (name, comp)
        assert math.isclose(r[comp].std_dev, out_std, rel_tol=1e-9, abs_tol=1e-15), (name, comp)
        seen += 1
    assert seen > 40, seen


def correlation() -> None:
    """Scenario 'x minus x'."""
    x = U(1.0, 0.001)
    a, b = p.brewster_angle(x, 1.5), p.brewster_angle(x, 1.6)
    expected = abs(-1.5 / (1 + 1.5**2) + 1.6 / (1 + 1.6**2)) * 0.001
    assert math.isclose((a - b).std_dev, expected, rel_tol=1e-6)
    assert (a - b).std_dev < math.hypot(a.std_dev, b.std_dev)
    assert (a - a).std_dev == 0.0
    # Two inputs from one source: the type covariance goes to C as a correlation matrix.
    both = p.brewster_angle(x, x + 0.5)
    assert 0.0 <= both.std_dev < 1e-3
    assert p.brewster_angle(x, U(1.5, 0.001)).std_dev > 0.0


def limits() -> None:
    """Scenario 'near limit warns, outside raises'."""
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        r = p.critical_angle(U(1.5, 0.001), U(1.0, 0.3))
    hits = [w for w in caught if issubclass(w.category, p.NearLimitWarning)]
    assert hits
    assert issubclass(p.NearLimitWarning, UserWarning)
    assert any(n in str(hits[0].message) for n in ("incident", "transmitted")), hits[0].message
    assert math.isfinite(r.nominal)
    assert r.std_dev > 0.0
    raised = None
    try:
        p.critical_angle(U(1.0, 0.001), U(1.5, 0.001))
    except p.ThinfilmError as error:
        raised = error
    assert raised is not None, "nominal outside the range must raise the plain error"


def seam() -> None:
    """Scenarios 'corner' and 'jump'."""
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        r = p.bragg_bandwidth(U(2.3, 0.01), U(2.3, 0.01))
    assert any(issubclass(w.category, p.NearLimitWarning) for w in caught)
    real = ctypes.c_double
    out = [(real * 1)(), (real * 1)(), (ctypes.c_int32 * 1)(), (real * 2)()]
    v, s = (real * 2)(2.3, 2.3), (real * 2)(0.01, 0.01)
    code = _native.lib.rm_thinfilm_bragg_bandwidth_propagate(v, s, None, *out, None)
    assert code == 0
    assert math.isclose(r.std_dev, out[1][0], rel_tol=1e-9)
    # A jump: delta wraps at r_p = -1, r_s = 1; psi is still available.
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        j = p.ellipsometric_angles(
            UC(U(-1.0, 0.001), U(0.0, 0.001)), UC(U(1.0, 0.001), U(0.0, 0.001))
        )
    assert j.delta is None
    assert "delta" in j.unavailable
    assert j.psi.std_dev > 0.0
    assert "unavailable" in repr(j)
    assert "delta" in repr(j)
    # No output left: the call raises an error.
    raised = None
    try:
        p.pseudo_dielectric(
            UC(U(-1.0, 0.001), U(0.0, 0.001)), UC(U(1.0, 0.001), U(0.0, 0.001)), 1.0, 0.3
        )
    except p.ThinfilmError as error:
        raised = error
    assert raised is not None


def errors() -> None:
    """Scenarios 'bad std_dev' and 'batch input'."""
    for bad in (-1.0, math.inf, math.nan):
        raised = None
        try:
            p.brewster_angle(BadStd(1.0, bad), 1.5)
        except ValueError as error:
            raised = error
        assert raised is not None, bad
        assert "std_dev" in str(raised), raised
    raised_type = None
    try:
        p.stack_reflectance(0, 1.0, [(1.5, U(100.0, 1.0))], 1.5, 500.0, 0.0)
    except TypeError as error:
        raised_type = error
    assert raised_type is not None
    assert "array" in str(raised_type)


def stub() -> None:
    """Scenario 'plain first, overload second'."""
    text = (ROOT / "python/pyrmaththinfilm/__init__.pyi").read_text()
    head = "def brewster_angle(incident: float, transmitted: float) -> float: ..."
    assert head in text, "plain signature unchanged"
    assert "@overload" in text
    assert text.index(head) < text.index("UncertainNumber", text.index("@overload"))


if __name__ == "__main__":
    {
        "plain": plain,
        "values": values,
        "correlation": correlation,
        "limits": limits,
        "seam": seam,
        "errors": errors,
        "stub": stub,
    }[sys.argv[1]]()
    print("OK", sys.argv[1])
