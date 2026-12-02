"""Generate rough-interface O/X references and mirror-derived C8 bounds (version 1.0)."""
import argparse
import importlib.util
import math
import pathlib
import platform
import sys

import mpmath as mp
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("rough_mirror", HERE / "mirror.py")
assert SPEC is not None
assert SPEC.loader is not None
M = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = M
SPEC.loader.exec_module(M)
FUNCTIONS = ["rough_reflection", "debye_waller_reflection", "rough_transmission",
             "rough_interface_reflectance"]
mp.mp.dps = 60

def oracle(fn: int, pol: str, a: list) -> mp.mpc:
    """Route O: high-precision direct complex-square-root Fresnel relations."""
    ni, nt = mp.mpc(*a[:2]), mp.mpc(*a[2:4])
    qi, qt = mp.sqrt(ni**2-a[4]**2), mp.sqrt(nt**2-a[4]**2)
    u, v = (qi, qt) if pol == "s" else (nt**2*qi, ni**2*qt)
    r = (u-v)/(u+v)
    t = 2*qi/(qi+qt) if pol == "s" else 2*ni*nt*qi/(u+v)
    k1, k2 = [2*mp.pi*q/a[5] for q in (qi, qt)]
    e = [(k1*k2)*(-2*a[6]**2), k1**2*(-2*a[6]**2),
         (k1-k2)**2*a[6]**2/2][min(fn, 2) if fn < 3 else 0]
    z = (t if fn == 2 else r)*mp.exp(e)
    return abs(z)**2 if fn == 3 else z

def mirror(fn: int, pol: str, a: list, d: type) -> complex:
    """Own rough extension of the numpy operation-order mirror, no crate calls."""
    a = [d(v) for v in a]
    ni, nt = M.Cx(*a[:2]), M.Cx(*a[2:4])
    r, t = M.fresnel(pol, ni, nt, a[4])
    z = t if fn == 2 else r
    if a[6] != 0:
        k1, k2 = [M.q_of(n, a[4]).scale((d(2)*d(math.pi))/a[5]) for n in (ni, nt)]
        e = ((k1-k2)*(k1-k2)).scale((a[6]*a[6])*d(.5)) if fn == 2 else (
            k1*(k1 if fn == 1 else k2)).scale(-d(2)*(a[6]*a[6]))
        z = z*M.Cx(e.im, -e.re).cis()
    return complex(float(z.norm_sqr()), 0) if fn == 3 else complex(float(z.re), float(z.im))

def route_x(fn: int, pol: str, a: list) -> complex:
    """Independent complex128 cosine-form Fresnel implementation."""
    ni, nt = complex(*a[:2]), complex(*a[2:4])
    ci, ct = [np.sqrt(1-(a[4]/n)**2+0j) for n in (ni, nt)]
    if pol == "s":
        r, t = (ni*ci-nt*ct)/(ni*ci+nt*ct), 2*ni*ci/(ni*ci+nt*ct)
    else:
        r, t = (nt*ci-ni*ct)/(nt*ci+ni*ct), 2*ni*ci/(nt*ci+ni*ct)
    k1, k2 = [2*np.pi*n*c/a[5] for n, c in [(ni, ci), (nt, ct)]]
    e = (k1-k2)**2*a[6]**2/2 if fn == 2 else -2*k1*(k1 if fn == 1 else k2)*a[6]**2
    z = (t if fn == 2 else r)*np.exp(e)
    return complex(abs(z)**2, 0) if fn == 3 else z

def scale(fn: int, pol: str, a: list, o: mp.mpc) -> mp.mpf:
    """C8: complex modulus plus input-weighted derivative moduli."""
    total = abs(o)
    for i, v in enumerate(a):
        if v:
            total += abs(v)*abs(mp.diff(lambda t, i=i: oracle(fn, pol, [*a[:i], t, *a[i+1:]]), v))
    return total

def build(d: type, date: str) -> str:
    """Round inputs first, measure the mirror, then emit references and errors."""
    rows, worst = [], [0.0]*4
    for fn in range(4):
        for pol in ("s", "p"):
            for j in range(32):
                ni, nr, nk = [(1., 1.5, 0.), (1.5, 1., 0.), (1., 3.88, .02), (1., .18, 3.4)][j % 4]
                ar = [ni, 0., nr, nk, ni*math.sin([0., .3, .7, .8, 1.5, .72, .74, 1.2][j//4]),
                      [550., 633.][(j//4) % 2], [0., .5, 2., 10.][(j//4+j) % 4]]
                ar = [float(d(v)) for v in ar]
                am = [mp.mpf(v) for v in ar]
                o = oracle(fn, pol, am)
                sc = scale(fn, pol, am, o)
                mv, x = mirror(fn, pol, ar, d), route_x(fn, pol, ar)
                err = abs(mp.mpc(mv)-o)/(float(np.finfo(d).eps)*sc)
                worst[fn] = max(worst[fn], float(err))
                assert abs(mp.mpc(x)-o) <= mp.mpf("1e-6")*max(sc, 1)
                rows.append((fn, pol, ar, o, sc, x))
    factors = [2**math.ceil(math.log2(max(16, 4*v))) for v in worst]
    def pair(z: mp.mpc, *, digits: bool = False) -> str:
        return ";".join(mp.nstr(v, 30) if digits else repr(float(v)) for v in (mp.re(z), mp.im(z)))
    out = [f"# generator: tools/oracle/gen_rough.py 1.0; date {date}",
           f"# python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}",
           "# O: mpmath 60 digits; args rounded to file type; o nearest binary64; o_dec 30 digits",
           "# scale = |o| + sum |a| |do/da|; bound = k eps scale; eps = 2^-52 or 2^-23",
           "# k = next power of two >= max(16, 4 * max mirror error / (eps scale)) per function",
           f"# mirror errors in eps scale: {worst}",
           "# X: numpy cosine Fresnel; |x-o| <= 1e-6 max(scale,1); |y-x| <= bound + |x-o|",
           "# args: ni.re;ni.im;nt.re;nt.im;xi;wavelength;roughness; complex output: re;im",
           "# variant: s or p; error: InvalidInput:name or -",
           "function\tvariant\targs\terror\to\to_dec\tscale\tk\tx"]
    for fn, pol, ar, o, sc, x in rows:
        out.append("\t".join([FUNCTIONS[fn], pol, ";".join(map(repr, ar)), "-", pair(o),
                              pair(o, digits=True), repr(float(sc)), str(factors[fn]), pair(x)]))
    for name in FUNCTIONS:
        for i, arg in enumerate(["incident", "incident", "transmitted", "transmitted",
                                 "tangential_index", "wavelength", "roughness"]):
            bad_values = [-1., math.inf, math.nan] + ([0.] if i in (0, 2, 5) else [])
            for bad in bad_values:
                ar = [1., 0., 1.5, 0., .5, 550., 2.]
                ar[i] = bad
                if bad < 0:
                    ar[i+1:] = [-1.] * (6-i)
                out.append("\t".join([name, "s", ";".join(map(repr, ar)), f"InvalidInput:{arg}",
                                      "-", "-", "-", "-", "-"]))
    return "\n".join(out)+"\n"

def main() -> None:
    """Write only the two rough data files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    for d, name in [(np.float64, "rough.tsv"), (np.float32, "rough_f32.tsv")]:
        path = HERE.parent.parent / "tests" / "data" / name
        path.write_text(build(d, args.date), encoding="utf-8")

if __name__ == "__main__":
    main()
