"""Generate uncertainty references from the optical relations in spec/, at 50 digits.

Independent value definitions: Snell's law, Fresnel boundary equations and roughness
exponentials. mpmath differentiates these definitions; this script does not read Rust.
Run: python3 tools/oracle/uncertain_reference.py
"""

import sys
from pathlib import Path
from typing import Any

import mpmath as mp

mp.mp.dps = 50
Num = Any  # mpmath numbers have no static type
ROOT = Path(__file__).resolve().parents[2]


def angles(name: str, x: tuple[Num, ...]) -> list[Num]:
    """Evaluate the lossless angle definitions of spec/angles and extensions."""
    a, b = x[:2]
    if name == "brewster_angle":
        return [mp.atan(b / a)]
    if name == "critical_angle":
        return [mp.asin(b / a)]
    t = x[2]
    if name == "refraction_angle":
        return [mp.asin(a * mp.sin(t) / b)]
    n = b / a
    w = mp.sqrt(mp.sin(t) ** 2 - n**2)
    s = -2 * mp.atan(w / mp.cos(t))
    p = -2 * mp.atan(w / (n**2 * mp.cos(t)))
    if name == "tir_phase_shifts":
        return [s, p]
    if name == "tir_phase_difference":
        return [p - s]
    return [x[3] / (2 * mp.pi * a * w)]


def interface(name: str, x: tuple[Num, ...], pol: str) -> list[Num]:
    """Evaluate complex boundary equations of spec/interface and roughness specs."""
    ni = mp.mpc(x[0], x[1])
    if name == "normal_index":
        q = mp.sqrt(ni**2 - x[2] ** 2)
        return [q.real, q.imag]
    nt = mp.mpc(x[2], x[3])
    qi = mp.sqrt(ni**2 - x[4] ** 2)
    qt = mp.sqrt(nt**2 - x[4] ** 2)
    if pol == "S":
        r = (qi - qt) / (qi + qt)
        t = 2 * qi / (qi + qt)
        fi, ft = qi.real, qt.real
    else:
        r = (nt**2 * qi - ni**2 * qt) / (nt**2 * qi + ni**2 * qt)
        t = 2 * ni * nt * qi / (nt**2 * qi + ni**2 * qt)
        fi = (ni * mp.conj(qi) / mp.conj(ni)).real
        ft = (nt * mp.conj(qt) / mp.conj(nt)).real
    if name == "interface_reflectance":
        return [abs(r) ** 2]
    if name == "interface_transmittance":
        return [abs(t) ** 2 * ft / fi]
    z = t if name == "fresnel_transmission" else r
    if name in ("rough_reflection", "debye_waller_reflection"):
        product = qi * qt if name == "rough_reflection" else qi**2
        z *= mp.exp(-2 * (2 * mp.pi * x[6] / x[5]) ** 2 * product)
    return [z.real, z.imag]


def boundary(ni: Num, nt: Num, xi: Num, pol: str) -> tuple:
    """Return r, t, the two flux factors and the two normal indices of one boundary."""
    qi = mp.sqrt(ni**2 - xi**2)
    qt = mp.sqrt(nt**2 - xi**2)
    if pol == "S":
        return (qi - qt) / (qi + qt), 2 * qi / (qi + qt), qi.real, qt.real, qi, qt
    den = nt**2 * qi + ni**2 * qt
    fi = (ni * mp.conj(qi) / mp.conj(ni)).real
    ft = (nt * mp.conj(qt) / mp.conj(nt)).real
    return (nt**2 * qi - ni**2 * qt) / den, 2 * ni * nt * qi / den, fi, ft, qi, qt


def rough_rel(name: str, x: tuple[Num, ...], pol: str) -> list[Num]:
    """Evaluate the two rough-interface relations."""
    if name in ("rough_transmission", "rough_interface_reflectance"):
        r, t, _, _, qi, qt = boundary(mp.mpc(x[0], x[1]), mp.mpc(x[2], x[3]), x[4], pol)
        k1, k2 = 2 * mp.pi * qi / x[5], 2 * mp.pi * qt / x[5]
        if name == "rough_transmission":
            z = t * mp.exp((k1 - k2) ** 2 * x[6] ** 2 / 2)
            return [z.real, z.imag]
        return [abs(r * mp.exp(-2 * k1 * k2 * x[6] ** 2)) ** 2]
    return []


