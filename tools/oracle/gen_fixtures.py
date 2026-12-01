"""Write the fixtures of ricemath-thinfilm and their MANIFEST.

Run from the repository root with the oracle Python (mpmath and numpy), a few minutes:

    nice -n 10 <python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv and tests/fixtures/MANIFEST.
Stops (exit 1) when routes O and S differ, when the float mirror of a stated method gives no
finite value where the oracle has one, or when an exact row of the mirror differs.
"""

import argparse
import hashlib
import importlib.util
import math
import pathlib
import platform
import types
from collections.abc import Callable
from dataclasses import dataclass, field

import mpmath as mp
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
VERSION = "1.0"
DIGITS = 60
SOURCES = ["tools/oracle/formulas.py", "tools/oracle/mirror.py", "tools/oracle/gen_fixtures.py"]
COLUMNS = ["function", "variant", "args", "error", "o", "o_dec", "scale", "k", "x"]
NAN, INF = float("nan"), float("inf")
# T::PI * T::HALF of the type of the file being written (the rule of an angle of incidence).
TYPE_PI = {"half": math.pi / 2}


def _load(name: str) -> types.ModuleType:
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}.py"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


mp.mp.dps = DIGITS
F = _load("formulas")
M = _load("mirror")
S_TOL = mp.mpf(10) ** -35
# The 60-digit noise of the intermediate values (about 1) of a coefficient that cancels to 0.
S_FLOOR = mp.mpf(10) ** -80

Args = list[float]
Oracle = Callable[[str, list[mp.mpf]], mp.mpf]
Check = Callable[[str, Args], str | None]


# ---- input rules -----------------------------------------------------------------------------


def finite(v: float) -> bool:
    """Return True for a finite value."""
    return math.isfinite(v)


def positive(v: float) -> bool:
    """Return True for a finite value above 0."""
    return finite(v) and v > 0


def non_negative(v: float) -> bool:
    """Return True for a finite value at least 0."""
    return finite(v) and v >= 0


def unit(v: float) -> bool:
    """Return True for a finite value in [0, 1]."""
    return finite(v) and 0 <= v <= 1


def angle(v: float) -> bool:
    """Return True for a finite angle with 0 <= v < pi / 2 of the type."""
    return finite(v) and 0 <= v < TYPE_PI["half"]


def open_angle(v: float) -> bool:
    """Return True for a finite angle with 0 < v < pi / 2 of the type."""
    return finite(v) and 0 < v < TYPE_PI["half"]


def index(re: float, im: float) -> bool:
    """Return True for a complex refractive index: re finite > 0, im finite >= 0."""
    return positive(re) and non_negative(im)


def first_bad(pairs: list[tuple[str, bool]]) -> str | None:
    """Return the name of the first argument whose rule fails."""
    return next((name for name, ok in pairs if not ok), None)


def rules(*named: tuple[str, Callable[[float], bool]]) -> Check:
    """Return the check of one argument per rule, in the order of the signature."""
    return lambda _v, a: first_bad([(n, rule(x)) for (n, rule), x in zip(named, a, strict=True)])


def _check_normal(_v: str, a: Args) -> str | None:
    return first_bad([("index", index(a[0], a[1])), ("tangential_index", non_negative(a[2]))])


def _check_iface(_v: str, a: Args) -> str | None:
    return first_bad([("incident", index(a[0], a[1])), ("transmitted", index(a[2], a[3])),
                      ("tangential_index", non_negative(a[4]))])


def _layers_ok(a: Args) -> bool:
    return all(index(a[i], a[i + 1]) and non_negative(a[i + 2]) for i in range(0, len(a), 3))


def _check_stack(name: str) -> Check:
    def f(_v: str, a: Args) -> str | None:
        return first_bad([("ambient", positive(a[0])), (name, _layers_ok(a[1:-4])),
                          ("substrate", index(a[-4], a[-3])), ("wavelength", positive(a[-2])),
                          ("angle", angle(a[-1]))])

    return f


def _check_internal(_v: str, a: Args) -> str | None:
    return first_bad([("layer", _layers_ok(a[0:3])), ("tangential_index", non_negative(a[3])),
                      ("wavelength", positive(a[4]))])


def _check_slab(_v: str, a: Args) -> str | None:
    return first_bad([("ambient", positive(a[0])), ("slab", _layers_ok(a[1:4])),
                      ("exit", positive(a[4])), ("wavelength", positive(a[5])),
                      ("angle", angle(a[6]))])


def _check_coefficients(_v: str, a: Args) -> str | None:
    return first_bad([("r_p", finite(a[0]) and finite(a[1])),
                      ("r_s", finite(a[2]) and finite(a[3]))])


def _check_pseudo(v: str, a: Args) -> str | None:
    return _check_coefficients(v, a) or first_bad([("ambient", positive(a[4])),
                                                    ("angle", open_angle(a[5]))])


def _check_tristimulus(_v: str, a: Args) -> str | None:
    n = len(a) // 4
    names = ["spectrum", "x_weights", "y_weights", "z_weights"]
    if n == 0:
        return "spectrum"
    return first_bad([(nm, all(finite(x) for x in a[i * n:(i + 1) * n]))
                      for i, nm in enumerate(names)])


