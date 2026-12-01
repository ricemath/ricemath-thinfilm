"""Write tests/data/ar_design.tsv and ar_design_f32.tsv (antireflection design).

Run from the repository root with the oracle Python (mpmath and numpy):

    nice -n 10 <python> -I tools/oracle/gen_ar_design.py --date YYYY-MM-DD

Route O: closed forms in mpmath at 60 digits. Route S: findroot of the reflection of the Abeles
matrix. Scale and k as PLAN.md C8, from the numpy mirror of this file. Route X: numpy float64.
"""

import argparse
import math
import pathlib
import platform
from collections.abc import Callable

import mpmath as mp
import numpy as np

DATA = pathlib.Path(__file__).resolve().parent.parent.parent / "tests" / "data"
mp.mp.dps = 60
NAN, INF = float("nan"), float("inf")
BAD = [0.0, -1.0, NAN, INF]
IDEAL, QWAR, VCOAT = "ideal_ar_index", "quarter_wave_ar_reflectance", "v_coat_thicknesses"
NAMES = {IDEAL: ["ambient", "substrate"], QWAR: ["ambient", "film", "substrate"],
         VCOAT: ["ambient", "outer", "inner", "substrate", "wavelength"]}


class NoValueError(Exception):
    """The function has no value at these arguments."""


def phases(a: list) -> list:
    """Return the two phases of the V-coat (route O), or raise NoValueError."""
    n0, n1, n2, ns = a[:4]
    da, db = ns - n0, n2**2 - n0 * ns
    dc, de = n0 * ns - n1**2, n1**2 * ns - n0 * n2**2
    if da == 0 or db * dc <= 0 or da * de < 0:
        raise NoValueError
    return [mp.atan2(n1 * mp.sqrt(abs(da * db)), mp.sqrt(abs(de * dc))),
            mp.atan2(n2 * mp.sqrt(abs(da * dc)), mp.sqrt(abs(de * db)))]


def oracle(fn: str, variant: str, a: list) -> mp.mpf:
    """Route O."""
    if fn == IDEAL:
        return mp.sqrt(a[0] * a[1])
    if fn == QWAR:
        y = a[1] ** 2 / a[2]
        return ((a[0] - y) / (a[0] + y)) ** 2
    i = 1 if variant == "inner" else 0
    return phases(a)[i] * a[4] / (2 * mp.pi * a[1 + i])


def reflection(n0: mp.mpf, layers: list, ns: mp.mpf) -> mp.mpc:
    """Return the amplitude reflection of (index, phase) layers by the Abeles matrix."""
    m = mp.eye(2)
    for n, phi in layers:
        m = m * mp.matrix([[mp.cos(phi), -1j * mp.sin(phi) / n],
                           [-1j * n * mp.sin(phi), mp.cos(phi)]])
    b, c = m[0, 0] + m[0, 1] * ns, m[1, 0] + m[1, 1] * ns
    return (n0 * b - c) / (n0 * b + c)


def route_s(fn: str, variant: str, a: list) -> mp.mpf:
    """Route S."""
    if fn == IDEAL:
        # The film index at which the quarter-wave film does not reflect.
        return mp.findroot(
            lambda n: mp.re(reflection(a[0], [(n, mp.pi / 2)], a[1])), mp.sqrt(a[0] * a[1]) * 1.01)
    if fn == QWAR:
        return abs(reflection(a[0], [(a[1], mp.pi / 2)], a[2])) ** 2
    n0, n1, n2, ns, lam = a

    def parts(p: mp.mpf, q: mp.mpf) -> list:
        r = reflection(n0, [(n1, p), (n2, q)], ns)
        return [mp.re(r), mp.im(r)]

    start = [p * (1 + mp.mpf("1e-4")) for p in phases(a)]
    root = mp.findroot([lambda p, q: parts(p, q)[0], lambda p, q: parts(p, q)[1]], start)
    i = 1 if variant == "inner" else 0
    return root[i] * lam / (2 * mp.pi * (n1, n2)[i])