def simple_rel(name: str, x: tuple[Num, ...]) -> list[Num]:
    """Evaluate the single-formula relations."""
    if name == "film_extremum_wavelength":
        return [x[2] * mp.sqrt(x[1] ** 2 - (x[0] * mp.sin(x[3])) ** 2)]
    if name == "film_thickness_from_fringes":
        q = mp.sqrt(x[1] ** 2 - (x[0] * mp.sin(x[2])) ** 2)
        return [x[3] * x[4] / (2 * q * abs(x[3] - x[4]))]
    if name == "film_phase_thickness":
        q = mp.sqrt(mp.mpc(x[1], x[2]) ** 2 - (x[0] * mp.sin(x[5])) ** 2)
        b = 2 * mp.pi * x[3] / x[4] * q
        return [b.real, b.imag]
    if name == "internal_transmittance":
        q = mp.sqrt(mp.mpc(x[0], x[1]) ** 2 - x[3] ** 2)
        return [mp.exp(-4 * mp.pi * x[2] / x[4] * q.imag)]
    if name == "cascade_reflectance":
        den = 1 - x[2] * x[4] * x[5] ** 2
        return [x[0] + x[1] * x[3] * x[4] * x[5] ** 2 / den]
    return [x[0] * x[3] * x[4] / (1 - x[1] * x[2] * x[4] ** 2)]


def slab_rel(x: tuple[Num, ...], pol: str) -> list[Num]:
    """Evaluate the slab reflectance."""
    n0, ne, ns = mp.mpc(x[0]), mp.mpc(x[4]), mp.mpc(x[1], x[2])
    xi = x[0] * mp.sin(x[6])
    fr, ftr = boundary(n0, ns, xi, pol), boundary(ns, n0, xi, pol)
    br = boundary(ns, ne, xi, pol)
    a = mp.exp(-4 * mp.pi * x[3] / x[5] * mp.sqrt(ns**2 - xi**2).imag)
    rf, tf = abs(fr[0]) ** 2, abs(fr[1]) ** 2 * fr[3] / fr[2]
    rb, tb = abs(ftr[0]) ** 2, abs(ftr[1]) ** 2 * ftr[3] / ftr[2]
    rx = abs(br[0]) ** 2
    return [rf + tf * tb * rx * a**2 / (1 - rb * rx * a**2)]


def film_rel(name: str, x: tuple[Num, ...], pol: str) -> list[Num]:
    """Evaluate the four film relations."""
    ns = mp.mpc(x[4], x[5])
    xi = x[0] * mp.sin(x[7])
    film = mp.mpc(x[1], x[2])
    r01, t01, f0, _, _, q1 = boundary(mp.mpc(x[0]), film, xi, pol)
    r12, t12, _, fs, _, _ = boundary(film, ns, xi, pol)
    e = mp.exp(2j * mp.pi * x[3] * q1 / x[6])
    den = 1 + r01 * r12 * e**2
    r, t = (r01 + r12 * e**2) / den, t01 * t12 * e / den
    if name == "film_reflection":
        return [r.real, r.imag]
    if name == "film_transmission":
        return [t.real, t.imag]
    if name == "film_reflectance":
        return [abs(r) ** 2]
    return [abs(t) ** 2 * fs / f0]


def extra(name: str, x: tuple[Num, ...], pol: str) -> list[Num]:
    """Evaluate the film, incoherent and rough-extension relations of spec/."""
    if name.startswith("rough_"):
        return rough_rel(name, x, pol)
    if name == "slab_reflectance":
        return slab_rel(x, pol)
    if name.startswith("film_") and name in {
        "film_reflection",
        "film_transmission",
        "film_reflectance",
        "film_transmittance",
    }:
        return film_rel(name, x, pol)
    return simple_rel(name, x)