def _check_lab(_v: str, a: Args) -> str | None:
    return first_bad([("xyz", all(non_negative(x) for x in a[:3])),
                      ("white", all(positive(x) for x in a[3:]))])


# ---- the functions ---------------------------------------------------------------------------

POS, NONNEG, FIN, UNIT = positive, non_negative, finite, unit
PC = ["s.re", "s.im", "p.re", "p.im"]
PR = ["s", "p"]


@dataclass
class Spec:
    """One function of the plan: oracle routes, input rule, variants, scale kind and options."""

    o: Oracle
    s: Oracle | None
    check: Check
    variants: list[str]
    scale: str = "mixed"
    exact: tuple[int, ...] = ()
    xtol: float = 1e-6


def build_specs() -> dict[str, Spec]:
    """Return the specs of every function of the plan, in the order of the modules."""
    stack_rule = _check_stack("layers")
    film_rule = _check_stack("film")
    sp: dict[str, Spec] = {
        "normal_index": Spec(F.normal_index_o, F.normal_index_s, _check_normal, ["re", "im"],
                             "complex"),
        "fresnel_reflection": Spec(F.fresnel_reflection_o, F.fresnel_reflection_s,
                                   _check_iface, PC, "complex"),
        "fresnel_transmission": Spec(F.fresnel_transmission_o, F.fresnel_transmission_s,
                                     _check_iface, PC, "complex"),
        "interface_reflectance": Spec(F.interface_reflectance_o, F.interface_reflectance_s,
                                      _check_iface, PR),
        "interface_transmittance": Spec(F.interface_transmittance_o,
                                        F.interface_transmittance_s, _check_iface, PR),
        "film_reflection": Spec(F.coeff(F.AIRY, 0), F.coeff(F.MATRIX_S, 0), film_rule, PC,
                                "complex"),
        "film_transmission": Spec(F.coeff(F.AIRY, 1), F.coeff(F.MATRIX_S, 1), film_rule, PC,
                                  "complex"),
        "film_reflectance": Spec(F.reflectance(F.AIRY), F.reflectance(F.MATRIX_S), film_rule,
                                 PR),
        "film_transmittance": Spec(F.transmittance(F.AIRY), F.transmittance(F.MATRIX_S),
                                   film_rule, PR),
        "stack_reflection": Spec(F.coeff(F.MATRIX, 0), F.coeff(F.RECURSION, 0), stack_rule, PC,
                                 "complex"),
        "stack_transmission": Spec(F.coeff(F.MATRIX, 1), F.coeff(F.RECURSION, 1), stack_rule,
                                   PC, "complex"),
        "stack_reflectance": Spec(F.reflectance(F.MATRIX), F.reflectance(F.RECURSION),
                                  stack_rule, PR),
        "stack_transmittance": Spec(F.transmittance(F.MATRIX), F.transmittance(F.RECURSION),
                                    stack_rule, PR),
        "stack_absorptance": Spec(F.absorptance(F.MATRIX), F.absorptance(F.RECURSION),
                                  stack_rule, PR, "difference"),
        "internal_transmittance": Spec(F.internal_o, F.internal_s, _check_internal, ["-"]),
        "cascade_reflectance": Spec(F.cascade_r_o, F.cascade_r_s, rules(
            ("front_reflectance", UNIT), ("front_transmittance", UNIT),
            ("front_reflectance_back", UNIT), ("front_transmittance_back", UNIT),
            ("back_reflectance", UNIT), ("internal", UNIT)), ["-"]),
        "cascade_transmittance": Spec(F.cascade_t_o, F.cascade_t_s, rules(
            ("front_transmittance", UNIT), ("front_reflectance_back", UNIT),
            ("back_reflectance", UNIT), ("back_transmittance", UNIT), ("internal", UNIT)),
            ["-"]),
        "slab_reflectance": Spec(F.slab_r_o, F.slab_r_s, _check_slab, PR),
        "slab_transmittance": Spec(F.slab_t_o, F.slab_t_s, _check_slab, PR),
        "ellipsometric_angles": Spec(F.ellipsometric_o, F.ellipsometric_s, _check_coefficients,
                                     ["psi", "delta"]),
        "pseudo_dielectric": Spec(F.pseudo_o, F.pseudo_s, _check_pseudo, ["re", "im"],
                                  "complex"),
        "brewster_angle": Spec(F.brewster_o, F.brewster_s, rules(("incident", POS),
                                                                  ("transmitted", POS)), ["-"]),
        "critical_angle": Spec(F.critical_o, F.critical_s, rules(("incident", POS),
                                                                  ("transmitted", POS)), ["-"]),
        "refraction_angle": Spec(F.refraction_o, F.refraction_s, rules(
            ("incident", POS), ("transmitted", POS), ("angle", angle)), ["-"]),
        "tristimulus": Spec(F.tristimulus_o, F.tristimulus_s, _check_tristimulus,
                            ["x", "y", "z"]),
        "chromaticity": Spec(F.chromaticity_o, F.chromaticity_s,
                             rules(("xyz", FIN), ("xyz", FIN), ("xyz", FIN)), ["x", "y"]),
        "cielab": Spec(F.cielab_o, F.cielab_s, _check_lab, ["l", "a", "b"]),
        "quarter_wave_thickness": Spec(F.quarter_o, F.quarter_s, rules(
            ("index", POS), ("wavelength", POS), ("tangential_index", NONNEG)), ["-"]),
        "bragg_reflectance": Spec(F.bragg_o, F.bragg_s, rules(
            ("high", POS), ("low", POS), ("pairs", NONNEG), ("ambient", POS),
            ("substrate", POS)), ["-"], exact=(2,)),
        "bragg_bandwidth": Spec(F.bandwidth_o, F.bandwidth_s, rules(("high", POS),
                                                                     ("low", POS)), ["-"]),
    }
    return sp


