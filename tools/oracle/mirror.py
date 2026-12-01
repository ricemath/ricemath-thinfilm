"""Float mirror of the methods of ricemath-thinfilm, in numpy float64 and float32.

Each function repeats the method that the crate (seed functions) or the stub module doc (row
functions) states, operation by operation, in the type of the fixture file. The complex
arithmetic follows `src/complex.rs` (plain product, Smith's division, the square root by the
half-angle form with `hypot`, `cis` by `exp`, `cos` and `sin`). The generator measures the
error of the mirror against the oracle and sets the tolerance factor k of each row from it.
The mirror is not code under test and no fixture value comes from it.
"""

import math
from collections.abc import Callable
from dataclasses import dataclass

import numpy as np

Scalar = np.floating


class MirrorNoValueError(Exception):
    """The method gives Error::NoValue."""


@dataclass
class Cx:
    """A complex number of two values of one numpy float type."""

    re: Scalar
    im: Scalar

    def __add__(self, o: "Cx") -> "Cx":
        """Return self + o."""
        return Cx(self.re + o.re, self.im + o.im)

    def __sub__(self, o: "Cx") -> "Cx":
        """Return self - o."""
        return Cx(self.re - o.re, self.im - o.im)

    def __mul__(self, o: "Cx") -> "Cx":
        """Return self * o (plain formula)."""
        return Cx(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re)

    def __truediv__(self, o: "Cx") -> "Cx":
        """Return self / o by Smith's algorithm."""
        a, b, c, d = self.re, self.im, o.re, o.im
        if abs(c) >= abs(d):
            r = d / c
            den = c + d * r
            return Cx((a + b * r) / den, (b - a * r) / den)
        r = c / d
        den = c * r + d
        return Cx((a * r + b) / den, (b * r - a) / den)

    def __neg__(self) -> "Cx":
        """Return -self."""
        return Cx(-self.re, -self.im)

    def conj(self) -> "Cx":
        """Return the conjugate."""
        return Cx(self.re, -self.im)

    def scale(self, s: Scalar) -> "Cx":
        """Return (re s, im s)."""
        return Cx(self.re * s, self.im * s)

    def norm_sqr(self) -> Scalar:
        """Return re^2 + im^2."""
        return self.re * self.re + self.im * self.im

    def sqrt(self) -> "Cx":
        """Return the principal square root by the method of src/complex.rs."""
        x, y = self.re, self.im
        d = type(x)
        if x == 0 and y == 0:
            return Cx(d(0), y)
        m = np.hypot(x, y)
        if x >= 0:
            t = np.sqrt((m + x) * d(0.5))
            return Cx(t, y / (t * d(2)))
        t = np.sqrt((m - x) * d(0.5))
        return Cx(abs(y) / (t * d(2)), -t if np.signbit(y) else t)

    def cis(self) -> "Cx":
        """Return exp(i self) = exp(-im) (cos re + i sin re)."""
        e = np.exp(-self.im)
        return Cx(e * np.cos(self.re), e * np.sin(self.re))

    def finite(self) -> bool:
        """Return True when both parts are finite."""
        return bool(np.isfinite(self.re) and np.isfinite(self.im))


def one(d: type) -> Cx:
    """Return 1 + 0i."""
    return Cx(d(1), d(0))


def real(d: type, x: Scalar) -> Cx:
    """Return x + 0i."""
    return Cx(x, d(0))


def two_pi(d: type) -> Scalar:
    """Return T::PI * T::TWO."""
    return d(math.pi) * d(2)


# ---- interface -----------------------------------------------------------------------------------


def q_of(n: Cx, xi: Scalar) -> Cx:
    """Return the normal index by the method of src/interface.rs."""
    a = Cx(n.re - xi, n.im)
    b = Cx(n.re + xi, n.im)
    q = (a * b).sqrt()
    if q.im < 0 or (q.im == 0 and q.re < 0):
        q = -q
    return q


def fresnel(pol: str, ni: Cx, nt: Cx, xi: Scalar) -> tuple[Cx, Cx]:
    """Return (r, t) by the method of src/interface.rs."""
    qi, qt = q_of(ni, xi), q_of(nt, xi)
    d = type(xi)
    if pol == "s":
        den = qi + qt
        return (qi - qt) / den, qi.scale(d(2)) / den
    u, v = (nt * nt) * qi, (ni * ni) * qt
    den = u + v
    return (u - v) / den, ((ni * nt) * qi).scale(d(2)) / den


def flux(pol: str, n: Cx, q: Cx) -> Scalar:
    """Return Re q (s) or Re((N conj q) / conj N) (p)."""
    if pol == "s":
        return q.re
    return ((n * q.conj()) / n.conj()).re


