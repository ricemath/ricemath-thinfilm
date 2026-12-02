"""Generate depth profiles: Abeles fields (O), differentiated flux (S), numpy matrices (X)."""
import argparse
import importlib.util
import math
import pathlib
import platform
from types import ModuleType

import numpy as np

SPEC = importlib.util.spec_from_file_location(
    "gen_layer_abs", pathlib.Path(__file__).with_name("gen_layer_abs.py")
)
if SPEC is None or SPEC.loader is None:
    msg = "Cannot load the layer absorptance oracle"
    raise ImportError(msg)
G = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(G)
mp = G.mp
def matrix(
    lib: ModuleType, pol: str, a: list, position: tuple, *, density: bool
) -> mp.mpf | np.float64:
    """Independent tangential fields and local dissipated power."""
    j, z = position
    eta, norm, field, xi, eps, k0, _ = G.fields(lib, pol, a, j)
    b, c = field(z)
    if density:
        electric = abs(b)**2 + (0 if pol == "s" else abs(xi*c/eps)**2)
        return 4 * eta * k0 * eps.imag * electric / norm
    return 4 * eta * (b * c.conjugate()).real / norm
def mirror(d: type, pol: str, a: list, position: tuple, *, density: bool) -> tuple:
    """Numpy mirror of stable amplitudes and analytic flux derivative."""
    j, z = position
    M = G.M
    n0, layers, sub, lam, th = G.split([d(v) for v in a])
    xi = n0 * np.sin(th)
    idx = [M.real(d, n0)] + [M.Cx(re, im) for re, im, _ in layers] + [M.Cx(*sub)]
    if not 0 <= j < len(layers):
        msg = "Layer index out of range"
        raise ValueError(msg)
    top = below = phase = M.one(d)
    g = M.fresnel(pol, idx[-2], idx[-1], xi)[0]
    for i in range(len(layers) - 1, -1, -1):
        e = M.q_of(idx[i + 1], xi).scale(M.two_pi(d) * (layers[i][2] / lam)).cis()
        r, t = M.fresnel(pol, idx[i], idx[i + 1], xi)
        x = g * (e * e)
        den = M.one(d) + r * x
        if i == j:
            below, phase, top = g, e, t / den
        elif i < j:
            top = top * ((t * e) / den)
        g = (r + x) / den
    n, q = idx[j + 1], M.q_of(idx[j + 1], xi)
    k = q.scale(M.two_pi(d) / lam)
    f = top * k.scale(d(z)).cis()
    b = (below * (top * phase)) * k.scale(layers[j][2] - d(z)).cis()
    w = q if pol == "s" else (n * q.conj()) / n.conj()
    incoming = M.flux(pol, idx[0], M.q_of(idx[0], xi))
    sign = d(1 if pol == "s" else -1)
    if density:
        base = d(2) * k.im * w.re * (f.norm_sqr() + b.norm_sqr())
        cross = d(4) * k.re * w.im * (b * f.conj()).re
    else:
        base = w.re * (f.norm_sqr() - b.norm_sqr())
        cross = d(2) * w.im * (b * f.conj()).im
    return float((base + sign * cross) / incoming), float((abs(base) + abs(cross)) / incoming)
def value_row(d: type, pol: str, a: list, position: tuple, *, density: bool) -> tuple | None:
    """Measure one reference, its sensitivity and mirror error."""
    j, z = position
    am = [mp.mpf(v) for v in a]
    info = np.finfo(d)
    o = matrix(mp, pol, am, (j, mp.mpf(z)), density=density)
    if density:
        s = -mp.diff(lambda t: matrix(mp, pol, am, (j, t), density=False), mp.mpf(z))
        assert abs(o - s) < mp.mpf("1e-45") * (1 + abs(o))
    got, terms = mirror(d, pol, a, (j, z), density=density)
    scale = abs(o) + terms
    for i, v in enumerate([*am, mp.mpf(z)]):
        if not v:
            continue
        h = v * mp.mpf("1e-50")
        args = [*am, mp.mpf(z)]
        hi, lo = (
            matrix(mp, pol, [*args[:i], v + e, *args[i + 1:-1]],
                   (j, args[-1]), density=density)
            if i < len(am) else matrix(mp, pol, am, (j, v + e), density=density)
            for e in (h, -h)
        )
        scale += abs(v * (hi - lo) / (2 * h))
    if scale < float(info.tiny) / float(info.eps) or 0 < abs(o) < float(info.tiny):
        return None
    x = float(matrix(np, pol, [np.float64(v) for v in a], (j, z), density=density))
    if not math.isfinite(x):
        x = None
    error = float(abs(got - o) / (float(info.eps) * scale))
    return density, f"{pol}.{j}", [*a, z], o, float(scale), x, error
def write(d: type, date: str) -> None:
    """Measure condition scales and mirror errors, then write the reference rows."""
    rows = []
    for case in G.CASES:
        a = [float(d(v)) for v in case]
        for j, (_, _, thickness) in enumerate(G.split(a)[1]):
            for fraction in (0, 1 / 3, 1 / 2, 1):
                z = float(d(thickness * fraction))
                for pol in "sp":
                    for density in (False, True):
                        row = value_row(d, pol, a, (j, z), density=density)
                        if row is not None:
                            rows.append(row)
    k = 16
    while k < 4 * max(r[-1] for r in rows):
        k *= 2
    names, lines = ["stack_flux_at", "stack_absorption_density"], []
    for density, variant, a, o, scale, x, _ in rows:
        lines.append([names[density], variant, a, "-", repr(float(o)), mp.nstr(o, 30),
                      repr(scale), str(k), "-" if x is None else repr(x)])
    for name in names:
        bad = [("s.0", [*G.BASE[:i], v, *G.BASE[i + 1 :], 0.0], why) for i, v, why in G.BAD]
        bad += [("s.2", [*G.BASE, 0.0], "layer")]
        bad += [("p.0", [*G.BASE, z], "depth") for z in (-1.0, 58.0, math.nan, math.inf)]
        lines += [[name, v, a, "InvalidInput:" + why, *["-"] * 5] for v, a, why in bad]
    header = [
        (
            f"# generator: tools/oracle/gen_profile.py v1; Python {platform.python_version()};"
            f" mpmath {mp.__version__}; numpy {np.__version__}; date {date}"
        ),
        "# O: Abeles fields, 60 digits; S: -mpmath.diff(flux); X: numpy float64; pol.layer",
        "# |y-o| <= k eps scale; scale = |o| + terms + sum |a do/da| (depth too); k >= 4 error",
        "# |y-x| <= k eps scale + |x-o|; subnormals omitted; args rounded to target type",
        "function\tvariant\targs\terror\to\to_dec\tscale\tk\tx",
    ]
    name = "profile.tsv" if d is np.float64 else "profile_f32.tsv"
    path = G.HERE.parent.parent / "tests" / "data" / name
    body = ["\t".join([*r[:2], ";".join(map(repr, r[2])), *r[3:]]) for r in lines]
    path.write_text("\n".join(header + body) + "\n")
    print(path.name, len(rows), "values; k", k)
if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    with mp.workdps(60):
        write(np.float64, date)
        write(np.float32, date)