# ---- the grids -------------------------------------------------------------------------------

BAD_POS = [0.0, -1.0, NAN, INF]
BAD_NONNEG = [-1.0, NAN, INF]
BAD_FIN = [NAN, INF]
BAD_UNIT = [-0.1, 1.5, NAN]
GLASS, AIR, WATER = (1.5, 0.0), (1.0, 0.0), (1.333, 0.0)
SILICON, GOLD, SILVER = (4.15, 0.044), (0.97, 1.87), (0.05, 3.1)
TIO2, SIO2, MGF2 = (2.4, 0.0), (1.46, 0.0), (1.38, 0.0)
NEAR = (1.5 * (1 + 2.0**-30), 0.0)
IFACE_PAIRS = [(AIR, GLASS), (GLASS, AIR), (AIR, SILICON), (AIR, GOLD), (AIR, SILVER),
               (GLASS, WATER), (WATER, GLASS), (GLASS, NEAR), (SILICON, AIR), (TIO2, MGF2),
               ((1.0, 1e-9), (3.5, 1e-6)), ((2.0, 0.5), (1.2, 0.0))]


def _bad(base: Args, values: dict[int, list[float]]) -> list[Args]:
    out = []
    for i, vals in values.items():
        for v in vals:
            a = list(base)
            a[i] = v
            out.append(a)
    return out


Rows = list[tuple[str, Args]]


def _with(variants: list[str], rows: list[Args]) -> Rows:
    return [(v, a) for a in rows for v in variants]


def _errors(variants: list[str], rows: list[Args]) -> Rows:
    return [(variants[0], a) for a in rows]


def interface_rows() -> dict[str, Rows]:
    """Return the rows of the interface module."""
    nq = [[re, im, xi] for re, im in [AIR, GLASS, SILICON, GOLD, SILVER, (1.0, 1e-12)]
          for xi in [0.0, 0.3, 0.999, 1.4999999, 2.5, 30.0]]
    nq += [[1.5, 0.0, 1.5 * (1 - 2.0**-40)], [1.5, 0.0, 1.5 * (1 + 2.0**-40)],
           [1e-3, 1e-3, 0.5], [3.0, 4.0, 1e-8]]
    nq_bad = _bad([1.5, 0.0, 0.5], {0: BAD_POS, 1: BAD_NONNEG, 2: BAD_NONNEG})
    rows = {"normal_index": _with(["re", "im"], nq) + _errors(["re"], nq_bad)}
    ia = [[*ni, *nt, ni[0] * s] for ni, nt in IFACE_PAIRS for s in [0.0, 0.3, 0.7, 0.95, 0.999999]]
    ia += [[1.5, 0.0, 1.0, 0.0, 1.2], [1.5, 0.0, 1.0, 0.0, 1.0 * (1 - 2.0**-30)],
           [1.0, 0.0, 1.5, 0.0, 1.5 * 0.5]]
    ia_bad = _bad([1.0, 0.0, 1.5, 0.0, 0.5], {0: BAD_POS, 1: BAD_NONNEG, 2: BAD_POS,
                                               3: BAD_NONNEG, 4: BAD_NONNEG})
    for name, variants in [("fresnel_reflection", PC), ("fresnel_transmission", PC),
                           ("interface_reflectance", PR), ("interface_transmittance", PR)]:
        rows[name] = _with(variants, ia) + _errors(variants, ia_bad)
    return rows


ANGLES = [0.0, 0.5, 1.2, 1.5]
FILMS = [(MGF2, 99.6), (TIO2, 57.3), (SIO2, 0.0), (SILICON, 1e-6), (GOLD, 20.0), (GOLD, 3000.0),
         ((2.0, 0.01), 1e4), (SILVER, 1e5), (GLASS, 2.5e5)]
SUBS = [GLASS, SILICON, AIR]