FILM = [1.1, 1.4, 0.01, 100, 1.5, 0.1, 550, 0.3]
POLED = {
    "fresnel_reflection",
    "fresnel_transmission",
    "interface_reflectance",
    "interface_transmittance",
    "rough_reflection",
    "debye_waller_reflection",
    "rough_transmission",
    "rough_interface_reflectance",
    "film_reflection",
    "film_transmission",
    "film_reflectance",
    "film_transmittance",
    "slab_reflectance",
}
EXTRAS = {
    "rough_transmission": [1.1, 0.02, 1.5, 0.1, 0.3, 550, 2],
    "rough_interface_reflectance": [1.1, 0.02, 1.5, 0.1, 0.3, 550, 2],
    "film_reflection": FILM,
    "film_transmission": FILM,
    "film_reflectance": FILM,
    "film_transmittance": FILM,
    "film_phase_thickness": [1.1, 1.4, 0.01, 100, 550, 0.3],
    "film_extremum_wavelength": [1.0, 2.0, 275, 0.3],
    "film_thickness_from_fringes": [1.0, 2.0, 0.3, 400, 600],
    "internal_transmittance": [1.5, 0.01, 1000, 0.2, 550],
    "cascade_reflectance": [0.04, 0.96, 0.04, 0.96, 0.04, 0.9],
    "cascade_transmittance": [0.96, 0.04, 0.04, 0.96, 0.9],
    "slab_reflectance": [1.1, 1.5, 0.001, 1000, 1.0, 550, 0.3],
}


def vector(xs: list[Num]) -> str:
    """Format a reference vector without losing derivative precision."""
    return ";".join(mp.nstr(v, 40) for v in xs)


def generate() -> str:
    """Return deterministic TSV rows, including independent and linked cases."""
    lines = [
        (
            f"# uncertain_reference.py v1; Python {sys.version.split()[0]}; "
            f"mpmath {mp.__version__}; precision 50 decimal digits; 2026-12-23"
        ),
        "# function component polarization values std_dev rho gradient output_std_dev",
    ]
    cases = [
        ("brewster_angle", [1, 1.5]),
        ("critical_angle", [1.5, 1]),
        ("refraction_angle", [1, 1.5, 0.3]),
        ("tir_phase_shifts", [1.5, 1, 1]),
        ("tir_phase_difference", [1.5, 1, 1]),
        ("penetration_depth", [1.5, 1, 1, 550]),
    ]
    for name in (
        "normal_index",
        "fresnel_reflection",
        "fresnel_transmission",
        "interface_reflectance",
        "interface_transmittance",
        "rough_reflection",
        "debye_waller_reflection",
    ):
        values = (
            [1.5, 0.1, 0.3] if name == "normal_index" else [1.1, 0.02, 1.5, 0.1, 0.3]
        )
        if name in ("rough_reflection", "debye_waller_reflection"):
            values += [550, 2]
        cases.append((name, values))
    cases += list(EXTRAS.items())
    for name, values in cases:
        x = [mp.mpf(str(v)) for v in values]
        for pol in ["S", "P"] if name in POLED else ["S"]:

            def evaluate(*args: Num, name: str = name, pol: str = pol) -> list[Num]:
                if name in EXTRAS:
                    return extra(name, args, pol)
                return (
                    angles(name, args)
                    if name.endswith(("angle", "shifts", "difference", "depth"))
                    else interface(name, args, pol)
                )

            for component in range(len(evaluate(*x))):
                gradient = [
                    mp.diff(
                        lambda z, x=x, i=i, component=component: evaluate(
                            *x[:i], z, *x[i + 1 :]
                        )[component],
                        x[i],
                    )
                    for i in range(len(x))
                ]
                u = [mp.mpf("0.001") for _ in x]
                for rho in [mp.mpf(0), mp.mpf("0.4")]:
                    variance = sum(
                        gradient[i] * gradient[j] * u[i] * u[j] * (1 if i == j else rho)
                        for i in range(len(x))
                        for j in range(len(x))
                    )
                    lines.append(
                        "\t".join(
                            [
                                name,
                                str(component),
                                pol,
                                vector(x),
                                vector(u),
                                str(rho),
                                vector(gradient),
                                mp.nstr(mp.sqrt(variance), 40),
                            ]
                        )
                    )
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    destination = ROOT / "tests/data/uncertain_reference.tsv"
    generated = generate()
    if "--check" in sys.argv:
        if destination.read_text() != generated:
            sys.exit("uncertainty reference differs; run generator")
    else:
        destination.write_text(generated)