def power_t(pol: str, t: Cx, ni: Cx, nt: Cx, xi: Scalar) -> Scalar:
    """Return |t|^2 (flux_t / flux_i); NoValue when flux_i <= 0."""
    fi = flux(pol, ni, q_of(ni, xi))
    if not fi > 0:
        raise MirrorNoValueError
    return t.norm_sqr() * (flux(pol, nt, q_of(nt, xi)) / fi)


def _iface(d: type, a: list[Scalar]) -> tuple[Cx, Cx, Scalar]:
    del d
    return Cx(a[0], a[1]), Cx(a[2], a[3]), a[4]


def _part(v: str, z: Cx) -> Scalar:
    return z.re if v.endswith("re") else z.im


def _pol(v: str) -> str:
    return v.split(".", maxsplit=1)[0]


def _normal_index(_d: type, v: str, a: list[Scalar]) -> Scalar:
    return _part(v, q_of(Cx(a[0], a[1]), a[2]))


def _fresnel_r(d: type, v: str, a: list[Scalar]) -> Scalar:
    return _part(v, fresnel(_pol(v), *_iface(d, a))[0])


def _fresnel_t(d: type, v: str, a: list[Scalar]) -> Scalar:
    return _part(v, fresnel(_pol(v), *_iface(d, a))[1])


def _iface_r(d: type, v: str, a: list[Scalar]) -> Scalar:
    return fresnel(v, *_iface(d, a))[0].norm_sqr()


def _iface_t(d: type, v: str, a: list[Scalar]) -> Scalar:
    ni, nt, xi = _iface(d, a)
    return power_t(v, fresnel(v, ni, nt, xi)[1], ni, nt, xi)


# ---- film and stack ------------------------------------------------------------------------------


def _media(d: type, a: list[Scalar]) -> tuple[Scalar, list[tuple[Cx, Scalar]], Cx, Scalar, Scalar]:
    del d
    layers = [(Cx(a[i], a[i + 1]), a[i + 2]) for i in range(1, len(a) - 4, 3)]
    return a[0], layers, Cx(a[-4], a[-3]), a[-2], a[-1]


def film_rt(d: type, pol: str, a: list[Scalar]) -> tuple[Cx, Cx, Scalar]:
    """Return (r, t, xi) of one film by the method of the stub doc of src/film.rs."""
    n0, layers, ns, lam, th = _media(d, a)
    (n1, thick), = layers
    xi = n0 * np.sin(th)
    n0c = real(d, n0)
    r01, t01 = fresnel(pol, n0c, n1, xi)
    r12, t12 = fresnel(pol, n1, ns, xi)
    beta = q_of(n1, xi).scale(two_pi(d) * (thick / lam))
    e1 = beta.cis()
    e2 = e1 * e1
    x = r12 * e2
    den = one(d) + r01 * x
    return (r01 + x) / den, ((t01 * t12) * e1) / den, xi


def stack_rt(d: type, pol: str, a: list[Scalar]) -> tuple[Cx, Cx, Scalar]:
    """Return (r, t, xi) of a stack by the recursion of the stub doc of src/stack.rs."""
    n0, layers, ns, lam, th = _media(d, a)
    xi = n0 * np.sin(th)
    idx = [real(d, n0)] + [n for n, _ in layers] + [ns]
    g, tau = fresnel(pol, idx[-2], idx[-1], xi)
    for j in range(len(layers), 0, -1):
        n, thick = layers[j - 1]
        beta = q_of(n, xi).scale(two_pi(d) * (thick / lam))
        e1 = beta.cis()
        e2 = e1 * e1
        rj, tj = fresnel(pol, idx[j - 1], n, xi)
        x = g * e2
        den = one(d) + rj * x
        g, tau = (rj + x) / den, ((tj * tau) * e1) / den
    return g, tau, xi


def _rt_fns(rt: Callable[[type, str, list[Scalar]], tuple[Cx, Cx, Scalar]]) -> dict[str, Callable]:
    def coef_r(d: type, v: str, a: list[Scalar]) -> Scalar:
        return _part(v, rt(d, _pol(v), a)[0])

    def coef_t(d: type, v: str, a: list[Scalar]) -> Scalar:
        return _part(v, rt(d, _pol(v), a)[1])

    def big_r(d: type, v: str, a: list[Scalar]) -> Scalar:
        return rt(d, v, a)[0].norm_sqr()

    def big_t(d: type, v: str, a: list[Scalar]) -> Scalar:
        _, t, xi = rt(d, v, a)
        return power_t(v, t, real(d, a[0]), Cx(a[-4], a[-3]), xi)

    def big_a(d: type, v: str, a: list[Scalar]) -> Scalar:
        return (d(1) - big_r(d, v, a)) - big_t(d, v, a)

    return {"r": coef_r, "t": coef_t, "R": big_r, "T": big_t, "A": big_a}