def film_rows() -> dict[str, Rows]:
    """Return the rows of the film module (one film: ambient, film, substrate, lambda, angle)."""
    fl = [[1.0, *n, d, *s, 550.0, th] for n, d in FILMS for s in SUBS for th in ANGLES]
    fl += [[1.333, *MGF2, 120.0, *GLASS, 400.0, 0.3], [1.5, *SIO2, 200.0, *AIR, 633.0, 0.9],
           [1.0, *TIO2, 1e-3, *GLASS, 1e-3, 0.2]]
    base = [1.0, *MGF2, 99.6, *GLASS, 550.0, 0.3]
    bad = _bad(base, {0: BAD_POS, 1: BAD_POS, 2: BAD_NONNEG, 3: BAD_NONNEG, 4: BAD_POS,
                      5: BAD_NONNEG, 6: BAD_POS, 7: [-0.1, 1.6, NAN, INF]})
    return {name: _with(v, fl) + _errors(v, bad) for name, v in [
        ("film_reflection", PC), ("film_transmission", PC), ("film_reflectance", PR),
        ("film_transmittance", PR)]}


def _quarter_stack(h: tuple[float, float], low: tuple[float, float], pairs: int,
                   lam: float) -> Args:
    out: Args = []
    for _ in range(pairs):
        out += [*h, lam / (4 * h[0]), *low, lam / (4 * low[0])]
    return out


STACKS = [
    [],
    [*MGF2, 99.6],
    [*TIO2, 57.3, *MGF2, 99.6],
    _quarter_stack(TIO2, SIO2, 4, 550.0),
    [*SIO2, 80.0, *GOLD, 3000.0, *SIO2, 80.0],
    [*SIO2, 80.0, *GOLD, 1e5, *TIO2, 30.0],
    [*SILVER, 40.0, *SIO2, 0.0, *TIO2, 1e-5],
    [*(1.7, 0.002), 1500.0, *(2.1, 0.0), 300.0, *(1.45, 0.0), 2.5e4],
]


def stack_rows() -> dict[str, Rows]:
    """Return the rows of the stack module."""
    st = [[1.0, *layers, *s, lam, th] for layers in STACKS for s in [GLASS, SILICON]
          for lam, th in [(550.0, 0.0), (480.0, 1.3)]]
    st += [[1.5, *STACKS[2], *AIR, 550.0, 0.9], [1.0, *STACKS[3], *GOLD, 700.0, 1.55]]
    base = [1.0, *STACKS[2], *GLASS, 550.0, 0.3]
    bad = _bad(base, {0: BAD_POS, 1: [0.0, NAN], 2: [-1.0], 3: BAD_NONNEG, 7: [-1.0, INF],
                      8: [NAN], 9: BAD_POS, 10: [-0.1, 1.6, NAN]})
    return {name: _with(v, st) + _errors(v, bad) for name, v in [
        ("stack_reflection", PC), ("stack_transmission", PC), ("stack_reflectance", PR),
        ("stack_transmittance", PR), ("stack_absorptance", PR)]}


def incoherent_rows() -> dict[str, Rows]:
    """Return the rows of the incoherent module."""
    it = [[*n, d, xi, lam] for n in [GLASS, SILICON, GOLD, (1.5, 1e-7)]
          for d in [0.0, 1.0, 1e3, 1e6] for xi in [0.0, 0.7] for lam in [500.0, 1e4]]
    it += _bad([1.5, 1e-6, 1e6, 0.0, 500.0],
               {0: BAD_POS, 1: BAD_NONNEG, 2: BAD_NONNEG, 3: BAD_NONNEG, 4: BAD_POS})
    cr = [[0.04, 0.96, 0.04, 0.96, 0.04, a] for a in [1.0, 0.9, 0.5, 0.0]]
    cr += [[0.3, 0.6, 0.35, 0.55, 0.9, 0.99], [0.0, 1.0, 0.0, 1.0, 1.0, 1.0],
           [0.95, 0.05, 0.95, 0.05, 0.95, 1.0], [0.5, 0.5, 0.999, 0.001, 0.999, 0.9999],
           [0.1, 0.8, 1.0, 0.0, 1.0, 1.0]]
    cr += _bad([0.04, 0.96, 0.04, 0.96, 0.04, 0.9], dict.fromkeys(range(6), BAD_UNIT))
    ct = [[0.96, 0.04, 0.04, 0.96, a] for a in [1.0, 0.9, 0.5, 0.0]]
    ct += [[0.6, 0.35, 0.9, 0.1, 0.99], [1.0, 0.0, 1.0, 0.0, 1.0], [0.05, 0.95, 0.95, 0.05, 1.0],
           [0.5, 0.999, 0.999, 0.001, 0.9999], [0.8, 1.0, 1.0, 0.0, 1.0]]
    ct += _bad([0.96, 0.04, 0.04, 0.96, 0.9], dict.fromkeys(range(5), BAD_UNIT))
    sl = [[n0, *n, d, ne, lam, th] for n0, ne in [(1.0, 1.0), (1.0, 1.333)]
          for n, d in [(GLASS, 1e6), (SILICON, 5e5), ((1.5, 1e-5), 1e6), ((1.5, 0.0), 0.0)]
          for lam in [550.0, 1100.0] for th in [0.0, 0.7, 1.5]]
    sl += _bad([1.0, 1.5, 1e-6, 1e6, 1.0, 550.0, 0.3],
               {0: BAD_POS, 1: BAD_POS, 2: BAD_NONNEG, 3: BAD_NONNEG, 4: BAD_POS,
                5: BAD_POS, 6: [-0.1, 1.6, NAN]})
    return {"internal_transmittance": _plain(it), "cascade_reflectance": _plain(cr),
            "cascade_transmittance": _plain(ct),
            "slab_reflectance": _with(PR, [a for a in sl if not _check_slab("s", a)])
            + _errors(PR, [a for a in sl if _check_slab("s", a)]),
            "slab_transmittance": _with(PR, [a for a in sl if not _check_slab("s", a)])
            + _errors(PR, [a for a in sl if _check_slab("s", a)])}


