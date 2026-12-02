"""Generate ellipsometry O/X data, version 1.0, without calling the crate."""
import argparse
import importlib.util
import math
import pathlib
import platform
from functools import partial

import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("formulas", HERE / "formulas.py")
assert SPEC is not None
assert SPEC.loader is not None
F = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(F)
mp = F.mp
NAMES = ("stack_ellipsometric_angles", "rho_from_angles", "ellipsometric_nsc",
         "pseudo_dielectric_from_angles")
def oracle(fn: int, component: int, *a: mp.mpf) -> mp.mpf:
    """Route O: transfer matrix, trigonometric definitions and two-phase inversion."""
    if fn == 0:
        rho = F.matrix_rt("p", list(a))[0] / F.matrix_rt("s", list(a))[0]
        return (mp.atan(abs(rho)), mp.arg(rho))[component]
    p, d = a[:2]
    rho = mp.tan(p)*mp.exp(mp.j*d)
    if fn == 2:
        return (mp.cos(2*p), mp.sin(2*p)*mp.cos(d), mp.sin(2*p)*mp.sin(d))[component]
    z = rho if fn == 1 else a[2]**2*mp.sin(a[3])**2*(
        1+mp.tan(a[3])**2*((1-rho)/(1+rho))**2)
    return F.part(z, ("re", "im")[component])
if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    with mp.workdps(60):
        stacks = [[1., 1.46, 0., d, 3.88, .02, 633., math.radians(70)]
                  for d in (0., 2., 25., 100.)]
        stacks += [[1., 1.46, 0., 25., 2.1, 0., 40., 3.88, .02, 633., 1.2],
                   [1., .18, 3.4, 20., 1.5, 0., 633., 1.2]]
        for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
            rows = [f"# gen_ellips2.py 1.0; date {date}; Python {platform.python_version()}",
                    f"# mpmath {mp.__version__} 60 digits; numpy {np.__version__} float64 X",
                    "# scale=max(|o|+sum |a do/da|); eps=2^-52/2^-23; bound=64 eps scale",
                    "function\targs\terror\to\tscale\tk\tx"]
            for fn in range(4):
                cases = stacks if fn == 0 else [[p, d]+([1., 1.2] if fn == 3 else [])
                                               for p, d in (
                                                   (0., 0.), (.2, -2.), (.7, 0.), (1.4, 2.))]
                for case in cases:
                    a = [float(dtype(v)) for v in case]
                    am = [mp.mpf(v) for v in a]
                    o = [oracle(fn, j, *am) for j in range(3 if fn == 2 else 2)]
                    # Route X reuses the independent numpy stack matrix evaluator.
                    if fn == 0:
                        reflection = F.ROUTE_X["stack_reflection"]
                        rp, rs = [complex(reflection(p+".re", a), reflection(p+".im", a))
                                  for p in ("p", "s")]
                        ratio = rp / rs
                        x = [np.arctan(abs(ratio)), np.angle(ratio)]
                    else:
                        ratio = np.tan(a[0])*np.exp(1j*a[1])
                        if fn == 2:
                            m = 1+abs(ratio)**2
                            x = [(2-m)/m, 2*ratio.real/m, 2*ratio.imag/m]
                        else:
                            z = ratio if fn == 1 else a[2]**2*np.sin(a[3])**2*(
                                1+np.tan(a[3])**2*((1-ratio)/(1+ratio))**2)
                            x = [z.real, z.imag]
                    scales = [abs(v) for v in o]
                    for i, v in enumerate(am):
                        if v:
                            order = tuple(int(i == j) for j in range(len(am)))
                            for j in range(len(o)):
                                derivative = mp.diff(partial(oracle, fn, j), tuple(am), order)
                                scales[j] += abs(v*derivative)
                    scale = max(scales)
                    assert all(abs(xx-oo) <= mp.mpf("1e-6")*max(scale, 1)
                               for oo, xx in zip(o, x, strict=True))
                    rows.append("\t".join([NAMES[fn], ";".join(map(repr, a)), "-",
                                          ";".join(map(str, o)),
                                          str(scale), "64",
                                          ";".join(map(str, x))]))
            errors = [(1, [-1., math.nan], "psi"), (1, [.2, math.inf], "delta"),
                      (2, [math.pi/2, 0.], "psi"),
                      (3, [math.nan, 0., 1., 1.2], "psi"),
                      (0, [0., 3.88, .02, 633., 1.2], "ambient"),
                      (3, [.2, .3, 0., 1.2], "ambient"), (3, [.2, .3, 1., 0.], "angle")]
            for fn, a, error in errors:
                rows.append("\t".join([NAMES[fn], ";".join(repr(float(dtype(v))) for v in a),
                                      f"InvalidInput:{error}", "-", "-", "-", "-"]))
            (HERE.parent.parent / "tests" / "data" / f"ellips2{suffix}.tsv").write_text(
                "\n".join(rows)+"\n", encoding="utf-8")