FILM = _rt_fns(film_rt)
STACK = _rt_fns(stack_rt)


# ---- incoherent ----------------------------------------------------------------------------------


def internal(d: type, n: Cx, thick: Scalar, xi: Scalar, lam: Scalar) -> Scalar:
    """Return exp(-(4 pi) (d / lambda) Im q) by the method of the stub doc."""
    q = q_of(n, xi)
    x = ((d(math.pi) * d(4)) * (thick / lam)) * q.im
    return np.exp(-x)


def cascade_r(d: type, v: list[Scalar]) -> Scalar:
    """Return the incoherent reflectance of v = [Rf, Tf, Rf', Tf', Rb, a] (stub doc method)."""
    fr, ft, frb, ftb, br, att = v
    a2 = att * att
    den = d(1) - (frb * br) * a2
    if not den > 0:
        raise MirrorNoValueError
    return fr + ((ft * ftb) * (br * a2)) / den


def cascade_t(d: type, v: list[Scalar]) -> Scalar:
    """Return the incoherent transmittance of v = [Tf, Rf', Rb, Tb, a] (stub doc method)."""
    ft, frb, br, bt, att = v
    den = d(1) - (frb * br) * (att * att)
    if not den > 0:
        raise MirrorNoValueError
    return ((ft * bt) * att) / den


def _internal(d: type, _v: str, a: list[Scalar]) -> Scalar:
    return internal(d, Cx(a[0], a[1]), a[2], a[3], a[4])


def _cascade_r(d: type, _v: str, a: list[Scalar]) -> Scalar:
    return cascade_r(d, a)


def _cascade_t(d: type, _v: str, a: list[Scalar]) -> Scalar:
    return cascade_t(d, a)


def _slab(d: type, pol: str, a: list[Scalar]) -> list[Scalar]:
    n0, ns, thick, ne, lam, th = real(d, a[0]), Cx(a[1], a[2]), a[3], real(d, a[4]), a[5], a[6]
    xi = a[0] * np.sin(th)

    def rr(ni: Cx, nt: Cx) -> Scalar:
        return fresnel(pol, ni, nt, xi)[0].norm_sqr()

    def tt(ni: Cx, nt: Cx) -> Scalar:
        return power_t(pol, fresnel(pol, ni, nt, xi)[1], ni, nt, xi)

    att = internal(d, ns, thick, xi, lam)
    return [rr(n0, ns), tt(n0, ns), rr(ns, n0), tt(ns, n0), rr(ns, ne), tt(ns, ne), att]


def _slab_r(d: type, v: str, a: list[Scalar]) -> Scalar:
    fr, ft, frb, ftb, br, _, att = _slab(d, v, a)
    return cascade_r(d, [fr, ft, frb, ftb, br, att])


def _slab_t(d: type, v: str, a: list[Scalar]) -> Scalar:
    _, ft, frb, _, br, bt, att = _slab(d, v, a)
    return cascade_t(d, [ft, frb, br, bt, att])


# ---- ellipsometry --------------------------------------------------------------------------------


def _ellipsometric(d: type, v: str, a: list[Scalar]) -> Scalar:
    rp, rs = Cx(a[0], a[1]), Cx(a[2], a[3])
    mp_, ms = np.hypot(rp.re, rp.im), np.hypot(rs.re, rs.im)
    if mp_ == 0 or ms == 0:
        raise MirrorNoValueError
    if v == "psi":
        return np.arctan2(mp_, ms)
    up = Cx(rp.re / mp_, rp.im / mp_)
    us = Cx(rs.re / ms, rs.im / ms)
    w = up * us.conj()
    del d
    return np.arctan2(w.im, w.re)


def _pseudo(d: type, v: str, a: list[Scalar]) -> Scalar:
    rp, rs, n0, th = Cx(a[0], a[1]), Cx(a[2], a[3]), a[4], a[5]
    rho = rp / rs
    g = (one(d) - rho) / (one(d) + rho)
    s, c = np.sin(th), np.cos(th)
    st = s * n0
    tan = s / c
    e = (one(d) + (g * g).scale(tan * tan)).scale(st * st)
    return _part(v, e)


# ---- angles --------------------------------------------------------------------------------------


def _brewster(_d: type, _v: str, a: list[Scalar]) -> Scalar:
    return np.arctan2(a[1], a[0])


def _critical(_d: type, _v: str, a: list[Scalar]) -> Scalar:
    n1, n2 = a
    if n2 >= n1:
        raise MirrorNoValueError
    return np.arctan2(n2, np.sqrt((n1 - n2) * (n1 + n2)))