def _plain(rows: list[Args]) -> Rows:
    return [("-", a) for a in rows]


def _bulk(n0: float, th: float, n: complex) -> Args:
    xi = n0 * math.sin(th)

    def q(m: complex) -> complex:
        z = complex(np.sqrt(np.complex128(m) ** 2 - xi**2))
        return -z if z.imag < 0 or (z.imag == 0 and z.real < 0) else z

    q0, qt = q(complex(n0, 0)), q(n)
    rs = (q0 - qt) / (q0 + qt)
    rp = (n * n * q0 - n0 * n0 * qt) / (n * n * q0 + n0 * n0 * qt)
    return [rp.real, rp.imag, rs.real, rs.imag]


def ellipsometry_rows() -> dict[str, Rows]:
    """Return the rows of the ellipsometry module."""
    ea = [[0.3, 0.2, -0.5, 0.1], [-0.2, 0.05, 0.6, -0.3], [1e-25, 1e-26, -0.8, 0.1],
          [1e-160, 3e-161, -0.8, 0.1], [0.9, -0.1, 1e-3, 1e-3], [2.0, 1.0, 1.0, 0.5],
          [-1e-3, -1e-3, -0.9, -0.2], [0.5, 0.5, 0.5, 0.5 * (1 + 2.0**-20)]]
    ea += [_bulk(1.0, th, n) for th in [0.3, 1.2] for n in [complex(4.15, 0.044),
                                                             complex(0.97, 1.87)]]
    ea += [[0.0, 0.0, 0.5, 0.1], [0.3, 0.1, 0.0, 0.0], [NAN, 0.0, 0.5, 0.1], [0.3, 0.1, 0.5, INF]]
    pd = [[*_bulk(n0, th, n), n0, th] for n0 in [1.0, 1.333] for th in [0.2, 1.05, 1.4]
          for n in [complex(4.15, 0.044), complex(0.97, 1.87), complex(1.5, 0.0),
                    complex(0.05, 3.1)]]
    pd += [[0.3, 0.1, 0.0, 0.0, 1.0, 1.0], [*_bulk(1.0, 1.0, complex(1.5, 0)), 1.0, 0.0],
           [*_bulk(1.0, 1.0, complex(1.5, 0)), 1.0, 1.6], [*_bulk(1.0, 1.0, complex(1.5, 0)),
                                                           0.0, 1.0],
           [NAN, 0.1, 0.5, 0.1, 1.0, 1.0], [0.3, 0.1, INF, 0.1, 1.0, 1.0]]
    return {"ellipsometric_angles": _with(["psi", "delta"], [a for a in ea if
                                                             _check_coefficients("", a) is None])
            + _errors(["psi"], [a for a in ea if _check_coefficients("", a)]),
            "pseudo_dielectric": _with(["re", "im"], [a for a in pd if _check_pseudo("", a) is
                                                      None])
            + _errors(["re"], [a for a in pd if _check_pseudo("", a)])}


def angles_rows() -> dict[str, Rows]:
    """Return the rows of the angles module."""
    pairs = [[1.0, 1.5], [1.5, 1.0], [1.0, 1.333], [4.15, 1.0], [1.5, 1.5 * (1 - 2.0**-30)],
             [1.0, 1e-6], [1e-3, 1e3], [2.4, 1.38]]
    bw = pairs + _bad([1.0, 1.5], {0: BAD_POS, 1: BAD_POS})
    ca = [*pairs, [1.5, 1.5], *_bad([1.5, 1.0], {0: BAD_POS, 1: BAD_POS})]
    rf = [[*p, th] for p in pairs for th in [0.0, 0.3, 0.9, 1.5]]
    rf += _bad([1.0, 1.5, 0.3], {0: BAD_POS, 1: BAD_POS, 2: [-0.1, 1.6, NAN]})
    return {"brewster_angle": _plain(bw), "critical_angle": _plain(ca),
            "refraction_angle": _plain(rf)}


def _spectrum(n: int, k: int) -> Args:
    s = [0.04 + 0.5 * math.sin(0.3 * i + k) ** 2 for i in range(n)]
    x = [max(0.0, math.sin(math.pi * (i + 0.5) / n)) * (1.0 + 0.1 * k) for i in range(n)]
    y = [math.exp(-(((i - n / 2) / (n / 5)) ** 2)) for i in range(n)]
    z = [math.exp(-(((i - n / 5) / (n / 8)) ** 2)) * 1.7 for i in range(n)]
    return s + x + y + z


