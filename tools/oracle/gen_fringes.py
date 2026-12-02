"""Generate film phase thickness and fringe data with independent mpmath and numpy routes."""

import argparse
import datetime as dt
import importlib.util
import math
import sys
from pathlib import Path

import mpmath as mp
import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
COLUMNS = "function\tvariant\targs\terror\to\to_dec\tscale\tk\tx\n"
INDICES = (1.46, 2.0, 2.4)
SUBSTRATES = (1.5, 3.88)
THICKNESSES = (100.0, 500.0, 2000.0)
ANGLES = (0.0, 0.5, 1.0)
ORDERS = range(1, 7)
PHASE_LAMBDA = 550.0


def load(name: str) -> object:
    """Load a sibling module by path (the script runs in isolated mode)."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        raise ImportError(name)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


FORMULAS = load("formulas")


def q_of(n: float, angle: float, ambient: float = 1.0) -> mp.mpf:
    """Return sqrt(n^2 - xi^2) at working precision."""
    xi = mp.mpf(ambient) * mp.sin(mp.mpf(angle))
    return mp.sqrt(mp.mpf(n) ** 2 - xi * xi)


def reflectance(n: float, sub: float, d: float, angle: float, lam: mp.mpf) -> mp.mpf:
    """Return the s reflectance of one film by the Airy formula of formulas.py."""
    args = [mp.mpf(1), mp.mpf(n), mp.mpf(0), mp.mpf(d), mp.mpf(sub), mp.mpf(0), lam, mp.mpf(angle)]
    return abs(FORMULAS.airy_rt("s", args)[0]) ** 2


def golden_maximum(func: object, low: mp.mpf, high: mp.mpf) -> mp.mpf:
    """Return the argument of the maximum of a unimodal function by golden section."""
    ratio = (mp.sqrt(5) - 1) / 2
    for _ in range(110):
        c = high - ratio * (high - low)
        e = low + ratio * (high - low)
        if func(c) > func(e):
            high = e
        else:
            low = c
    return (low + high) / 2


def fringe_thickness_x(n: float, sub: float, d: float, angle: float) -> tuple[float, int]:
    """Return d from two adjacent reflectance maxima found by search, and the first order."""
    mp.mp.dps = 30
    q = q_of(n, angle)

    def lam(order: int) -> mp.mpf:
        return 4 * mp.mpf(d) * q / order

    def func(x: mp.mpf) -> mp.mpf:
        return reflectance(n, sub, d, angle, x)

    first = 2
    if func(lam(2)) < func(lam(3)):
        first = 3
    found = []
    for order in (first, first + 2):
        grid = [lam(order + 1) + (lam(order - 1) - lam(order + 1)) * i / 40 for i in range(41)]
        best = max(range(41), key=lambda i: func(grid[i]))
        found.append(golden_maximum(func, grid[max(best - 1, 0)], grid[min(best + 1, 40)]))
    result = found[0] * found[1] / (2 * q * abs(found[0] - found[1]))
    mp.mp.dps = 60
    return float(result), first


def fmt(value: mp.mpf) -> tuple[str, str, str]:
    """Return the double, the decimal and the scale of a value."""
    numeric = float(value)
    return format(numeric, ".17g"), mp.nstr(value, 35), format(max(abs(numeric), 1e-300), ".17g")


def row(function: str, variant: str, args: list[float], value: mp.mpf, x: float | None) -> str:
    """Return one valid-input row."""
    o, o_dec, scale = fmt(value)
    fields = (function, variant, ";".join(map(str, args)), "-", o, o_dec, scale, "64",
              "-" if x is None else format(x, ".17g"))
    return "\t".join(fields) + "\n"


def error_row(function: str, args: list[float], kind: str) -> str:
    """Return one error row."""
    return f"{function}\t-\t{';'.join(map(str, args))}\t{kind}\t-\t-\t-\t-\t-\n"


def make_rows(*, single: bool) -> list[str]:
    """Build the rows of one precision."""

    def cut(values: list[float]) -> list[float]:
        return [float(np.float32(v)) for v in values] if single else values

    rows: list[str] = []
    for n in INDICES:
        for d in THICKNESSES:
            for angle in ANGLES:
                q = q_of(n, angle)
                for order in ORDERS:
                    a = cut([1.0, n, d, angle, float(order)])
                    q = q_of(a[1], a[3], a[0])
                    value = 4 * mp.mpf(a[2]) * q / mp.mpf(a[4])
                    xv = 4 * a[2] * math.sqrt(a[1] ** 2 - (a[0] * math.sin(a[3])) ** 2) / a[4]
                    rows.append(row("film_extremum_wavelength", "-", a, value, xv))
                for part, variant in ((0, "re"), (1, "im")):
                    k = 0.1 if n == 2.0 else 0.0
                    a = cut([1.0, n, k, d, PHASE_LAMBDA, angle])
                    xi = mp.mpf(a[0]) * mp.sin(mp.mpf(a[5]))
                    qc = mp.sqrt(mp.mpc(a[1], a[2]) ** 2 - xi * xi)
                    beta = 2 * mp.pi * mp.mpf(a[3]) * qc / mp.mpf(a[4])
                    xz = 2 * np.pi * a[3] * np.sqrt(complex(a[1], a[2]) ** 2
                                                    - (a[0] * np.sin(a[5])) ** 2) / a[4]
                    rows.append(row("film_phase_thickness", variant, a,
                                    beta.real if part == 0 else beta.imag,
                                    float(xz.real if part == 0 else xz.imag)))
                for sub in SUBSTRATES:
                    xd, first = fringe_thickness_x(n, sub, d, angle)
                    for start, x in ((first, xd), (first + 1, None)):
                        pair = [4 * d * float(q) / (start + 2 * j) for j in (0, 1)]
                        a = cut([1.0, n, angle, pair[0], pair[1]])
                        qq = q_of(a[1], a[2], a[0])
                        value = mp.mpf(a[3]) * a[4] / (2 * qq * abs(mp.mpf(a[3]) - a[4]))
                        rows.append(row("film_thickness_from_fringes", "-", a, value,
                                        None if single else x))
    rows.extend([
        error_row("film_extremum_wavelength", [1.0, 1.46, 100.0, 0.5, 1.5], "InvalidInput"),
        error_row("film_extremum_wavelength", [1.0, 1.46, 100.0, 0.5, 0.0], "InvalidInput"),
        error_row("film_extremum_wavelength", [1.0, 1.46, -100.0, 0.5, 1.0], "InvalidInput"),
        error_row("film_extremum_wavelength", [1.5, 1.0, 100.0, 1.0, 1.0], "NoValue"),
        error_row("film_thickness_from_fringes", [1.0, 1.46, 0.5, 500.0, 500.0], "InvalidInput"),
        error_row("film_thickness_from_fringes", [1.0, 1.46, 0.5, -500.0, 600.0], "InvalidInput"),
        error_row("film_thickness_from_fringes", [1.5, 1.0, 1.0, 500.0, 600.0], "NoValue"),
        error_row("film_phase_thickness", [1.0, 1.46, 0.0, 100.0, 0.0, 0.5], "InvalidInput"),
    ])
    return rows


def main() -> None:
    """Write paired generated datasets."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=dt.datetime.now(dt.UTC).date().isoformat())
    date = parser.parse_args().date
    mp.mp.dps = 60
    for suffix, single in (("", False), ("_f32", True)):
        epsilon = "2^-23" if single else "2^-52"
        header = (
            f"# generator: tools/oracle/gen_fringes.py 1.0; python {sys.version.split()[0]}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; date {date}; 60 digits\n"
            f"# eps = {epsilon}; route O bound: k * eps * scale; "
            "route X: numpy closed forms; fringe rows: search of two reflectance maxima\n"
            + COLUMNS
        )
        output = ROOT / "tests" / "data" / f"fringes{suffix}.tsv"
        output.write_text(header + "".join(make_rows(single=single)))


if __name__ == "__main__":
    main()