def _refraction(d: type, _v: str, a: list[Scalar]) -> Scalar:
    n1, n2, th = a
    s = (n1 * np.sin(th)) / n2
    if s > 1:
        raise MirrorNoValueError
    return np.arctan2(s, np.sqrt((d(1) - s) * (d(1) + s)))


# ---- colour --------------------------------------------------------------------------------------

INDEX = {"x": 0, "y": 1, "z": 2, "l": 0, "a": 1, "b": 2}


def _tristimulus(d: type, v: str, a: list[Scalar]) -> Scalar:
    n = len(a) // 4
    s, w = a[:n], [a[n:2 * n], a[2 * n:3 * n], a[3 * n:]]
    sums = [d(0), d(0), d(0)]
    wy = d(0)
    for i in range(n):
        for k in range(3):
            sums[k] = sums[k] + s[i] * w[k][i]
        wy = wy + w[1][i]
    k = d(100) / wy
    return sums[INDEX[v]] * k


def _chromaticity(_d: type, v: str, a: list[Scalar]) -> Scalar:
    sm = (a[0] + a[1]) + a[2]
    if sm == 0:
        raise MirrorNoValueError
    return a[INDEX[v]] / sm


def _lab_f(d: type, t: Scalar) -> Scalar:
    if t > d(216 / 24389):
        return np.cbrt(t)
    return t * d(841 / 108) + d(4 / 29)


def _lab_diff(d: type, t1: Scalar, t2: Scalar) -> Scalar:
    if t1 <= d(216 / 24389) and t2 <= d(216 / 24389):
        return (t1 - t2) * d(841 / 108)
    return _lab_f(d, t1) - _lab_f(d, t2)


def _cielab(d: type, v: str, a: list[Scalar]) -> Scalar:
    tx, ty, tz = (a[i] / a[i + 3] for i in range(3))
    if v == "l":
        if ty <= d(216 / 24389):
            return ty * d(24389 / 27)
        return d(116) * np.cbrt(ty) - d(16)
    if v == "a":
        return d(500) * _lab_diff(d, tx, ty)
    return d(200) * _lab_diff(d, ty, tz)


# ---- quarter-wave --------------------------------------------------------------------------------


def _quarter(d: type, _v: str, a: list[Scalar]) -> Scalar:
    n, lam, xi = a
    if xi >= n:
        raise MirrorNoValueError
    c = np.sqrt((n - xi) * (n + xi))
    return lam / (c * d(4))


def _bragg(d: type, _v: str, a: list[Scalar]) -> Scalar:
    h, low, pairs, n0, ns = a
    g = d(pairs) * np.log(h / low) + d(0.5) * np.log(ns / n0)
    r = np.tanh(g)
    return r * r


def _bandwidth(d: type, _v: str, a: list[Scalar]) -> Scalar:
    h, low = a
    return d(4 / math.pi) * np.arctan2(abs(h - low), d(2) * (np.sqrt(h) * np.sqrt(low)))


METHODS: dict[str, Callable[[type, str, list[Scalar]], Scalar]] = {
    "normal_index": _normal_index,
    "fresnel_reflection": _fresnel_r,
    "fresnel_transmission": _fresnel_t,
    "interface_reflectance": _iface_r,
    "interface_transmittance": _iface_t,
    "film_reflection": FILM["r"],
    "film_transmission": FILM["t"],
    "film_reflectance": FILM["R"],
    "film_transmittance": FILM["T"],
    "stack_reflection": STACK["r"],
    "stack_transmission": STACK["t"],
    "stack_reflectance": STACK["R"],
    "stack_transmittance": STACK["T"],
    "stack_absorptance": STACK["A"],
    "internal_transmittance": _internal,
    "cascade_reflectance": _cascade_r,
    "cascade_transmittance": _cascade_t,
    "slab_reflectance": _slab_r,
    "slab_transmittance": _slab_t,
    "ellipsometric_angles": _ellipsometric,
    "pseudo_dielectric": _pseudo,
    "brewster_angle": _brewster,
    "critical_angle": _critical,
    "refraction_angle": _refraction,
    "tristimulus": _tristimulus,
    "chromaticity": _chromaticity,
    "cielab": _cielab,
    "quarter_wave_thickness": _quarter,
    "bragg_reflectance": _bragg,
    "bragg_bandwidth": _bandwidth,
}


def mirror(fname: str, d: type, variant: str, args: list[float]) -> float:
    """Return the method of fname in the type d at the rounded arguments (nan for NoValue)."""
    a = [d(x) for x in args]
    with np.errstate(all="ignore"):
        try:
            return float(METHODS[fname](d, variant, a))
        except MirrorNoValueError:
            return math.nan
