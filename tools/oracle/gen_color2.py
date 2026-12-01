"""Write tests/data/color2.tsv and color2_f32.tsv (inverse CIELAB, LCh, Delta E 76, CIEDE2000).

Run from the repository root with the oracle Python (mpmath and numpy):

    nice -n 10 <python> -I tools/oracle/gen_color2.py --date YYYY-MM-DD

Route O: mpmath at 60 digits. Route S: a second form (CIEDE2000 in degrees, the inverse as a
root of cielab, the hue by a half-angle form). Route X: numpy float64. Scale and k as C8 of
PLAN.md, from the float mirror in this file (same type). Stops when O and S differ.
"""

import argparse
import math
import pathlib
import platform
import random

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
VERSION = "1.0"
mp.mp.dps = 60
COLUMNS = ["function", "variant", "args", "error", "o", "o_dec", "scale", "k", "x"]
NAN, INF = float("nan"), float("inf")
D65 = [95.047, 100.0, 108.883]
WHITES = [D65, [96.422, 100.0, 82.521], [100.0, 100.0, 100.0], [0.9505, 1.0, 1.089]]
VARIANTS = {
    "xyz_from_cielab": ["x", "y", "z"],
    "cielch": ["l", "c", "h"],
    "delta_e76": ["v"],
    "delta_e2000": ["v"],
}
D3, KAPPA = mp.mpf(216) / 24389, mp.mpf(6) / 29


# ---- route O ---------------------------------------------------------------------------------


def _finv(f: mp.mpf) -> mp.mpf:
    return f**3 if f > KAPPA else 3 * KAPPA**2 * (f - mp.mpf(4) / 29)


def xyz_o(v: str, a: list[mp.mpf]) -> mp.mpf:
    """Return the inverse of cielab (closed form)."""
    fy = (a[0] + 16) / 116
    f = {"x": fy + a[1] / 500, "y": fy, "z": fy - a[2] / 200}[v]
    return a["xyz".index(v) + 3] * _finv(f)


def _hue(b: mp.mpf, a: mp.mpf) -> mp.mpf:
    h = mp.atan2(b, a)
    return h + 2 * mp.pi if h < 0 else h


def lch_o(v: str, a: list[mp.mpf]) -> mp.mpf:
    """Return L, C or h of LCh."""
    return {"l": a[0], "c": mp.hypot(a[1], a[2]), "h": _hue(a[2], a[1])}[v]


def de76_o(_v: str, a: list[mp.mpf]) -> mp.mpf:
    """Return Delta E 1976."""
    return mp.sqrt(mp.fsum((a[i + 3] - a[i]) ** 2 for i in range(3)))


def de2000_o(_v: str, a: list[mp.mpf]) -> mp.mpf:
    """Return CIEDE2000 (angles in radians)."""
    (l1, a1, b1), (l2, a2, b2) = a[:3], a[3:]
    cm7 = ((mp.hypot(a1, b1) + mp.hypot(a2, b2)) / 2) ** 7
    g = (1 - mp.sqrt(cm7 / (cm7 + mp.mpf(25) ** 7))) / 2
    ap1, ap2 = a1 * (1 + g), a2 * (1 + g)
    c1, c2 = mp.hypot(ap1, b1), mp.hypot(ap2, b2)
    h1, h2 = _hue(b1, ap1), _hue(b2, ap2)
    zero = c1 * c2 == 0
    dh = h2 - h1
    dh = dh - 2 * mp.pi if dh > mp.pi else dh + 2 * mp.pi if dh < -mp.pi else dh
    dh = mp.mpf(0) if zero else dh
    dhh = 2 * mp.sqrt(c1 * c2) * mp.sin(dh / 2)
    lm, cm = (l1 + l2) / 2, (c1 + c2) / 2
    if zero:
        hm = h1 + h2
    elif abs(h1 - h2) <= mp.pi:
        hm = (h1 + h2) / 2
    else:
        hm = (h1 + h2 + (2 if h1 + h2 < 2 * mp.pi else -2) * mp.pi) / 2
    d = mp.pi / 180
    t = (
        1
        - mp.mpf("0.17") * mp.cos(hm - 30 * d)
        + mp.mpf("0.24") * mp.cos(2 * hm)
        + mp.mpf("0.32") * mp.cos(3 * hm + 6 * d)
        - mp.mpf("0.20") * mp.cos(4 * hm - 63 * d)
    )
    dtheta = 30 * d * mp.exp(-((((hm / d) - 275) / 25) ** 2))
    rc = 2 * mp.sqrt(cm**7 / (cm**7 + mp.mpf(25) ** 7))
    sl = 1 + mp.mpf("0.015") * (lm - 50) ** 2 / mp.sqrt(20 + (lm - 50) ** 2)
    sc, sh = 1 + mp.mpf("0.045") * cm, 1 + mp.mpf("0.015") * cm * t
    x, y, w = (l2 - l1) / sl, (c2 - c1) / sc, dhh / sh
    return mp.sqrt(x * x + y * y + w * w - mp.sin(2 * dtheta) * rc * y * w)