def color_rows() -> dict[str, Rows]:
    """Return the rows of the colour module."""
    tr = [_spectrum(n, k) for n, k in [(1, 0), (5, 1), (16, 2), (41, 3)]]
    tr += [[1.0, 1.0, 1.0, 1.0], [0.5, 0.5, 2.0, 3.0, 1.0, 1.0, 0.1, 0.0],
           [1e30, 1e-30, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0]]
    tr_bad = [[], [NAN, 1.0, 1.0, 1.0], [1.0, INF, 1.0, 1.0], [1.0, 1.0, NAN, 1.0],
              [1.0, 1.0, 1.0, INF], [1.0, 1.0, 0.0, 1.0]]
    ch = [[41.24, 21.26, 1.93], [95.047, 100.0, 108.883], [0.0, 1.0, 0.0], [1e-30, 2e-30, 3e-30],
          [1e30, 1e30, 1e30], [5.0, 0.0, 0.0], [0.0, 0.0, 0.0], [NAN, 1.0, 1.0],
          [1.0, INF, 1.0], [1.0, 1.0, NAN]]
    white = [95.047, 100.0, 108.883]
    lab = [[x, y, z, *white] for x, y, z in [(41.24, 21.26, 1.93), (95.047, 100.0, 108.883),
                                             (0.0, 0.0, 0.0), (0.5, 0.3, 0.1),
                                             (0.8, 0.885, 0.9), (20.0, 30.0, 40.0),
                                             (200.0, 150.0, 100.0), (1e-30, 1e-30, 1e-30)]]
    lab += [[30.0, 30.0, 30.0, 96.42, 100.0, 82.51]]
    lab += _bad([20.0, 30.0, 40.0, *white], {0: [-1.0, NAN], 2: [INF], 3: BAD_POS, 5: [0.0]})
    return {"tristimulus": _with(["x", "y", "z"], tr) + _errors(["x"], tr_bad),
            "chromaticity": _with(["x", "y"], [a for a in ch if all(map(finite, a))])
            + _errors(["x"], [a for a in ch if not all(map(finite, a))]),
            "cielab": _with(["l", "a", "b"], [a for a in lab if _check_lab("", a) is None])
            + _errors(["l"], [a for a in lab if _check_lab("", a)])}


def quarterwave_rows() -> dict[str, Rows]:
    """Return the rows of the quarterwave module."""
    qw = [[n, lam, xi] for n in [1.38, 2.4, 4.0] for lam in [550.0, 1.55e-6]
          for xi in [0.0, 0.7, 1.379]]
    qw += [[1.5, 550.0, 1.5], [1.5, 550.0, 1.6], [1.5, 550.0, 1.5 * (1 - 2.0**-40)]]
    qw += _bad([1.5, 550.0, 0.5], {0: BAD_POS, 1: BAD_POS, 2: BAD_NONNEG})
    br = [[2.4, 1.46, p, 1.0, 1.52] for p in [0, 1, 2, 5, 10, 30]]
    br += [[2.3, 1.38, 100, 1.0, 1.52], [2.3, 1.38, 2000, 1.0, 1.52],
           [1.38, 2.3, 7, 1.0, 1.52], [2.0, 2.0, 5, 1.0, 1.5], [3.5, 1.45, 3, 1.333, 3.5]]
    br += _bad([2.4, 1.46, 5, 1.0, 1.52], {0: BAD_POS, 1: BAD_POS, 3: BAD_POS, 4: BAD_POS})
    bw = [[2.4, 1.46], [1.46, 2.4], [2.0, 2.0], [2.0, 2.0 * (1 - 2.0**-30)], [3.5, 1.45],
          [1e3, 1e-3]]
    bw += _bad([2.4, 1.46], {0: BAD_POS, 1: BAD_POS})
    return {"quarter_wave_thickness": _plain(qw), "bragg_reflectance": _plain(br),
            "bragg_bandwidth": _plain(bw)}


def value_rows() -> dict[str, Rows]:
    """Return the rows of every function: (variant, args) in the order of the signature."""
    r: dict[str, Rows] = {}
    for part in [interface_rows, film_rows, stack_rows, incoherent_rows, ellipsometry_rows,
                 angles_rows, color_rows, quarterwave_rows]:
        r.update(part())
    return r


# ---- the generator ---------------------------------------------------------------------------


@dataclass
class Typ:
    """A fixture type: numpy float64 or float32."""

    d: type
    eps: float = field(init=False)
    max: float = field(init=False)
    tiny: float = field(init=False)

    def __post_init__(self) -> None:
        """Set the constants of the type."""
        info = np.finfo(self.d)
        self.eps, self.max, self.tiny = float(info.eps), float(info.max), float(info.tiny)

    def r(self, v: float) -> float:
        """Return v rounded to the type, as an exact float64."""
        with np.errstate(over="ignore"):
            return float(self.d(v))

    @property
    def is_f32(self) -> bool:
        """Return True for float32."""
        return self.d is np.float32


@dataclass
class Row:
    """One fixture row."""

    function: str
    variant: str
    args: Args
    error: str = "-"
    o: mp.mpf | None = None
    scale: mp.mpf | None = None
    k: int | None = None
    x: float | None = None


def _derivative(fn: Callable[[mp.mpf], mp.mpf], at: mp.mpf) -> mp.mpf:
    try:
        return mp.diff(fn, at)
    except F.NoValueError:
        return mp.mpf(0)


