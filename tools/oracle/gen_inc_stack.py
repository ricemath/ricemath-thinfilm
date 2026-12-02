"""Generate incoherent stack data: mpmath cascade O and scaled numpy intensity matrices X."""
import argparse
import importlib.util
import itertools
import pathlib
import platform

import numpy as np

mp = importlib.import_module("mpmath")

HERE = pathlib.Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("formulas", HERE / "formulas.py")
if SPEC is None or SPEC.loader is None:
    msg = "Cannot load the oracle formulas module"
    raise ImportError(msg)
F = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(F)
NAMES = ["incoherent_stack_" + s for s in ("reflectance", "transmittance", "absorptance")]
GLASS, SI, WEAK, AIR = [1.5, 0, 3e6], [4.15, 0.044, 5e5], [1.5, 1e-6, 3e6], [1, 0, 1e6]
CASES = [([], 0), ([GLASS], 0.5), ([SI], 1.2), ([GLASS, WEAK], 0),
         ([WEAK, AIR, GLASS], 0.5), ([GLASS, AIR, WEAK, SI], 1.2)]


def evaluate(pol: str, args: list, *, matrix: bool) -> tuple:
    """Use independent surface algebra and top-down matrices for X; formulas.py for O."""
    lib = np if matrix else mp
    n0, ne, lam, angle = args[0], args[-3], args[-2], args[-1]
    layers = [args[i:i+3] for i in range(1, len(args)-3, 3)]
    cx = complex if matrix else mp.mpc
    indices = [cx(n0)] + [cx(r, k) for r, k, _ in layers] + [cx(ne)]
    xi = n0 * lib.sin(angle)

    surfaces = []
    for above, below in itertools.pairwise(indices):
        terms = []
        for ni, nt in ((above, below), (below, above)):
            if matrix:
                qi, qt = np.sqrt(ni*ni-xi*xi), np.sqrt(nt*nt-xi*xi)
                u, v = (qi, qt) if pol == "s" else (nt*qi/ni, ni*qt/nt)
                r, t = (u-v)/(u+v), 2*qi/(u+v)
                fi, ft = (qi.real, qt.real) if pol == "s" else (
                    (ni*qi.conjugate()/ni.conjugate()).real,
                    (nt*qt.conjugate()/nt.conjugate()).real)
                terms.append((abs(r)**2, abs(t)**2*ft/fi))
            else:
                qs = F.q_o(ni, xi), F.q_o(nt, xi)
                terms.append((abs(F.r_o(pol, ni, nt, xi))**2, F.power_t(
                    pol, F.t_o(pol, ni, nt, xi), ni, nt, qs)))
        surfaces.append(terms)
    attenuation = [np.exp(-4*np.pi*d*np.sqrt(complex(r, k)**2-xi**2).imag/lam)
                   if matrix else F.internal_o(pol, [r, k, d, xi, lam])
                   for r, k, d in layers]
    if matrix:
        product, scale = np.eye(2), 1.0
        for i, ((rf, tf), (rb, tb)) in enumerate(surfaces):
            product = product @ np.array([[1, -rb], [rf, tf*tb-rf*rb]])
            scale *= tf
            if i < len(layers):
                att = attenuation[i]
                product = product @ np.diag([1, att*att])
                scale *= att
            norm = np.max(np.abs(product))
            product, scale = product/norm, scale/norm
        r, t = product[1, 0]/product[0, 0], scale/product[0, 0]
    else:
        r, t = surfaces[-1][0]
        for i in reversed(range(len(layers))):
            (rf, tf), (rb, tb) = surfaces[i]
            att = attenuation[i]
            den = 1-rb*r*att*att
            r, t = rf+tf*tb*r*att*att/den, tf*t*att/den
    return r, t, 1-r-t


def main() -> None:
    """Round inputs to each target type before calculating the independent references."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        rows = [(f"# gen_inc_stack.py v1; date {date}; Python {platform.python_version()}; "
                f"mpmath {mp.__version__}; numpy {np.__version__}; 60 digits"),
                "# Bound: 128 eps (1+abs(O)); X uses scaled top-down intensity matrices.",
                "function\tvariant\targs\terror\to\to_dec\tscale\tk\tx"]
        for case, (layers, angle) in enumerate(CASES):
            args = [1.0, *itertools.chain.from_iterable(layers), 1.3, 550.0, angle]
            for pol in ("s", "p"):
                rounded = [float(dtype(v)) for v in args]
                oracle = evaluate(pol, list(map(mp.mpf, rounded)), matrix=False)
                cross = evaluate(pol, rounded, matrix=True)
                name, o, x = list(zip(NAMES, oracle, cross, strict=True))[case % 3]
                fields = [name, pol, ";".join(map(repr, rounded)), "-", repr(float(o)),
                          mp.nstr(o, 65), repr(1+abs(float(o))), "128", repr(float(x))]
                rows.append("\t".join(fields))
            bad = [1.0, *GLASS, 1.3, 550.0, 0.5]
            pos, val, error = [(0, 0, "ambient"), (1, 0, "layers"), (3, -1, "layers"),
                               (4, 0, "exit"), (5, 0, "wavelength"), (6, -1, "angle")][case]
            bad[pos] = val
            rows.append("\t".join([NAMES[case % 3], "s", ";".join(map(str, bad)),
                                    "InvalidInput:"+error, "-", "-", "-", "-", "-"]))
        (HERE.parents[1]/"tests"/"data"/f"inc_stack{suffix}.tsv").write_text(
            "\n".join(rows)+"\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60):
        main()