# ---- route S: a second form ------------------------------------------------------------------


def xyz_s(v: str, a: list[mp.mpf]) -> mp.mpf:
    """Return the root t of the forward cielab of t (the inverse as a root)."""
    i = "xyz".index(v)

    def f(t: mp.mpf) -> mp.mpf:
        return t ** (mp.mpf(1) / 3) if t > D3 else t / (3 * KAPPA**2) + mp.mpf(4) / 29

    fy = (a[0] + 16) / 116
    target = {"x": fy + a[1] / 500, "y": fy, "z": fy - a[2] / 200}[v]
    guess = xyz_o(v, a) / a[i + 3]
    root = mp.findroot(
        lambda t: f(t) - target,
        (
            guess * (1 + mp.mpf(10) ** -9),
            guess * (1 - mp.mpf(10) ** -9) + mp.mpf(10) ** -12,
        ),
        tol=mp.mpf(10) ** -110,
    )
    return root * a[i + 3]


def lch_s(v: str, a: list[mp.mpf]) -> mp.mpf:
    """Return L, C or h with the hue by a half-angle form."""
    if v != "h":
        return lch_o(v, a)
    c = mp.sqrt(a[1] ** 2 + a[2] ** 2)
    h = 2 * mp.atan(a[2] / (c + a[1])) if c + a[1] > 0 else (mp.pi if c > 0 else mp.mpf(0))
    return h + 2 * mp.pi if h < 0 else h


def de76_s(_v: str, a: list[mp.mpf]) -> mp.mpf:
    """Return Delta E 1976 as a norm."""
    return mp.norm([a[3] - a[0], a[4] - a[1], a[5] - a[2]])


