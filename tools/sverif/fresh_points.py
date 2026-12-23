"""Generate independent 60-digit SVERIF points, excluding rounded fixture inputs.

Run with --date YYYY-MM-DD; writes tests/sverif/generated/fresh_points.tsv.
"""

from __future__ import annotations

import argparse
import importlib.util
import itertools
import pathlib
import platform
import struct
import sys
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType

try:
    import mpmath as mp
except ImportError:
    sys.exit("SKIPPED: mpmath is not installed")

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
FIX = ROOT / "tests" / "fixtures"
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"

# The interface functions take the tangential index n1 sin(theta) as last argument; the
# critical value for n1 = 1.5, n2 = 1.0 is 1.0 (n1 sin(theta) = n2).
N1, N2 = [1.0, 0.0], [1.52, 0.0]
ABS = [2.31, 0.043]
INTERFACES = [
    [*N1, *N2, 0.4137],
    [*N1, *ABS, 0.99973],
    [1.5, 0.0, 1.0, 0.0, 0.9993],
    [1.5, 0.0, 1.0, 0.0, 1.0007],
]
POINTS = {
    "fresnel_reflection": [*INTERFACES, [*N1, *N2, 1e-4]],
    "fresnel_transmission": INTERFACES[:3],
    "interface_reflectance": INTERFACES,
    "interface_transmittance": [*INTERFACES[:2], INTERFACES[3]],
    "film_reflectance": [
        [1.0, 1.38, 0.0, 99.1, 1.52, 0.0, 547.0, 0.3141],
        [1.0, 2.3, 0.1, 61.3, 3.9, 0.02, 633.0, 1.5],
        [1.0, 1.38, 0.0, 1e-3, 1.52, 0.0, 547.0, 0.3141],
    ],
    "brewster_angle": [[1.0, 1.4713], [1.33, 2.417], [2.9, 1.0001]],
    "critical_angle": [[1.5, 1.0], [2.417, 1.3301], [1.5, 1.4999]],
    "refraction_angle": [[1.0, 1.5, 0.6101], [1.5, 1.0, 0.7291], [1.5, 1.0, 0.7303]],
    "bragg_bandwidth": [[2.35, 1.38], [1.9, 1.7], [3.5, 1.1]],
}
POINTS["film_transmittance"] = POINTS["film_reflectance"][:2]