def _complex_variants(variant: str) -> list[str]:
    if "." in variant:
        pol = variant.split(".", maxsplit=1)[0]
        return [f"{pol}.re", f"{pol}.im"]
    return ["re", "im"]


@dataclass
class Gen:
    """The rows of one fixture file and the counts of its header."""

    typ: Typ
    rows: list[Row] = field(default_factory=list)
    s_diff: mp.mpf = field(default_factory=lambda: mp.mpf(0))
    s_rows: int = 0
    mirror_err: dict[str, float] = field(default_factory=dict)
    dropped: int = 0
    x_dropped: int = 0

    def scale(self, spec: Spec, o: mp.mpf, variant: str, am: list[mp.mpf]) -> mp.mpf:
        """Return the scale of a value row (the kinds of the file header)."""
        variants = _complex_variants(variant) if spec.scale == "complex" else [variant]
        values = [spec.o(v, am) for v in variants]
        sc = mp.sqrt(mp.fsum(v * v for v in values)) if spec.scale == "complex" else abs(o)
        if spec.scale == "difference":
            sc += 2
        for i, ai in enumerate(am):
            if ai == 0 or i in spec.exact:
                continue
            ds = []
            for v in variants:

                def fi(t: mp.mpf, i: int = i, v: str = v) -> mp.mpf:
                    aa = list(am)
                    aa[i] = t
                    return spec.o(v, aa)

                ds.append(_derivative(fi, ai))
            sc += abs(ai) * mp.sqrt(mp.fsum(dv * dv for dv in ds))
        return sc

    def add_value(self, fname: str, spec: Spec, variant: str, ar: Args) -> None:
        """Compute and add one row at the rounded inputs ar (a value or an error)."""
        bad = spec.check(variant, ar)
        if bad is not None:
            self.rows.append(Row(fname, variant, ar, f"InvalidInput:{bad}"))
            return
        am = [mp.mpf(v) for v in ar]
        try:
            o = spec.o(variant, am)
        except F.NoValueError:
            self.rows.append(Row(fname, variant, ar, "NoValue"))
            return
        if not mp.isfinite(o) or abs(o) > self.typ.max:
            self.rows.append(Row(fname, variant, ar, "NoValue"))
            return
        if 0 < abs(o) < self.typ.tiny:
            self.dropped += 1
            return
        sc = self.scale(spec, o, variant, am)
        self.route_s(fname, spec, variant, am, (o, sc))
        self.measure_mirror(fname, variant, ar, o, sc)
        self.rows.append(Row(fname, variant, ar, o=o, scale=sc,
                             x=self.route_x(fname, spec, variant, ar, (o, sc))))

    def route_s(self, fname: str, spec: Spec, variant: str, am: list[mp.mpf],
                oracle: tuple[mp.mpf, mp.mpf]) -> None:
        """Stop when route S differs from route O."""
        if spec.s is None:
            return
        o, sc = oracle
        s = spec.s(variant, am)
        d = abs(o - s) / max(abs(o), abs(sc), mp.mpf(10) ** -300)
        if abs(o - s) > S_TOL * max(abs(o), abs(sc)) + S_FLOOR:
            msg = f"{fname} {variant} {am}: routes O and S differ: {o} {s}"
            raise SystemExit(msg)
        if max(abs(o), abs(sc)) > S_FLOOR * 10**10:
            self.s_diff = max(self.s_diff, d)
        self.s_rows += 1

    def measure_mirror(self, fname: str, variant: str, ar: Args, o: mp.mpf, sc: mp.mpf) -> None:
        """Record the error of the float mirror in units of eps * scale."""
        mv = M.mirror(fname, self.typ.d, variant, ar)
        if not math.isfinite(mv):
            msg = f"{fname} {variant} {ar}: the mirror gives {mv}, the oracle {o}"
            raise SystemExit(msg)
        unit_err = self.typ.eps * float(sc)
        diff = abs(float(mp.mpf(mv) - o))
        if unit_err > 0:
            e = diff / unit_err
        elif diff == 0:
            e = 0.0
        else:
            msg = f"{fname} {variant} {ar}: exact row, the mirror gives {mv}, the oracle {o}"
            raise SystemExit(msg)
        self.mirror_err[fname] = max(self.mirror_err.get(fname, 0.0), e)

    def route_x(self, fname: str, spec: Spec, variant: str, ar: Args,
                oracle: tuple[mp.mpf, mp.mpf]) -> float | None:
        """Return the route X value, or None (dropped)."""
        o, sc = oracle
        try:
            xv = F.x_value(fname, variant, ar)
        except (ValueError, ZeroDivisionError, OverflowError):
            xv = None
        if xv is not None and math.isfinite(xv) and abs(xv - float(o)) <= spec.xtol * max(
                float(sc), 1.0):
            return xv
        self.x_dropped += 1
        return None

    def run(self, specs: dict[str, Spec], rows: dict[str, Rows]) -> None:
        """Compute every row, then set the tolerance factors."""
        TYPE_PI["half"] = self.typ.r(math.pi) / 2
        for fname, spec in specs.items():
            for variant, args in rows[fname]:
                self.add_value(fname, spec, variant, [self.typ.r(v) for v in args])
        for row in self.rows:
            if row.o is None:
                continue
            k = 16
            while k < 4 * self.mirror_err[row.function]:
                k *= 2
            row.k = k