def de2000_s(_v: str, a: list[mp.mpf]) -> mp.mpf:
    """Return CIEDE2000 with the angles in degrees (the form of the published equations)."""
    (l1, a1, b1), (l2, a2, b2) = a[:3], a[3:]
    rad = mp.pi / 180

    def deg(b: mp.mpf, x: mp.mpf) -> mp.mpf:
        return mp.degrees(mp.atan2(b, x)) % 360 if (b != 0 or x != 0) else mp.mpf(0)

    c7 = ((mp.sqrt(a1**2 + b1**2) + mp.sqrt(a2**2 + b2**2)) / 2) ** 7
    g = mp.mpf(1) / 2 * (1 - mp.sqrt(c7 / (c7 + 25**7)))
    ap1, ap2 = (1 + g) * a1, (1 + g) * a2
    c1, c2 = mp.sqrt(ap1**2 + b1**2), mp.sqrt(ap2**2 + b2**2)
    h1, h2 = deg(b1, ap1), deg(b2, ap2)
    if c1 * c2 == 0:
        dh, hm = mp.mpf(0), h1 + h2
    else:
        dh = h2 - h1
        dh -= 360 if dh > 180 else -360 if dh < -180 else 0
        hm = (
            (h1 + h2) / 2
            if abs(h1 - h2) <= 180
            else (h1 + h2 + (360 if h1 + h2 < 360 else -360)) / 2
        )
    dhh = 2 * mp.sqrt(c1 * c2) * mp.sin(dh * rad / 2)
    lm, cm = (l1 + l2) / 2, (c1 + c2) / 2
    t = (
        1
        - mp.mpf("0.17") * mp.cos((hm - 30) * rad)
        + mp.mpf("0.24") * mp.cos(2 * hm * rad)
        + mp.mpf("0.32") * mp.cos((3 * hm + 6) * rad)
        - mp.mpf("0.20") * mp.cos((4 * hm - 63) * rad)
    )
    dth = 30 * mp.exp(-(((hm - 275) / 25) ** 2))
    rc = 2 * mp.sqrt(cm**7 / (cm**7 + 25**7))
    sl = 1 + mp.mpf("0.015") * (lm - 50) ** 2 / mp.sqrt(20 + (lm - 50) ** 2)
    rt = -mp.sin(2 * dth * rad) * rc
    p, q, r = (
        (l2 - l1) / sl,
        (c2 - c1) / (1 + mp.mpf("0.045") * cm),
        dhh / (1 + mp.mpf("0.015") * cm * t),
    )
    return mp.sqrt(p**2 + q**2 + r**2 + rt * q * r)


# ---- route X: numpy float64; the mirror: numpy in the type of the file ------------------------


def mirror(fn: str, v: str, d: type, a: list[float]) -> float:
    """Return the method of the Rust code in the type d (numpy), at the arguments a."""
    x = [d(u) for u in a]
    two_pi, pi = d(2) * d(math.pi), d(math.pi)
    with np.errstate(all="ignore"):
        if fn == "xyz_from_cielab":
            fy = (x[0] + d(16)) / d(116)
            f = {"x": fy + x[1] / d(500), "y": fy, "z": fy - x[2] / d(200)}[v]
            e, c1 = d(6 / 29), d(3 * (6 / 29) * (6 / 29))
            inv = f * f * f if f > e else c1 * (f - d(4 / 29))
            return float(x["xyz".index(v) + 3] * inv)
        if fn == "cielch":
            h = np.arctan2(x[2], x[1])
            h = h + two_pi if h < 0 else h
            return float({"l": x[0], "c": np.hypot(x[1], x[2]), "h": h}[v])
        if fn == "delta_e76":
            return float(np.hypot(np.hypot(x[3] - x[0], x[4] - x[1]), x[5] - x[2]))
        return _mirror_2000(d, x, pi, two_pi)


def _mirror_2000(d: type, x: list, pi: object, two_pi: object) -> float:
    def p7(u: object) -> object:
        u2 = u * u
        return u2 * u2 * u2 * u

    def hue(b: object, a: object) -> object:
        h = np.arctan2(b, a)
        return h + two_pi if h < 0 else h

    deg, p25 = d(math.pi / 180), d(25.0**7)
    (l1, a1, b1), (l2, a2, b2) = x[:3], x[3:]
    cm = (np.hypot(a1, b1) + np.hypot(a2, b2)) * d(0.5)
    g = (d(1) - np.sqrt(p7(cm) / (p7(cm) + p25))) * d(0.5)
    ap1, ap2 = a1 * (d(1) + g), a2 * (d(1) + g)
    c1, c2 = np.hypot(ap1, b1), np.hypot(ap2, b2)
    h1, h2 = hue(b1, ap1), hue(b2, ap2)
    prod = c1 * c2
    zero = abs(prod) <= 0
    dh = h2 - h1
    dh = dh - two_pi if dh > pi else dh + two_pi if dh < -pi else dh
    dh = d(0) if zero else dh
    dhh = d(2) * np.sqrt(prod) * np.sin(dh * d(0.5))
    lm, cp, hs = (l1 + l2) * d(0.5), (c1 + c2) * d(0.5), h1 + h2
    if zero:
        hm = hs
    elif abs(h1 - h2) <= pi:
        hm = hs * d(0.5)
    else:
        hm = (hs + two_pi) * d(0.5) if hs < two_pi else (hs - two_pi) * d(0.5)
    t = (
        d(1)
        - d(0.17) * np.cos(hm - d(30) * deg)
        + d(0.24) * np.cos(d(2) * hm)
        + d(0.32) * np.cos(d(3) * hm + d(6) * deg)
        - d(0.20) * np.cos(d(4) * hm - d(63) * deg)
    )
    z = (hm / deg - d(275)) / d(25)
    dtheta = d(30) * deg * np.exp(-(z * z))
    rc = d(2) * np.sqrt(p7(cp) / (p7(cp) + p25))
    l50 = (lm - d(50)) * (lm - d(50))
    sl = d(1) + d(0.015) * l50 / np.sqrt(d(20) + l50)
    sc, sh = d(1) + d(0.045) * cp, d(1) + d(0.015) * cp * t
    rt = -np.sin(d(2) * dtheta) * rc
    p, q, w = (l2 - l1) / sl, (c2 - c1) / sc, dhh / sh
    return float(np.sqrt(max(p * p + q * q + w * w + rt * q * w, d(0))))