def mirror(fn: str, d: type, variant: str, a: list) -> float:
    """Return the float mirror of the stated method, in the type d."""
    v = [d(x) for x in a]
    if fn == IDEAL:
        return float(np.sqrt(v[0]) * np.sqrt(v[1]))
    if fn == QWAR:
        m = np.sqrt(v[0]) * np.sqrt(v[2])
        h = np.hypot(m, v[1])
        r = ((m - v[1]) / h) * ((m + v[1]) / h)
        return float(r * r)
    n0, n1, n2, ns, lam = v
    root0, root_s = np.sqrt(n0), np.sqrt(ns)
    m = root0 * root_s
    da, db, dc = ns - n0, n2 - m, m - n1
    de = n1 * root_s - n2 * root0
    sa, sb = np.sqrt(np.abs(da)), np.sqrt(np.abs(db)) * np.sqrt(n2 + m)
    sc = np.sqrt(np.abs(dc)) * np.sqrt(m + n1)
    se = np.sqrt(np.abs(de)) * np.sqrt(n1 * root_s + n2 * root0)
    if variant == "inner":
        phi, n = np.arctan2(n2 * (sa * sc), se * sb), n2
    else:
        phi, n = np.arctan2(n1 * (sa * sb), se * sc), n1
    return float(phi / (d(2) * d(math.pi) * n) * lam)


def route_x(fn: str, variant: str, a: list) -> float:
    """Route X: numpy float64 of the textbook forms."""
    v = [np.float64(x) for x in a]
    if fn == IDEAL:
        return float(np.sqrt(v[0] * v[1]))
    if fn == QWAR:
        p, q = v[0] * v[2], v[1] ** 2
        return float(((p - q) / (p + q)) ** 2)
    n0, n1, n2, ns, lam = v
    i = 1 if variant == "inner" else 0
    first, second = (n2**2 - n0 * ns, n0 * ns - n1**2)[:: -1 if i else 1]
    t2 = v[1 + i] ** 2 * (ns - n0) * first / ((n1**2 * ns - n0 * n2**2) * second)
    return float(np.arctan(np.sqrt(t2)) * lam / (2 * np.pi * v[1 + i]))


def rows() -> dict[str, list]:
    """Return the argument rows of each function."""
    ideal = [[1.0, s] for s in [1.52, 1.46, 3.48, 4.0, 4.15, 1.0, 1.0 + 2.0**-20]]
    ideal += [[1.333, 1.52], [1.333, 4.0], [1.5, 1.0], [2.4, 1.38], [1e-3, 1e3], [1e20, 1e21]]
    ar = [[1.0, f, s] for s in [1.52, 3.48, 4.0] for f in [1.38, 1.46, 2.0, 2.4]]
    ar += [[1.333, 1.38, 1.52], [1.0, 1.0, 1.52], [1.0, 1.52, 1.52], [1.0, 2.0, 4.0],
           [1.0, 1.2328828, 1.52], [1.0, 1.0 + 2.0**-20, 1.0], [1.5, 100.0, 4.0]]
    # glass, Si (3.48), Ge (4.0), ratios near 1, then arguments without a solution.
    stacks = [[1.0, 1.38, 1.2, 1.52], [1.0, 1.7, 1.1, 1.52], [1.0, 2.2, 1.38, 3.48],
              [1.0, 2.4, 1.46, 3.48], [1.0, 2.2, 1.38, 4.0], [1.0, 2.4, 1.46, 4.0],
              [1.0, 2.35, 1.7, 4.0], [1.333, 2.4, 1.7, 4.0], [1.0, 1.01, 1.001, 1.02],
              [1.0, 1.3, 1.1, 1.001], [1.52, 1.38, 2.2, 1.0],
              [1.0, 1.38, 2.1, 1.52], [1.0, 2.0, 1.38, 4.0], [1.0, 1.38, 1.46, 1.52],
              [1.0, 2.4, 2.2, 4.0], [1.5, 2.0, 1.2, 1.5]]
    vc = [[*s, w] for s in stacks for w in [550.0, 10600.0]]
    out = {IDEAL: ideal, QWAR: ar, VCOAT: vc}
    bases = {IDEAL: [1.0, 1.52], QWAR: [1.0, 1.38, 1.52], VCOAT: [1.0, 2.2, 1.38, 4.0, 550.0]}
    for fn, base in bases.items():
        for i in range(len(base)):
            out[fn] += [[*base[:i], bad, *base[i + 1:]] for bad in BAD]
    return out


def scale(fn: str, variant: str, a: list, o: mp.mpf) -> mp.mpf:
    """Return |o| + sum of |a do/da| (PLAN.md C8)."""
    total = abs(o)
    for i, ai in enumerate(a):
        def f(t: mp.mpf, i: int = i) -> mp.mpf:
            return oracle(fn, variant, [*a[:i], t, *a[i + 1:]])

        total += abs(ai * mp.diff(f, ai))
    return total


