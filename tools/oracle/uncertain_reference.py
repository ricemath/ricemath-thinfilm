"""Generate uncertainty references from the optical relations in spec/, at 50 digits.

Independent value definitions: Snell's law, Fresnel boundary equations and roughness
exponentials. mpmath differentiates these definitions; this script does not read Rust.
Run: python3 tools/oracle/uncertain_reference.py
"""

import sys
from pathlib import Path

import mpmath as mp

mp.mp.dps = 50
ROOT = Path(__file__).resolve().parents[2]


def angles(name: str, x: tuple[mp.mpf, ...]) -> list[mp.mpf]:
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


def interface(name: str, x: tuple[mp.mpf, ...], pol: str) -> list[mp.mpf]:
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


def vector(xs: list[mp.mpf]) -> str:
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
        values = [1.5, 0.1, 0.3] if name == "normal_index" else [1.1, 0.02, 1.5, 0.1, 0.3]
        if name in ("rough_reflection", "debye_waller_reflection"):
            values += [550, 2]
        cases.append((name, values))
    for name, values in cases:
        x = [mp.mpf(str(v)) for v in values]
        for pol in ["S", "P"] if len(x) in (5, 7) else ["S"]:

            def evaluate(*args: mp.mpf, name: str = name, pol: str = pol) -> list[mp.mpf]:
                return (
                    angles(name, args)
                    if name.endswith(("angle", "shifts", "difference", "depth"))
                    else interface(name, args, pol)
                )

            for component in range(len(evaluate(*x))):
                gradient = [
                    mp.diff(
                        lambda z, x=x, i=i, component=component: evaluate(*x[:i], z, *x[i + 1 :])[
                            component
                        ],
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
