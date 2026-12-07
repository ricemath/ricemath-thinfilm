"""Fresh oracle points of SVERIF-2: inputs that are not in tests/fixtures/.

Run from the repository root with an oracle Python (mpmath):

    python3 -I tools/sverif/fresh_points.py --date YYYY-MM-DD [--upstream-src PATH]

Writes tests/sverif/generated/fresh_points.tsv using the spec closed forms at 60 digits,
independently of the crate. Inputs are rounded to the target precision before evaluation.
A point whose arguments equal a fixture row after
rounding to f32 or f64 is dropped. No reference value is typed here.
"""

from __future__ import annotations

import argparse
import pathlib
import platform
import struct
import sys
from collections.abc import Iterable
from typing import cast

try:
    import mpmath as mp
except ImportError:
    sys.exit("SKIPPED: mpmath is not installed")

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
FIX = ROOT / "tests" / "fixtures"
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"

# Fresh arguments per function: main range, near a range end, each side of a regime change.
# The interface functions take the tangential index n1 sin(theta) as last argument; the
# critical value for n1 = 1.5, n2 = 1.0 is 1.0 (n1 sin(theta) = n2).
N1, N2 = [1.0, 0.0], [1.52, 0.0]
ABS = [2.31, 0.043]
POINTS = {
    "fresnel_reflection": [
        [*N1, *N2, 0.4137],
        [*N1, *ABS, 0.99973],
        [1.5, 0.0, 1.0, 0.0, 0.9993],
        [1.5, 0.0, 1.0, 0.0, 1.0007],
        [*N1, *N2, 1e-4],
    ],
    "fresnel_transmission": [
        [*N1, *N2, 0.4137],
        [*N1, *ABS, 0.99973],
        [1.5, 0.0, 1.0, 0.0, 0.9993],
    ],
    "interface_reflectance": [
        [*N1, *N2, 0.4137],
        [*N1, *ABS, 0.99973],
        [1.5, 0.0, 1.0, 0.0, 0.9993],
        [1.5, 0.0, 1.0, 0.0, 1.0007],
    ],
    "interface_transmittance": [
        [*N1, *N2, 0.4137],
        [*N1, *ABS, 0.99973],
        [1.5, 0.0, 1.0, 0.0, 1.0007],
    ],
    "film_reflectance": [
        [1.0, 1.38, 0.0, 99.1, 1.52, 0.0, 547.0, 0.3141],
        [1.0, 2.3, 0.1, 61.3, 3.9, 0.02, 633.0, 1.5],
        [1.0, 1.38, 0.0, 1e-3, 1.52, 0.0, 547.0, 0.3141],
    ],
    "film_transmittance": [
        [1.0, 1.38, 0.0, 99.1, 1.52, 0.0, 547.0, 0.3141],
        [1.0, 2.3, 0.1, 61.3, 3.9, 0.02, 633.0, 1.5],
    ],
    "brewster_angle": [[1.0, 1.4713], [1.33, 2.417], [2.9, 1.0001]],
    "critical_angle": [[1.5, 1.0], [2.417, 1.3301], [1.5, 1.4999]],
    "refraction_angle": [[1.0, 1.5, 0.6101], [1.5, 1.0, 0.7291], [1.5, 1.0, 0.7303]],
    "bragg_bandwidth": [[2.35, 1.38], [1.9, 1.7], [3.5, 1.1]],
}


def coefficients(pol: str, ni: mp.mpc, nt: mp.mpc, xi: mp.mpf) -> tuple[mp.mpc, mp.mpc]:
    """Independent high-precision Fresnel coefficients from the spec equations."""
    qi, qt = (mp.sqrt(n * n - xi * xi) for n in (ni, nt))
    if pol == "s":
        return (qi - qt) / (qi + qt), 2 * qi / (qi + qt)
    den = nt * nt * qi + ni * ni * qt
    return (nt * nt * qi - ni * ni * qt) / den, 2 * ni * nt * qi / den


def real_oracle(fn: str, a: list[mp.mpf]) -> mp.mpf | None:
    """Evaluate the real angle and bandwidth definitions, including total reflection."""
    if fn == "brewster_angle":
        return mp.atan2(a[1], a[0])
    if fn == "critical_angle":
        return mp.asin(a[1] / a[0]).real
    if fn == "refraction_angle":
        sine = a[0] * mp.sin(a[2]) / a[1]
        return None if sine > 1 else mp.asin(sine).real
    return 4 / mp.pi * mp.asin(abs(a[0] - a[1]) / (a[0] + a[1]))


