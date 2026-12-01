"""Generate tests/data/layer_abs.tsv and layer_abs_f32.tsv: the absorptance of each layer.

Route O: mpmath, the tangential fields by Abeles matrices, flux at top less flux at bottom.
Route S: mpmath.quad of Im(eps) |E|^2 over the layer depth. Route X: numpy float64 matrices.
The numpy mirror of the method of src/stack.rs gives the flux terms of the scale and k.
"""

import argparse
import importlib.util
import math
import pathlib
import platform
import sys

import mpmath as mp
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("mirror", HERE / "mirror.py")
M = importlib.util.module_from_spec(SPEC)
sys.modules["mirror"] = M
SPEC.loader.exec_module(M)
NAMES = ["stack_layer_absorptance", "stack_layer_absorptances"]
AIR, GLASS, SILICON, GOLD, SILVER = (1.0, 0.0), (1.5, 0.0), (4.15, 0.044), (0.97, 1.87), (0.05, 3.1)
TIO2, SIO2, MGF2 = (2.4, 0.0), (1.46, 0.0), (1.38, 0.0)
FIVE = [*MGF2, 99.6, *SILICON, 30.0, *TIO2, 57.3, *GOLD, 15.0, *SIO2, 90.0]
# ambient, layers, substrate, wavelength, angle
CASES = [
    [1.0, *TIO2, 57.3, *MGF2, 99.6, *GLASS, 550.0, 0.0],
    [1.0, *TIO2, 57.3, *SILVER, 25.0, *GOLD, 480.0, 1.3],
    [1.0, *SIO2, 80.0, *GOLD, 20.0, *SIO2, 80.0, *GLASS, 550.0, 0.5],
    [1.0, *SILVER, 40.0, *SIO2, 120.0, *SILVER, 20.0, *GLASS, 633.0, 1.2],
    [1.0, *SIO2, 80.0, *GOLD, 3000.0, *SIO2, 80.0, *SILICON, 480.0, 1.3],
    [1.0, 1.7, 0.002, 1500.0, *TIO2, 300.0, *SIO2, 25000.0, *GLASS, 550.0, 0.0],
    [1.0, *FIVE, *GLASS, 550.0, 1.5],
    [1.0, *FIVE, *SILICON, 700.0, 0.3],
    [1.5, *AIR, 100.0, *SILVER, 30.0, *GLASS, 550.0, 0.9],
    [1.0, *SIO2, 0.0, *GOLD, 1e-6, *GLASS, 550.0, 0.3],
]
BASE = [1.0, *TIO2, 57.3, *MGF2, 99.6, *GLASS, 550.0, 0.3]
BAD = [(0, 0.0, "ambient"), (0, math.nan, "ambient"), (1, 0.0, "layers"), (3, -1.0, "layers"),
       (7, 0.0, "substrate"), (9, 0.0, "wavelength"), (10, 1.6, "angle"), (10, -0.1, "angle")]


def split(a: list) -> tuple:
    """Split the arguments: ambient, [(re, im, d)], (re, im) substrate, wavelength, angle."""
    return a[0], [a[i:i + 3] for i in range(1, len(a) - 4, 3)], a[-4:-2], a[-2], a[-1]


def fields(lib: object, pol: str, a: list, j: int) -> tuple:
    """Return eta0, |eta0 B + C|^2, field(z) in layer j, xi, eps_j, k0 and d_j (lib: mp or np)."""
    cplx = mp.mpc if lib is mp else np.complex128
    n0, layers, sub, lam, th = split(a)
    xi = n0 * lib.sin(th)

    def q_eta(n: object) -> tuple:
        q = lib.sqrt(n * n - xi * xi)
        if q.imag < 0 or (q.imag == 0 and q.real < 0):
            q = -q
        return q, (q if pol == "s" else n * n / q)

    def up(re: float, im: float, d: float, v: tuple) -> tuple:
        q, eta = q_eta(cplx(re, im))
        delta = 2 * lib.pi * d * q / lam
        c, s = lib.cos(delta), -1j * lib.sin(delta)
        return c * v[0] + s / eta * v[1], s * eta * v[0] + c * v[1]

    bottom = (cplx(1), q_eta(cplx(*sub))[1])
    for layer in reversed(layers[j + 1:]):
        bottom = up(*layer, bottom)
    re, im, d = layers[j]

    def field(z: float) -> tuple:
        return up(re, im, d - z, bottom)

    top = field(0)
    for layer in reversed(layers[:j]):
        top = up(*layer, top)
    eta0 = q_eta(cplx(n0))[1].real
    return eta0, abs(eta0 * top[0] + top[1]) ** 2, field, xi, cplx(re, im) ** 2, 2 * lib.pi / lam, d