def route_x(fn: str, v: str, a: list[float]) -> float:
    """Return a numpy float64 form of the textbook equations (CIEDE2000 in degrees)."""
    if fn == "delta_e2000":
        return _x_2000(a)
    return mirror(fn, v, np.float64, a)


def _x_2000(a: list[float]) -> float:
    (l1, a1, b1), (l2, a2, b2) = a[:3], a[3:]
    c7 = (((a1**2 + b1**2) ** 0.5 + (a2**2 + b2**2) ** 0.5) / 2) ** 7
    g = 0.5 * (1 - np.sqrt(c7 / (c7 + 25.0**7)))
    ap1, ap2 = (1 + g) * a1, (1 + g) * a2
    c1, c2 = np.hypot(ap1, b1), np.hypot(ap2, b2)
    h1, h2 = (
        np.degrees(np.arctan2(b1, ap1)) % 360,
        np.degrees(np.arctan2(b2, ap2)) % 360,
    )
    dh = (h2 - h1 + 180) % 360 - 180 if c1 * c2 else 0.0
    hm = (h1 + h2) if c1 * c2 == 0 else h1 + dh / 2
    hm = hm % 360 if c1 * c2 else hm
    dhh = 2 * np.sqrt(c1 * c2) * np.sin(np.radians(dh) / 2)
    lm, cm = (l1 + l2) / 2, (c1 + c2) / 2
    r = np.radians
    t = (
        1
        - 0.17 * np.cos(r(hm - 30))
        + 0.24 * np.cos(r(2 * hm))
        + 0.32 * np.cos(r(3 * hm + 6))
        - 0.2 * np.cos(r(4 * hm - 63))
    )
    rt = -np.sin(r(60 * np.exp(-(((hm - 275) / 25) ** 2)))) * 2 * np.sqrt(cm**7 / (cm**7 + 25.0**7))
    sl = 1 + 0.015 * (lm - 50) ** 2 / np.sqrt(20 + (lm - 50) ** 2)
    p, q, w = (l2 - l1) / sl, (c2 - c1) / (1 + 0.045 * cm), dhh / (1 + 0.015 * cm * t)
    return float(np.sqrt(max(p * p + q * q + w * w + rt * q * w, 0.0)))


# ---- rows ------------------------------------------------------------------------------------


