"""Fresh oracle points of SVERIF-2: inputs that are not in tests/fixtures/.

Run from the repository root with an oracle Python (mpmath and numpy):

    python3 -I tools/sverif/fresh_points.py --date YYYY-MM-DD [--upstream-src PATH]

Writes tests/sverif/generated/fresh_points.tsv. The oracle value is route O of
tools/oracle (imported, not changed). A point whose arguments equal a fixture row after
rounding to f32 or f64 is dropped. No reference value is typed here.
"""

import argparse
import importlib.util
import pathlib
import struct
import sys
import types

try:
    import mpmath as mp
except ImportError:
    mp = None

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
ORACLE = ROOT / "tools" / "oracle"
FIX = ROOT / "tests" / "fixtures"
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"

# Fresh arguments per function: main range, near a range end, each side of a regime change.
# The interface functions take the tangential index n1 sin(theta) as last argument; the
# critical value for n1 = 1.5, n2 = 1.0 is 1.0 (n1 sin(theta) = n2).
N1, N2 = [1.0, 0.0], [1.52, 0.0]
ABS = [2.31, 0.043]
POINTS = {
    "fresnel_reflection": [
        [*N1, *N2, 0.4137],
        [*N1, *ABS, 0.99973],
        [1.5, 0.0, 1.0, 0.0, 0.9993],
        [1.5, 0.0, 1.0, 0.0, 1.0007],
        [*N1, *N2, 1e-4],
    ],
    "fresnel_transmission": [
        [*N1, *N2, 0.4137],
        [*N1, *ABS, 0.99973],
        [1.5, 0.0, 1.0, 0.0, 0.9993],
    ],
    "interface_reflectance": [
        [*N1, *N2, 0.4137],
        [*N1, *ABS, 0.99973],
        [1.5, 0.0, 1.0, 0.0, 0.9993],
        [1.5, 0.0, 1.0, 0.0, 1.0007],
    ],
    "interface_transmittance": [
        [*N1, *N2, 0.4137],
        [*N1, *ABS, 0.99973],
        [1.5, 0.0, 1.0, 0.0, 1.0007],
    ],
    "film_reflectance": [
        [1.0, 1.38, 0.0, 99.1, 1.52, 0.0, 547.0, 0.3141],
        [1.0, 2.3, 0.1, 61.3, 3.9, 0.02, 633.0, 1.5],
        [1.0, 1.38, 0.0, 1e-3, 1.52, 0.0, 547.0, 0.3141],
    ],
    "film_transmittance": [
        [1.0, 1.38, 0.0, 99.1, 1.52, 0.0, 547.0, 0.3141],
        [1.0, 2.3, 0.1, 61.3, 3.9, 0.02, 633.0, 1.5],
    ],
    "brewster_angle": [[1.0, 1.4713], [1.33, 2.417], [2.9, 1.0001]],
    "critical_angle": [[1.5, 1.0], [2.417, 1.3301], [1.5, 1.4999]],
    "refraction_angle": [[1.0, 1.5, 0.6101], [1.5, 1.0, 0.7291], [1.5, 1.0, 0.7303]],
    "bragg_bandwidth": [[2.35, 1.38], [1.9, 1.7], [3.5, 1.1]],
}


def load(name: str) -> types.ModuleType:
    """Load a module of tools/oracle by path, without changing it."""
    spec = importlib.util.spec_from_file_location(name, ORACLE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def fixture_keys() -> set[tuple]:
    """Return (function, rounded args) of every fixture row, for f64 and f32."""
    keys = set()
    for name in ("values.tsv", "values_f32.tsv"):
        for line in (FIX / name).read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            f = line.split("\t")
            if f[2] == "-":
                continue
            a = [float(v) for v in f[2].split(";")]
            keys.add((f[0], tuple(a)))
            keys.add(
                (f[0], tuple(struct.unpack("f", struct.pack("f", v))[0] for v in a))
            )
    return keys


def main() -> int:
    """Write the tsv; return the exit code."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--upstream-src", default=None)
    opt = ap.parse_args()
    sys.path.insert(0, str(ORACLE))
    if mp is None:
        print("SKIPPED: mpmath is not installed", file=sys.stderr)
        return 2
    gf = load("gen_fixtures")
    specs = gf.build_specs()
    known = fixture_keys()
    rows = []
    for fn, pts in POINTS.items():
        for a in pts:
            f32 = tuple(struct.unpack("f", struct.pack("f", v))[0] for v in a)
            if (fn, tuple(a)) in known or (fn, f32) in known:
                continue
            for v in specs[fn].variants:
                o = specs[fn].o(v, [mp.mpf(x) for x in a])
                rows.append([fn, v, ";".join(repr(x) for x in a), mp.nstr(o, 17), "-"])
    up = "none" if opt.upstream_src is None else "given"
    head = (
        f"# generator: tools/sverif/fresh_points.py {opt.date} mpmath {mp.__version__} "
        f"upstream {up}\n"
    )
    OUT.write_text(
        head
        + "function\tvariant\targs\to\tupstream\n"
        + "".join("\t".join(r) + "\n" for r in rows)
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