def text(v: float | None) -> str:
    """Return the shortest round-trip text of a float, or '-' for None."""
    return "-" if v is None else repr(float(v))


def header(gen: Gen, n_rows: int, date: str) -> list[str]:
    """Return the header lines of a fixture file."""
    kind = "f32" if gen.typ.is_f32 else "f64"
    return [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python {platform.python_version()};"
         f" mpmath {mp.__version__}; numpy {np.__version__}; date {date}"),
        f"# file: {kind} values of every function of the plan; {n_rows} rows",
        ("# eps = 2^-52 (f64 file) or 2^-23 (f32 file); every argument of the f32 file is an f32"
         " value and the oracle is computed at these values; an oracle value is the nearest"
         f" binary64 value; route O: mpmath {mp.__version__} at {DIGITS} digits (120 digits"
         " where a difference cancels)"),
        ("# columns: args are the numeric arguments in the order of the signature, ';' between"
         " them; a complex argument is re;im, a layer is re;im;thickness, a slice is spread out"
         " (tristimulus: four slices of equal length); variant: the polarization 's' or 'p', the"
         " part 're' or 'im' of a complex result (with a polarization: 's.re'), the element of an"
         " array result (psi, delta; x, y, z; l, a, b), or '-'"),
        ("# error: '-' (a value), NoValue (Error::NoValue) or InvalidInput:<name>; o: the oracle"
         " value ('-' for an error row); o_dec: 30 digits; an error row has the first variant"
         " only"),
        ("# route O check: |y - o| <= k * eps * scale. scale: |o| + sum of |a * do/da| over the"
         " numeric arguments a (the rounding of an input; not over the exact count `pairs`); for"
         " a complex result |z| + sum of |a| |dz/da|, the same for both parts; for"
         " stack_absorptance 2 is added (the size of the terms of (1 - R) - T)"),
        ("# k: the smallest power of two >= 4 * (largest error of the float mirror of the stated"
         " method in this type, tools/oracle/mirror.py, in units of eps * scale) per function,"
         " at least 16"),
        ("# x (route X): numpy float64 of the textbook form (the transfer matrix for a film or a"
         " stack, the cosine forms of the Fresnel coefficients); '-': dropped (not finite, or"
         " farther than 1e-6 * max(scale, 1) from o); check |y - x| <= k * eps * scale + |x - o|"),
        (f"# routes O and S: |o - s| <= 1e-35 max(|o|, scale) + 1e-80; largest relative"
         f" difference (rows with max(|o|, scale) > 1e-70): {mp.nstr(gen.s_diff, 3)} over"
         f" {gen.s_rows} rows"),
        "# largest error of the float mirror per function (units of eps * scale): "
        + ", ".join(f"{n} {e:.1f}" for n, e in sorted(gen.mirror_err.items())),
        (f"# rows not written: value below the smallest normal value of the type: {gen.dropped};"
         f" x values dropped: {gen.x_dropped}"),
    ]


def write(typ: Typ, date: str) -> tuple[str, int]:
    """Write one fixture file and return its name and row count."""
    gen = Gen(typ)
    gen.run(build_specs(), value_rows())
    out = []
    for row in gen.rows:
        o = row.o
        args = ";".join(text(a) for a in row.args) if row.args else "-"
        out.append("\t".join([
            row.function, row.variant, args, row.error,
            "-" if o is None else repr(float(o)), "-" if o is None else mp.nstr(o, 30),
            "-" if o is None else repr(float(row.scale)), "-" if o is None else str(row.k),
            text(row.x)]))
    name = "values_f32.tsv" if typ.is_f32 else "values.tsv"
    lines = [*header(gen, len(out), date), "\t".join(COLUMNS), *out]
    (FIX / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{name}: {len(out)} rows; O-S {mp.nstr(gen.s_diff, 3)}; dropped {gen.dropped};"
          f" x dropped {gen.x_dropped}")
    return name, len(out)


def main() -> None:
    """Write both fixture files and the MANIFEST."""
    p = argparse.ArgumentParser()
    p.add_argument("--date", required=True)
    date = p.parse_args().date
    FIX.mkdir(parents=True, exist_ok=True)
    files = [write(Typ(np.float64), date), write(Typ(np.float32), date)]
    m = [("# sha256 of each fixture file and of the generator sources; rows = data rows (0 for a"
          " source file). Written by tools/oracle/gen_fixtures.py; checked by"
          " tools/check_fixtures.py.")]
    m += [f"{hashlib.sha256((FIX / n).read_bytes()).hexdigest()}  {c}  tests/fixtures/{n}"
          for n, c in files]
    m += [f"{hashlib.sha256((ROOT / s).read_bytes()).hexdigest()}  0  {s}" for s in SOURCES]
    (FIX / "MANIFEST").write_text("\n".join(m) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