def lab_pairs() -> list[list[float]]:
    """Return about 40 pairs of Lab colours (6 numbers each), with the hard cases first."""
    rnd = random.Random(20261201)
    out: list[list[float]] = []

    def lab(h_deg: float, chroma: float, lum: float) -> list[float]:
        h = math.radians(h_deg)
        return [lum, chroma * math.cos(h), chroma * math.sin(h)]

    out += [
        lab(350, 40, 55) + lab(10, 42, 52),
        lab(5, 40, 55) + lab(355, 35, 60),
    ]  # hue wrap
    out += [
        lab(200, 0, 50) + lab(40, 30, 50),
        [60.0, 0.0, 0.0, 60.0, 0.0, 0.0],  # chroma 0
        [30.0, 0.0, 0.0, 70.0, 0.0, 0.0],
        [*lab(10, 20, 50), 50.0, 0.0, 0.0],
    ]
    out += [c + c for c in (lab(120, 50, 40), lab(300, 80, 20), [100.0, 0.0, 0.0])]  # equal
    out += [
        [l1, a1, b1, l2, a2, b2]
        for l1, a1, b1, l2, a2, b2 in (
            [2.0, 3.0, -4.0, 5.0, 2.0, -3.0],
            [0.5, 1.0, 1.0, 7.0, -2.0, 4.0],
            [7.9, -10.0, 20.0, 8.1, -9.0, 22.0],
            [0.0, 5.0, 5.0, 3.0, 4.0, 6.0],
        )
    ]  # L* < 8
    base = lab(70, 30, 45)
    out += [
        [*base, base[0] + s * 10.0**e, base[1] + s * 10.0**e, base[2] - 10.0**e]
        for e, s in [(-6, 1), (-3, -1), (-9, 1), (-1, 1)]
    ]  # tiny differences
    out += [
        [10.0, 80.0, 60.0, 90.0, -80.0, -60.0],
        [5.0, -100.0, 100.0, 95.0, 100.0, -100.0],
        [50.0, 2.6772, -79.7751, 50.0, 0.0, -82.7485],
    ]  # large differences
    while len(out) < 40:
        out.append(
            [
                rnd.uniform(0, 100),
                rnd.uniform(-90, 90),
                rnd.uniform(-90, 90),
                rnd.uniform(0, 100),
                rnd.uniform(-90, 90),
                rnd.uniform(-90, 90),
            ]
        )
    return out


def input_rows(fn: str) -> list[list[float]]:
    """Return the argument lists of a function; a bad row is in error_rows."""
    pairs = lab_pairs()
    if fn in ("delta_e76", "delta_e2000"):
        return pairs
    labs = [p[:3] for p in pairs] + [
        [100.0, 0.0, 0.0],
        [0.0, 0.5, -0.5],
        [4.0, 0.0, 0.0],
    ]
    if fn == "cielch":
        return labs
    return [lab + WHITES[i % len(WHITES)] for i, lab in enumerate(labs)]


def error_rows(fn: str, *, f32: bool) -> list[tuple[list[float], str]]:
    """Return the error rows: (arguments, error text)."""
    big = 3e38 if f32 else 1.7e308
    ok = [50.0, 10.0, -10.0]
    if fn == "xyz_from_cielab":
        return [
            ([NAN, 1.0, 1.0, *D65], "InvalidInput:lab"),
            ([*ok[:2], INF, *D65], "InvalidInput:lab"),
            ([*ok, 0.0, 100.0, 108.0], "InvalidInput:white"),
            ([*ok, 95.0, -1.0, 108.0], "InvalidInput:white"),
            ([*ok, 95.0, 100.0, NAN], "InvalidInput:white"),
            ([NAN, 0, 0, 0.0, 0.0, 0.0], "InvalidInput:lab"),
            ([big, 0.0, 0.0, *D65], "NoValue"),
            ([50.0, big, 0.0, 1e30 if f32 else 1e300, 1.0, 1.0], "NoValue"),
        ]
    if fn == "cielch":
        return [
            ([NAN, 0.0, 0.0], "InvalidInput:lab"),
            ([0.0, -INF, 0.0], "InvalidInput:lab"),
            ([0.0, 0.0, INF], "InvalidInput:lab"),
            ([0.0, big, big], "NoValue"),
        ]
    return [
        ([NAN, 0, 0, *ok], "InvalidInput:lab1"),
        ([*ok, 0, INF, 0], "InvalidInput:lab2"),
        ([0, 0, -INF, 0, NAN, 0], "InvalidInput:lab1"),
        ([*ok, *ok[:2], NAN], "InvalidInput:lab2"),
        ([big, 0.0, 0.0, -big, 0.0, 0.0], "NoValue"),
        ([0.0, big, 0.0, 0.0, -big, 0.0], "NoValue"),
    ]