def oracle(fn: str, variant: str, a: list[mp.mpf]) -> mp.mpf | None:
    """Evaluate the spec closed forms at 60 digits without numpy or crate calls."""
    pol = variant.split(".", maxsplit=1)[0]
    if fn.startswith(("fresnel_", "interface_")):
        ni, nt, xi = a[0] + 1j * a[1], a[2] + 1j * a[3], a[4]
        r, t = coefficients(pol, ni, nt, xi)
    elif fn.startswith("film_"):
        ni, nf, nt = a[0] + 0j, a[1] + 1j * a[2], a[4] + 1j * a[5]
        xi = a[0] * mp.sin(a[7])
        r01, t01 = coefficients(pol, ni, nf, xi)
        r12, t12 = coefficients(pol, nf, nt, xi)
        phase = mp.exp(2j * mp.pi * a[3] * mp.sqrt(nf * nf - xi * xi) / a[6])
        den = 1 + r01 * r12 * phase * phase
        r, t = (r01 + r12 * phase * phase) / den, t01 * t12 * phase / den
    elif fn in {"brewster_angle", "critical_angle", "refraction_angle", "bragg_bandwidth"}:
        return real_oracle(fn, a)
    else:
        raise ValueError(fn)
    if fn.startswith("fresnel_"):
        z = r if fn.endswith("reflection") else t
        return z.real if variant.endswith("re") else z.imag
    if fn.endswith("reflectance"):
        return abs(r) ** 2
    qi, qt = (mp.sqrt(n * n - xi * xi) for n in (ni, nt))
    fi, ft = (
        q.real if pol == "s" else (n * mp.conj(q) / mp.conj(n)).real
        for n, q in ((ni, qi), (nt, qt))
    )
    return abs(t) ** 2 * ft / fi


def fixture_data() -> tuple[set[tuple], dict[tuple[str, str], float]]:
    """Collect rounded fixture inputs and strictest positive per-function factors."""
    keys, bounds = set(), {}
    for precision, filename in (("f64", "values.tsv"), ("f32", "values_f32.tsv")):
        for line in (FIX / filename).read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            fields = line.split("\t")
            if fields[2] != "-":
                args = tuple(float(v) for v in fields[2].split(";"))
                keys.update(((fields[0], args), (fields[0], single(args))))
            if fields[7] != "-" and float(fields[7]) > 0:
                key = (precision, fields[0])
                bounds[key] = min(bounds.get(key, float("inf")), float(fields[7]))
    return keys, bounds


def single(args: Iterable[float]) -> tuple[float, ...]:
    """Round arguments to the same f32 values used by the replay."""
    return tuple(struct.unpack("f", struct.pack("f", value))[0] for value in args)


def condition_scale(fn: str, variant: str, a: list[mp.mpf]) -> mp.mpf:
    """C8: modulus plus input-weighted derivative moduli; same scale for complex parts."""
    variants = (
        [variant.split(".", maxsplit=1)[0] + "." + part for part in ("re", "im")]
        if fn.startswith("fresnel_")
        else [variant]
    )
    values = [oracle(fn, v, a) for v in variants]
    values = [v for v in values if v is not None]
    scale = mp.sqrt(mp.fsum(v * v for v in values))
    for i, value in enumerate(a):
        derivatives = []
        for v in variants:

            def evaluate(x: mp.mpf, i: int = i, v: str = v) -> mp.mpf:
                args = a.copy()
                args[i] = x
                result = oracle(fn, v, args)
                assert result is not None
                return result

            derivatives.append(mp.diff(evaluate, value))
        scale += abs(value) * mp.sqrt(mp.fsum(d * d for d in derivatives))
    return cast("mp.mpf", scale)


def main() -> int:
    """Write the tsv; return the exit code."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--upstream-src", default=None)
    opt = ap.parse_args()
    known, bounds = fixture_data()
    rows = []
    for fn, pts in POINTS.items():
        for a in pts:
            f32 = single(a)
            if (fn, tuple(a)) in known or (fn, f32) in known:
                continue
            variants = (
                [p + "." + c for p in ("s", "p") for c in ("re", "im")]
                if fn.startswith("fresnel_")
                else ["s", "p"]
                if fn.startswith(("interface_", "film_"))
                else ["-"]
            )
            for precision in ("f64", "f32"):
                rounded = a.copy() if precision == "f64" else list(f32)
                for v in variants:
                    args = [mp.mpf(x) for x in rounded]
                    o = oracle(fn, v, args)
                    scale = (
                        "-"
                        if o is None
                        else mp.nstr(condition_scale(fn, v, args), 40)
                    )
                    value = "NoValue" if o is None else mp.nstr(o, 40)
                    factor = "-" if o is None else str(bounds[precision, fn])
                    inputs = ";".join(repr(x) for x in rounded)
                    rows.append(f"{fn}\t{v}\t{inputs}\t{value}\t{precision}\t{scale}\t{factor}\n")
    if opt.upstream_src is not None:
        ap.error("upstream comparison is unavailable; no upstream values are generated")
    head = (
        f"# generator: tools/sverif/fresh_points.py 1.1; {opt.date}; mpmath {mp.__version__}; "
        f"Python {platform.python_version()}; 60 digits; upstream unavailable\n"
    )
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(
        head
        + "function\tvariant\targs\to\tprecision\tscale\tk\n"
        + "".join(rows)
    )
    return 0


if __name__ == "__main__":
    with mp.workdps(60):
        raise SystemExit(main())