def matrix(lib: object, pol: str, a: list, j: int) -> object:
    """Return A_j as the flux at the top less the flux at the bottom (routes O and X)."""
    eta0, norm, field, *_, d = fields(lib, pol, a, j)
    (b0, c0), (b1, c1) = field(0), field(d)
    return 4 * eta0 * (b0 * c0.conjugate() - b1 * c1.conjugate()).real / norm


def integral(pol: str, a: list, j: int) -> mp.mpf:
    """Return A_j by quadrature of the absorbed power density (route S)."""
    eta0, norm, field, xi, eps, k0, d = fields(mp, pol, a, j)
    if eps.imag == 0 or d == 0:
        return mp.mpf(0)

    def density(z: mp.mpf) -> mp.mpf:
        b, c = field(z)
        return abs(b) ** 2 + (0 if pol == "s" else abs(xi * c / eps) ** 2)

    pieces = 2 + int(2 * d * mp.sqrt(abs(eps)) / a[-2])
    total = mp.quad(density, mp.linspace(0, d, pieces + 1))
    return 4 * eta0 * k0 * eps.imag * total / norm


def mirror(d: type, pol: str, a: list[float], j: int) -> tuple[float, float]:
    """Return (A_j, flux terms) by the method of src/stack.rs in the type d."""
    n0, layers, sub, lam, th = split([d(v) for v in a])
    xi = n0 * np.sin(th)
    idx = [M.real(d, n0)] + [M.Cx(re, im) for re, im, _ in layers] + [M.Cx(*sub)]
    g = M.fresnel(pol, idx[-2], idx[-1], xi)[0]
    for i in range(len(layers) - 1, -1, -1):
        n = idx[i + 1]
        e1 = M.q_of(n, xi).scale(M.two_pi(d) * (layers[i][2] / lam)).cis()
        r, t = M.fresnel(pol, idx[i], n, xi)
        x = g * (e1 * e1)
        den = M.one(d) + r * x
        if i == j:
            below, phase, carried, top = g, e1, x, t / den
        elif i < j:
            top = top * ((t * e1) / den)
        g = (r + x) / den
    n = idx[j + 1]
    q = M.q_of(n, xi)
    w = q if pol == "s" else (n * q.conj()) / n.conj()
    incoming = M.flux(pol, idx[0], M.q_of(idx[0], xi))
    ends, terms = [], d(0)
    for f, b in [(top, carried * top), (top * phase, below * (top * phase))]:
        waves = f.norm_sqr() - b.norm_sqr()
        cross = (b * f.conj()).im
        two = d(2) * (w.im * cross)
        ends.append((w.re * waves + two if pol == "s" else w.re * waves - two) / incoming)
        terms += (abs(w.re) * (f.norm_sqr() + b.norm_sqr()) + abs(two)) / incoming
    return float(ends[0] - ends[1]), float(terms)