SPECS = {
    "xyz_from_cielab": (xyz_o, xyz_s),
    "cielch": (lch_o, lch_s),
    "delta_e76": (de76_o, de76_s),
    "delta_e2000": (de2000_o, de2000_s),
}


def scale_of(fn: str, v: str, a: list[float], o: mp.mpf) -> mp.mpf:
    """Return |o| + sum |a_i do/da_i| (the rule of PLAN.md C8)."""
    am = [mp.mpf(u) for u in a]
    total = abs(o)
    for i, ai in enumerate(am):
        if ai == 0:
            continue

        def g(t: mp.mpf, i: int = i) -> mp.mpf:
            b = list(am)
            b[i] = t
            return SPECS[fn][0](v, b)

        total += abs(ai * mp.diff(g, ai))
    return total


def near_cut(a: list[float]) -> bool:
    """Return True when CIEDE2000 is near its mean-hue jump (h1 + h2 = 2 pi or |h1 - h2| = pi)."""
    (_, a1, b1), (_, a2, b2) = (a[:3], a[3:])
    cm7 = ((mp.hypot(a1, b1) + mp.hypot(a2, b2)) / 2) ** 7
    g = (1 - mp.sqrt(cm7 / (cm7 + mp.mpf(25) ** 7))) / 2
    h1, h2 = _hue(b1, a1 * (1 + g)), _hue(b2, a2 * (1 + g))
    gap = min(abs(h1 + h2 - 2 * mp.pi), abs(abs(h1 - h2) - mp.pi))
    return (
        mp.mpf(a[1] ** 2 + a[2] ** 2) > 0
        and mp.mpf(a[4] ** 2 + a[5] ** 2) > 0
        and gap < mp.mpf("0.02")
    )


def check_s(what: str, o: mp.mpf, s: mp.mpf, sc: mp.mpf) -> None:
    """Stop when the routes O and S differ more than 1e-35 max(|o|, scale) + 1e-55."""
    if abs(o - s) > mp.mpf(10) ** -35 * max(abs(o), sc) + mp.mpf(10) ** -55:
        raise SystemExit("routes O and S differ: " + what)


def pow2_k(worst: float) -> int:
    """Return the smallest power of two that is at least 4 * worst and at least 16."""
    k = 16
    while k < 4 * worst:
        k *= 2
    return k


def keep_x(x: float, o: mp.mpf, scale: mp.mpf) -> bool:
    """Return whether route X is finite and within the coarse oracle check."""
    return math.isfinite(x) and abs(x - float(o)) <= 1e-6 * max(float(scale), 1.0)


def build(*, f32: bool) -> tuple[list[list[str]], dict[str, float]]:
    """Return the data rows and the largest mirror error per function (units of eps * scale)."""
    d = np.float32 if f32 else np.float64
    eps = float(np.finfo(d).eps)
    rows: list[list[str]] = []
    worst: dict[str, float] = {}
    s_diff = 0.0

    def rnd(u: float) -> float:
        return float(d(u)) + 0.0

    for fn, (fo, fs) in SPECS.items():
        vals: list[list[str]] = []
        for args in input_rows(fn):
            ar = [rnd(u) for u in args]
            am = [mp.mpf(u) for u in ar]
            if fn == "delta_e2000" and near_cut(am):
                continue
            for v in VARIANTS[fn]:
                o, s = fo(v, am), fs(v, am)
                sc = scale_of(fn, v, ar, o)
                check_s(f"{fn} {v} {ar}", o, s, sc)
                if max(abs(o), sc) > mp.mpf(10) ** -50:
                    s_diff = max(s_diff, float(abs(o - s) / max(abs(o), sc)))
                m = mirror(fn, v, d, ar)
                if sc == 0 and m != 0:
                    continue
                if sc > 0:
                    worst[fn] = max(worst.get(fn, 0.0), abs(m - float(o)) / (eps * float(sc)))
                x = route_x(fn, v, ar)
                keep = keep_x(x, o, sc)
                vals.append(
                    [
                        fn,
                        v,
                        ";".join(repr(u) for u in ar),
                        "-",
                        repr(float(o)),
                        mp.nstr(o, 30),
                        repr(float(sc)),
                        "0",
                        repr(x) if keep else "-",
                    ]
                )
        for r in vals:
            r[7] = str(pow2_k(worst.get(fn, 0.0)))
        rows += vals
        for args, err in error_rows(fn, f32=f32):
            ar = [rnd(u) for u in args]
            rows.append(
                [
                    fn,
                    VARIANTS[fn][0],
                    ";".join(repr(u) for u in ar),
                    err,
                    "-",
                    "-",
                    "-",
                    "-",
                    "-",
                ]
            )
    worst["s_diff"] = s_diff
    return rows, worst