def make_row(fn: str, variant: str, ar: list, d: type) -> tuple:
    """Return (cells of o, o_dec, scale), the mirror error and x, or raise NoValueError."""
    am = [mp.mpf(v) for v in ar]
    o = oracle(fn, variant, am)
    sc = scale(fn, variant, am, o)
    s = route_s(fn, variant, am)
    if abs(o - s) > mp.mpf(10) ** -35 * max(abs(o), sc) + mp.mpf(10) ** -80:
        msg = f"{fn} {variant} {ar}: routes O and S differ: {o} {s}"
        raise SystemExit(msg)
    unit = float(np.finfo(d).eps) * float(sc)
    diff = abs(float(mp.mpf(mirror(fn, d, variant, ar)) - o))
    err = diff / unit if unit > 0 else 0.0
    if not math.isfinite(err) or (unit == 0 and diff != 0):
        msg = f"{fn} {variant} {ar}: bad mirror value"
        raise SystemExit(msg)
    x: float | None = route_x(fn, variant, ar)
    if not (math.isfinite(x) and abs(x - float(o)) <= 1e-6 * max(float(sc), 1.0)):
        x = None
    return (o, sc), err, x


def build(d: type) -> tuple[list, dict]:
    """Return the rows of one file and the largest mirror error per function."""
    out, worst = [], dict.fromkeys(NAMES, 0.0)
    for fn, arg_rows in rows().items():
        for raw in arg_rows:
            with np.errstate(over="ignore"):
                ar = [float(d(v)) for v in raw]
            args = ";".join(repr(v) for v in ar)
            variants = ["outer", "inner"] if fn == VCOAT else ["-"]
            bad = next((n for n, v in zip(NAMES[fn], ar, strict=True)
                        if not (math.isfinite(v) and v > 0)), None)
            if bad:
                out.append((fn, variants[0], args, f"InvalidInput:{bad}", None, None))
                continue
            for variant in variants:
                try:
                    value, err, x = make_row(fn, variant, ar, d)
                except NoValueError:
                    out.append((fn, variant, args, "NoValue", None, None))
                    break
                worst[fn] = max(worst[fn], err)
                out.append((fn, variant, args, "-", value, x))
    return out, worst


def write(d: type, name: str, date: str) -> None:
    """Write one data file."""
    out, worst = build(d)
    ks: dict[str, int] = {}
    for fn, e in worst.items():
        k: int = 16
        while k < 4 * e:
            k *= 2
        ks[fn] = k
    bits = 23 if d is np.float32 else 52
    lines = [
        (f"# generator: tools/oracle/gen_ar_design.py 1.0; python {platform.python_version()};"
         f" mpmath {mp.__version__}; numpy {np.__version__}; date {date}; 60 digits"),
        (f"# eps = 2^-{bits}; route O check: |y - o| <= k * eps * scale; scale: |o| + sum of"
         " |a * do/da|; k: the smallest power of two >= 4 * (largest mirror error), at least 16"),
        ("# x (route X): numpy float64 textbook form, '-' when dropped; check"
         " |y - x| <= k * eps * scale + |x - o|; an error row of the V-coat has variant outer"),
        "# largest mirror error: " + ", ".join(f"{n} {e:.1f}" for n, e in worst.items()),
        "function\tvariant\targs\terror\to\to_dec\tscale\tk\tx",
    ]
    cell: Callable[[float | None], str] = lambda v: "-" if v is None else repr(float(v))
    for fn, variant, args, error, value, x in out:
        o, sc = value if value else (None, None)
        lines.append("\t".join([
            fn, variant, args, error, cell(o), "-" if o is None else mp.nstr(o, 30), cell(sc),
            "-" if o is None else str(ks[fn]), cell(x)]))
    (DATA / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{name}: {len(out)} rows; k {ks}; mirror {worst}")


def main() -> None:
    """Write both data files."""
    p = argparse.ArgumentParser()
    p.add_argument("--date", required=True)
    date = p.parse_args().date
    DATA.mkdir(parents=True, exist_ok=True)
    write(np.float64, "ar_design.tsv", date)
    write(np.float32, "ar_design_f32.tsv", date)


if __name__ == "__main__":
    main()