def load(name: str) -> ModuleType:
    """Load repository oracle definitions without invoking their generators."""
    spec = importlib.util.spec_from_file_location(name, ROOT / "tools" / "oracle" / f"{name}.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


BASE = load("gen_fixtures")
F = BASE.F
SPECS = BASE.build_specs()
AR = load("gen_ar_design")
COLOR = load("gen_color2")
ABSORPTION = load("gen_layer_abs")
PROFILE = load("gen_profile")
INC = load("gen_inc_stack")
ROUGH = load("gen_rough")
STACK = [1.03, 1.47, 0.012, 83.7, 2.13, 0.031, 47.9, 1.61, 0.017, 571.3, 0.437]
for name in SPECS:
    if name.startswith("stack_"):
        POINTS[name] = [STACK]
    if name.startswith("film_"):
        POINTS.setdefault(name, POINTS["film_reflectance"][:2])
POINTS.update(
    {
        "normal_index": [[2.137, 0.029, 0.731], [1.0, 0.0, 1.0013]],
        "internal_transmittance": [[1.61, 0.013, 173.9, 0.471, 571.3]],
        "cascade_reflectance": [[0.071, 0.829, 0.091, 0.819, 0.137, 0.713]],
        "cascade_transmittance": [[0.829, 0.091, 0.137, 0.763, 0.713]],
        "slab_reflectance": [[1.03, 1.61, 0.013, 173.9, 1.21, 571.3, 0.437]],
        "slab_transmittance": [[1.03, 1.61, 0.013, 173.9, 1.21, 571.3, 0.437]],
        "ellipsometric_angles": [[0.217, -0.113, -0.419, 0.173]],
        "pseudo_dielectric": [[0.217, 0.013, -0.419, -0.073, 1.03, 0.937]],
        "tristimulus": [[0.217, 0.819, 0.137, 0.471, 0.913, 0.327, 0.213, 0.731]],
        "chromaticity": [[21.73, 31.91, 17.37]],
        "cielab": [
            [21.73, 31.91, 17.37, 95.13, 100.0, 108.71],
            [0.0137, 0.0271, 0.0193, 95.13, 100.0, 108.71],
        ],
        "quarter_wave_thickness": [[1.713, 571.3, 0.417]],
        "bragg_reflectance": [[2.371, 1.417, 7.0, 1.03, 1.613]],
        "ideal_ar_index": [[1.037, 1.619]],
        "quarter_wave_ar_reflectance": [[1.037, 1.413, 1.619]],
        "v_coat_thicknesses": [[1.037, 2.213, 1.413, 4.137, 571.3]],
        "xyz_from_cielab": [[47.13, 21.37, -13.91, 95.13, 100.0, 108.71]],
        "cielch": [[47.13, 21.37, -13.91]],
        "delta_e76": [[47.13, 21.37, -13.91, 51.73, 17.19, -11.31]],
        "delta_e2000": [[47.13, 21.37, -13.91, 51.73, 17.19, -11.31]],
        "stack_ellipsometric_angles": [STACK],
        "rho_from_angles": [[0.713, -1.317]],
        "ellipsometric_nsc": [[0.713, -1.317]],
        "pseudo_dielectric_from_angles": [[0.317, -2.917, 1.03, 0.937]],
        "tir_phase_shifts": [[1.617, 1.037, 0.973]],
        "tir_phase_difference": [[1.617, 1.037, 0.973]],
        "penetration_depth": [[1.617, 1.037, 0.973, 571.3]],
        "film_phase_thickness": [[1.03, 1.713, 0.019, 137.9, 571.3, 0.437]],
        "film_extremum_wavelength": [[1.03, 1.713, 137.9, 0.437, 3.0]],
        "film_thickness_from_fringes": [[1.03, 1.713, 0.437, 713.9, 471.3]],
        "stack_layer_absorptance": [STACK],
        "stack_layer_absorptances": [STACK],
        "stack_flux_at": [[*STACK, 19.13]],
        "stack_absorption_density": [[*STACK, 19.13]],
    }
)
# Inversion points come from a passive bulk medium, within the root solver's branch.
BULK = [F.r_o(p, mp.mpc(1.03), mp.mpc(2.137, 0.029), mp.mpf(1.03) * mp.sin(0.937)) for p in "ps"]
POINTS["pseudo_dielectric"] = [[float(x) for z in BULK for x in (z.real, z.imag)] + [1.03, 0.937]]
POINTS["pseudo_dielectric_from_angles"] = [
    [float(mp.atan(abs(BULK[0] / BULK[1]))), float(mp.arg(BULK[0] / BULK[1])), 1.03, 0.937]
]
for name in INC.NAMES:
    POINTS[name] = [[1.03, 1.47, 0.0012, 837.1, 2.13, 0.00031, 479.3, 1.61, 571.3, 0.437]]
for name in ROUGH.FUNCTIONS:
    POINTS[name] = [[1.03, 0.0, 2.137, 0.029, 0.731, 571.3, 3.137]]


def variants(fn: str) -> list[str]:
    """Enumerate every output component and polarization."""
    if fn in SPECS:
        return SPECS[fn].variants
    if fn in AR.NAMES:
        return ["outer", "inner"] if fn == AR.VCOAT else ["-"]
    if fn in COLOR.SPECS:
        return {"xyz_from_cielab": list("xyz"), "cielch": list("lch")}.get(fn, ["-"])
    if fn in INC.NAMES or fn == "rough_interface_reflectance":
        return ["s", "p"]
    if fn in ROUGH.FUNCTIONS:
        return [p + "." + c for p in "sp" for c in ("re", "im")]
    return {
        "stack_ellipsometric_angles": ["psi", "delta"],
        "rho_from_angles": ["re", "im"],
        "ellipsometric_nsc": list("ncs"),
        "pseudo_dielectric_from_angles": ["re", "im"],
        "tir_phase_shifts": ["s", "p"],
        "film_phase_thickness": ["re", "im"],
        "stack_layer_absorptance": ["s.0", "s.1", "p.0", "p.1"],
        "stack_layer_absorptances": ["s.0", "s.1", "p.0", "p.1"],
        "stack_flux_at": ["s.0", "p.0"],
        "stack_absorption_density": ["s.0", "p.0"],
    }.get(fn, ["-"])


def inc_value(fn: str, v: str, a: list, *, second: bool) -> mp.mpf:
    """Evaluate inc through its two mathematical routes."""
    if not second:
        return INC.evaluate(v, a, matrix=False)[INC.NAMES.index(fn)]
    # Independent top-down intensity transfer matrices, entirely in mpmath.
    xi = a[0] * mp.sin(a[-1])
    layers = [a[i : i + 3] for i in range(1, len(a) - 3, 3)]
    indices = [mp.mpc(a[0]), *[mp.mpc(r, k) for r, k, _ in layers], mp.mpc(a[-3])]
    product = mp.eye(2)
    for i, (ni, nt) in enumerate(itertools.pairwise(indices)):
        values = []
        for left, right in ((ni, nt), (nt, ni)):
            r, t = F.r_s(v, left, right, xi), F.t_s(v, left, right, xi)
            values.append(
                (abs(r) ** 2, F.power_t(v, t, left, right, (F.q_s(left, xi), F.q_s(right, xi))))
            )
        (rf, tf), (rb, tb) = values
        product *= mp.matrix([[1, -rb], [rf, tf * tb - rf * rb]]) / tf
        if i < len(layers):
            r, k, d = layers[i]
            att = mp.exp(-4 * mp.pi * d * F.q_s(mp.mpc(r, k), xi).imag / a[-2])
            product *= mp.matrix([[1 / att, 0], [0, att]])
    r, t = product[1, 0] / product[0, 0], 1 / product[0, 0]
    return (r, t, 1 - r - t)[INC.NAMES.index(fn)]


def profile_value(fn: str, v: str, a: list, *, second: bool) -> mp.mpf:
    """Evaluate profile through its two mathematical routes."""
    pol, j = v.split(".")
    args, z = a[:-1], a[-1]

    def flux(x: mp.mpf) -> mp.mpf:
        return PROFILE.matrix(mp, pol, args, (int(j), x), density=False)

    if fn == "stack_absorption_density":
        return (
            -mp.diff(flux, z)
            if second
            else PROFILE.matrix(mp, pol, args, (int(j), z), density=True)
        )
    if not second:
        return flux(z)

    # Integrate the independent dissipated-power density from the bottom boundary.
    def density(x: mp.mpf) -> mp.mpf:
        return PROFILE.matrix(mp, pol, args, (int(j), x), density=True)

    d = args[3 + 3 * int(j)]
    return flux(d) + mp.quad(density, [z, d])


def rough_value(fn: str, v: str, a: list, *, second: bool) -> mp.mpf:
    """Evaluate rough through its two mathematical routes."""
    pol = v[0]
    ni, nt, xi, lam, sigma = mp.mpc(*a[:2]), mp.mpc(*a[2:4]), *a[4:]
    if not second:
        z = ROUGH.oracle(ROUGH.FUNCTIONS.index(fn), pol, *a)
    else:
        qi, qt = F.q_s(ni, xi), F.q_s(nt, xi)
        base = (F.t_s if fn == "rough_transmission" else F.r_s)(pol, ni, nt, xi)
        k1, k2 = 2 * mp.pi * qi / lam, 2 * mp.pi * qt / lam
        exponent = (
            ((k1 - k2) * sigma) ** 2 / 2
            if fn == "rough_transmission"
            else (-2 * sigma**2 * k1 * (k1 if fn == "debye_waller_reflection" else k2))
        )
        z = base * mp.power(mp.e, exponent)
        if fn == "rough_interface_reflectance":
            return abs(z) ** 2
    return z if fn == "rough_interface_reflectance" else F.part(z, v)


def tir_value(fn: str, v: str, a: list, *, second: bool) -> mp.mpf:
    """Evaluate tir through its two mathematical routes."""
    n1, n2, theta = a[:3]
    w = mp.sqrt(mp.sin(theta) ** 2 - (n2 / n1) ** 2)
    if fn == "penetration_depth":
        return (
            a[3] / (2 * mp.pi * F.q_s(mp.mpc(n2), n1 * mp.sin(theta)).imag)
            if second
            else a[3] / (2 * mp.pi * n1 * w)
        )
    phases = (
        [mp.arg(F.r_s(p, mp.mpc(n1), mp.mpc(n2), n1 * mp.sin(theta))) for p in "sp"]
        if second
        else [-2 * mp.atan2(w, mp.cos(theta)), -2 * mp.atan2(w, (n2 / n1) ** 2 * mp.cos(theta))]
    )
    return phases["sp".index(v)] if fn == "tir_phase_shifts" else phases[1] - phases[0]


def fringes_value(fn: str, v: str, a: list, *, second: bool) -> mp.mpf:
    """Evaluate fringes through its two mathematical routes."""
    if fn == "film_phase_thickness":
        n = mp.mpc(a[1], a[2])
        q = (F.q_s if second else F.q_o)(n, a[0] * mp.sin(a[5]))
        z = 2 * mp.pi * a[3] * q / a[4]
        return F.part(z, v)
    n0, n, x = a[:3]
    theta = a[3] if fn == "film_extremum_wavelength" else x
    q = (
        n * mp.cos(mp.asin(n0 * mp.sin(theta) / n))
        if second
        else mp.sqrt(n * n - (n0 * mp.sin(theta)) ** 2)
    )
    if fn == "film_extremum_wavelength":
        return (
            mp.findroot(lambda lam: 4 * x * q / lam - a[4], 4 * x * q / a[4] * mp.mpf("1.01"))
            if second
            else 4 * x * q / a[4]
        )
    return (
        1 / (2 * q * abs(1 / a[3] - 1 / a[4]))
        if second
        else a[3] * a[4] / (2 * q * abs(a[3] - a[4]))
    )


def ellips_value(fn: str, v: str, a: list, *, second: bool) -> mp.mpf:
    """Evaluate ellips through its two mathematical routes."""
    if fn == "stack_ellipsometric_angles":
        rt = F.recursion_rt if second else F.matrix_rt
        rp, rs = [rt(p, a)[0] for p in "ps"]
        return (
            (mp.atan2(abs(rp), abs(rs)) if v == "psi" else mp.arg(rp * mp.conj(rs)))
            if second
            else (mp.atan(abs(rp / rs)) if v == "psi" else mp.arg(rp / rs))
        )
    psi, delta = a[:2]
    rho = (
        mp.sin(psi) / mp.cos(psi) * mp.mpc(mp.cos(delta), mp.sin(delta))
        if second
        else mp.tan(psi) * mp.exp(1j * delta)
    )
    if fn == "ellipsometric_nsc":
        return (
            (
                (1 - abs(rho) ** 2) / (1 + abs(rho) ** 2),
                2 * rho.real / (1 + abs(rho) ** 2),
                2 * rho.imag / (1 + abs(rho) ** 2),
            )["ncs".index(v)]
            if second
            else (
                mp.cos(2 * psi),
                mp.sin(2 * psi) * mp.cos(delta),
                mp.sin(2 * psi) * mp.sin(delta),
            )["ncs".index(v)]
        )
    if fn == "rho_from_angles":
        return F.part(rho, v)
    if fn == "pseudo_dielectric_from_angles":
        return (
            F.pseudo_s(v, [rho.real, rho.imag, mp.mpf(1), mp.mpf(0), *a[2:]])
            if second
            else F.part(
                a[2] ** 2
                * mp.sin(a[3]) ** 2
                * (1 + mp.tan(a[3]) ** 2 * ((1 - rho) / (1 + rho)) ** 2),
                v,
            )
        )
    raise ValueError(fn)


def extra(fn: str, v: str, a: list, *, second: bool) -> mp.mpf:
    """Dispatch newer specs to independent pairs of mathematical methods."""
    if fn in AR.NAMES:
        return (AR.route_s if second else AR.oracle)(fn, v, a)
    if fn in COLOR.SPECS:
        return COLOR.SPECS[fn][int(second)](v, a)
    if fn.startswith("stack_layer_absorp"):
        pol, j = v.split(".")
        return (
            ABSORPTION.integral(pol, a, int(j)) if second else ABSORPTION.matrix(mp, pol, a, int(j))
        )
    evaluator = ellips_value
    if fn in INC.NAMES:
        evaluator = inc_value
    elif fn in {"stack_flux_at", "stack_absorption_density"}:
        evaluator = profile_value
    elif fn in ROUGH.FUNCTIONS:
        evaluator = rough_value
    elif fn.startswith("tir_") or fn == "penetration_depth":
        evaluator = tir_value
    elif fn.startswith("film_"):
        evaluator = fringes_value
    return evaluator(fn, v, a, second=second)


def oracle(fn: str, variant: str, a: list, *, second: bool = False) -> mp.mpf | None:
    """Evaluate a scalar output component without calling the crate."""
    try:
        if fn in SPECS:
            method = SPECS[fn].s if second else SPECS[fn].o
            assert method is not None
            return method(variant, a)
        return extra(fn, variant, a, second=second)
    except F.NoValueError:
        return None


def fixture_data() -> tuple[set[tuple], dict[tuple[str, str], float]]:
    """Exclude rounded inputs from every existing numerical fixture, and retain strict k."""
    keys, bounds = set(), {}
    for folder in (FIX, ROOT / "tests" / "data"):
        for path in sorted(folder.glob("*.tsv")):
            if path.name == "uncertain_reference.tsv":
                continue  # tests/uncertain.rs replays this file; it holds no plain rows
            lines = [line for line in path.read_text().splitlines() if not line.startswith("#")]
            if not lines or not lines[0].startswith("function\t"):
                continue
            columns = lines[0].split("\t")
            precision = "f32" if path.stem.endswith("_f32") else "f64"
            for line in lines[1:]:
                fields = dict(zip(columns, line.split("\t"), strict=True))
                fn = fields["function"]
                if fields["args"] != "-":
                    args = tuple(float(v) for v in fields["args"].split(";"))
                    keys.update(((fn, args), (fn, single(args))))
                if fields["k"] != "-" and float(fields["k"]) > 0:
                    key = precision, fn
                    bounds[key] = min(bounds.get(key, float("inf")), float(fields["k"]))
    return keys, bounds


def single(args: list[float] | tuple[float, ...]) -> tuple[float, ...]:
    """Round inputs before either oracle route, as in Rust replay."""
    return tuple(
        struct.unpack(
            "f",
            struct.pack(
                "f",
                value
                if abs(value) <= 3.4028234663852886e38
                else float("-inf" if value < 0 else "inf"),
            ),
        )[0]
        for value in args
    )


def condition_scale(fn: str, variant: str, a: list) -> mp.mpf:
    """C8 component scale; discrete pair counts are held fixed."""
    scale = abs(oracle(fn, variant, a))
    for i, value in enumerate(a):
        if value == 0 or (fn == "bragg_reflectance" and i == 2):
            continue

        def evaluate(x: mp.mpf, i: int = i) -> mp.mpf:
            args = a.copy()
            args[i] = x
            return oracle(fn, variant, args)

        scale += abs(value * mp.diff(evaluate, value))
    return scale


def fresh_rows(known: set[tuple], bounds: dict[tuple[str, str], float]) -> list[str]:
    """Evaluate both routes, reject disagreement, and check the complete spec inventory."""
    inventory = set()
    for path in (ROOT / "spec").glob("*.yaml"):
        inventory.update(path.read_text().split("functions: [")[1].split("]")[0].split(", "))
    assert set(POINTS) == inventory, (inventory - POINTS.keys(), POINTS.keys() - inventory)
    rows, covered = [], set()
    for fn, points in POINTS.items():
        for raw in points:
            if (fn, tuple(raw)) in known or (fn, single(raw)) in known:
                continue
            covered.add(fn)
            for precision in ("f64", "f32"):
                rounded = raw if precision == "f64" else single(raw)
                args = list(map(mp.mpf, rounded))
                outputs = [
                    (v, oracle(fn, v, args), oracle(fn, v, args, second=True)) for v in variants(fn)
                ]
                # Sum sensitivities for a conservative shared complex/array scale.
                scale = sum(condition_scale(fn, v, args) for v, o, _ in outputs if o is not None)
                for variant, o, second in outputs:
                    assert (o is None) == (second is None), (fn, variant, o, second)
                    if o is not None:
                        assert abs(o - second) <= mp.mpf("1e-35") * scale, (fn, variant, o, second)
                        cells = [
                            mp.nstr(o, 40),
                            precision,
                            mp.nstr(scale, 40),
                            str(bounds[precision, fn]),
                            mp.nstr(second, 40),
                        ]
                    else:
                        cells = ["NoValue", precision, "-", "-", "NoValue"]
                    rows.append(
                        "\t".join([fn, variant, ";".join(map(repr, rounded)), *cells]) + "\n"
                    )
    assert covered == inventory, inventory - covered
    return rows


def main() -> int:
    """Generate all rows before replacing the output file."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    opt = parser.parse_args()
    known, bounds = fixture_data()
    rows = fresh_rows(known, bounds)
    header = (
        f"# generator: tools/sverif/fresh_points.py 2.0; {opt.date}; "
        f"mpmath {mp.__version__}; Python {platform.python_version()}; 60 digits; "
        "O/S independent derivations; upstream unavailable\n"
    )
    OUT.write_text(header + "function\tvariant\targs\to\tprecision\tscale\tk\ts\n" + "".join(rows))
    return 0


if __name__ == "__main__":
    with mp.workdps(60):
        raise SystemExit(main())