def write(date: str, *, f32: bool) -> None:
    """Write one data file."""
    rows, worst = build(f32=f32)
    name = "color2_f32.tsv" if f32 else "color2.tsv"
    eps = "2^-23" if f32 else "2^-52"
    head = [
        (
            f"# generator: tools/oracle/gen_color2.py {VERSION};"
            f" python {platform.python_version()};"
            f" mpmath {mp.__version__}; numpy {np.__version__}; date {date}"
        ),
        (
            f"# file: {'f32' if f32 else 'f64'} values of xyz_from_cielab, cielch,"
            " delta_e76, delta_e2000;"
            f" {len(rows)} rows; eps = {eps}; the arguments are"
            f" {'f32' if f32 else 'f64'} values and the"
            " oracle is computed at them; route O: mpmath at 60 digits"
        ),
        (
            "# columns: args are the numeric arguments in the order of the signature,"
            " ';' between them"
            " (xyz_from_cielab: L;a;b;Xn;Yn;Zn; cielch: L;a;b;"
            " delta_e76 and delta_e2000: L1;a1;b1;L2;a2;b2);"
            " variant: x, y, z (xyz_from_cielab), l, c, h (cielch; h in radians in [0, 2 pi)) or v"
        ),
        (
            "# error: '-' (a value), NoValue (Error::NoValue) or InvalidInput:<name>;"
            " o: the oracle value"
            " ('-' for an error row); o_dec: 30 digits; an error row has the first variant only"
        ),
        (
            "# route O check: |y - o| <= k * eps * scale (scale 0: exactly o). scale: |o| + sum of"
            " |a * do/da| over the numeric arguments"
        ),
        (
            "# k: the smallest power of two >= 4 * (largest error of the float mirror"
            " in this type, in"
            " units of eps * scale) per function, at least 16"
        ),
        (
            "# x (route X): numpy float64 form (CIEDE2000 in degrees); '-': dropped (farther than"
            " 1e-6 * max(scale, 1) from o); check |y - x| <= k * eps * scale + |x - o|"
        ),
        (
            "# routes O and S: |o - s| <= 1e-35 max(|o|, scale) + 1e-55;"
            " largest relative difference:"
            f" {worst.pop('s_diff'):.3g}"
        ),
        "# largest error of the float mirror per function (units of eps * scale): "
        + ", ".join(f"{k} {v:.2f}" for k, v in sorted(worst.items())),
    ]
    lines = [*head, "\t".join(COLUMNS), *("\t".join(r) for r in rows)]
    out = ROOT / "tests" / "data"
    out.mkdir(parents=True, exist_ok=True)
    (out / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{name}: {len(rows)} rows")


def main() -> None:
    """Write both data files."""
    p = argparse.ArgumentParser()
    p.add_argument("--date", required=True)
    date = p.parse_args().date
    write(date, f32=False)
    write(date, f32=True)


if __name__ == "__main__":
    main()