def value_row(d: type, pol: str, a: list[float], j: int) -> tuple | None:
    """Return (o, scale, x, mirror error in eps * scale), or None below the normal range."""
    info = np.finfo(d)
    am = [mp.mpf(v) for v in a]
    lossless = a[3 * j + 2] == 0 or a[3 * j + 3] == 0
    o, s = matrix(mp, pol, am, j), integral(pol, am, j)
    got, terms = mirror(d, pol, a, j)
    if lossless:
        if abs(o) > mp.mpf(10) ** -45:
            msg = f"lossless layer absorbs: {pol} {a} {j} {o}"
            raise SystemExit(msg)
        o = mp.mpf(0)
    scale = abs(o) + terms
    for i, v in enumerate(am):
        if v == 0:
            continue
        h = v * mp.mpf(10) ** -50
        hi, lo = (matrix(mp, pol, [*am[:i], v + e, *am[i + 1:]], j) for e in (h, -h))
        scale += abs(v * (hi - lo) / (2 * h))
    if abs(o - s) > mp.mpf(10) ** -30 * scale + mp.mpf(10) ** -80:
        msg = f"routes O and S differ: {pol} {a} {j} {o} {s}"
        raise SystemExit(msg)
    if scale < float(info.tiny) / float(info.eps) or 0 < abs(o) < float(info.tiny):
        return None
    with np.errstate(all="ignore"):
        x = float(matrix(np, pol, [np.float64(v) for v in a], j))
    if not (math.isfinite(x) and abs(x - float(o)) <= 1e-6 * max(float(scale), 1.0)):
        x = None
    return o, float(scale), x, float(abs(got - o) / (float(info.eps) * scale))


def write(d: type, name: str, date: str) -> None:
    """Write one data file."""
    def line(fname: str, variant: str, a: list[float], *rest: str) -> str:
        return "\t".join([fname, variant, ";".join(repr(v) for v in a), *rest])

    rows, dropped = [], 0
    for case in CASES:
        a = [float(d(v)) for v in case]
        for j in range((len(a) - 5) // 3):
            for pol in "sp":
                row = value_row(d, pol, a, j)
                if row is None:
                    dropped += 1
                else:
                    rows.append((f"{pol}.{j}", a, row))
    worst = max(row[3] for _, _, row in rows)
    k = 16
    while k < 4 * worst:
        k *= 2
    out = []
    for fname in NAMES:
        for variant, a, (o, scale, x, _) in rows:
            out.append(line(fname, variant, a, "-", repr(float(o)), mp.nstr(o, 30), repr(scale),
                            str(k), "-" if x is None else repr(x)))
        bad = [("s.0", [*BASE[:i], v, *BASE[i + 1:]], why) for i, v, why in BAD]
        if fname == NAMES[0]:
            bad += [("s.2", BASE, "layer"), ("p.7", BASE, "layer")]
        out += [line(fname, variant, [float(d(v)) for v in a], f"InvalidInput:{why}", *["-"] * 5)
                for variant, a, why in bad]
    head = [
        (f"# generator: tools/oracle/gen_layer_abs.py; python {platform.python_version()};"
         f" mpmath {mp.__version__}; numpy {np.__version__}; date {date}"),
        (f"# file: {d.__name__} values; {len(out)} rows; route O: Abeles matrices, mpmath"
         f" {mp.mp.dps} digits; route S: quad of Im(eps) |E|^2; |o - s| <= 1e-30 scale + 1e-80"),
        "# variant: polarization.layer; args as values.tsv (the layer number is in the variant)",
        ("# route O check: |y - o| <= k * eps * scale; scale: |o| + the sum of the flux terms at"
         " top and bottom + sum of |a do/da| (PLAN.md C8)"),
        "# x: numpy float64 transfer matrix; check |y - x| <= k * eps * scale + |x - o|",
        f"# largest mirror error {worst:.1f}; rows below the normal range, not written: {dropped}",
        "function\tvariant\targs\terror\to\to_dec\tscale\tk\tx",
    ]
    path = HERE.parent.parent / "tests" / "data" / name
    path.parent.mkdir(exist_ok=True)
    path.write_text("\n".join(head + out) + "\n", encoding="utf-8")
    print(f"{name}: {len(rows)} value rows per function, {len(out)} rows, k {k},"
          f" mirror {worst:.1f}, dropped {dropped}")


def main() -> None:
    """Write both data files."""
    p = argparse.ArgumentParser()
    p.add_argument("--date", required=True)
    date = p.parse_args().date
    mp.mp.dps = 60
    write(np.float64, "layer_abs.tsv", date)
    write(np.float32, "layer_abs_f32.tsv", date)


if __name__ == "__main__":
    main()
