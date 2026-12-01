"""Oracle of ricemath-thinfilm: route O, route S and route X of every function.

Route O and route S are mpmath at the precision that gen_fixtures.py sets (60 digits) before it
loads this module; a difference that cancels raises the precision locally (mp.workdps). Route O
is the closed form or the textbook method of each relation (the transfer matrix for a stack);
route S is a second, independent mpmath calculation (the Airy recursion for a stack, the complex
Snell angle for the normal index, the reflection series of an incoherent slab, a root search for
the pseudo dielectric function, the transfer matrix of a quarter-wave stack). Route X is numpy
float64 of the textbook form (there is no independent thin-film package in the oracle
environment). No route calls the code under test.

Each function takes the variant text and the arguments of one fixture row as a list in the
order of the Rust signature (a complex argument is spread as re;im, a layer as re;im;thickness,
a slice is spread out). The variant names the polarization (`s`, `p`), the part of a complex
result (`re`, `im`, or `s.re` with a polarization), or the element of an array result.

Time convention: exp(-i omega t); a complex refractive index N = n + i k has k >= 0 for an
absorbing medium; a forward wave in a layer has exp(+i q z 2 pi / lambda) with Im q >= 0.
"""

import functools
import math
from collections.abc import Callable

import mpmath as mp
import numpy as np

HIGH = 120
NoValueArgs = list[mp.mpf]


class NoValueError(Exception):
    """The inputs are valid, but the function has no finite value (Error::NoValue)."""


def no_value(reason: str) -> NoValueError:
    """Return the NoValueError with this reason."""
    return NoValueError(reason)


def part(z: mp.mpc, variant: str) -> mp.mpf:
    """Return the real or the imaginary part of z as the variant names it (`re`, `s.im`)."""
    return z.real if variant.endswith("re") else z.imag


def pol_of(variant: str) -> str:
    """Return the polarization of a variant text (`s` or `p`)."""
    return variant.split(".", maxsplit=1)[0]


# ---- the normal index and the Fresnel coefficients ---------------------------------------------


def branch(q: mp.mpc) -> mp.mpc:
    """Return the root with Im q > 0, or Re q >= 0 when Im q = 0 (a forward wave)."""
    if q.imag < 0 or (q.imag == 0 and q.real < 0):
        return -q
    return q


def q_o(n: mp.mpc, xi: mp.mpf) -> mp.mpc:
    """Route O: q = sqrt(N^2 - xi^2) with the branch rule."""
    with mp.workdps(HIGH):
        q = branch(mp.sqrt(n * n - xi * xi))
    return +q


def q_s(n: mp.mpc, xi: mp.mpf) -> mp.mpc:
    """Route S: q = N cos(theta) with the complex Snell angle sin(theta) = xi / N."""
    with mp.workdps(HIGH):
        q = branch(n * mp.sqrt(1 - (xi / n) ** 2))
    return +q


def _cx(a: list[mp.mpf], i: int) -> mp.mpc:
    return mp.mpc(a[i], a[i + 1])


def r_o(pol: str, ni: mp.mpc, nt: mp.mpc, xi: mp.mpf) -> mp.mpc:
    """Route O: the Fresnel reflection coefficient from the normal indices."""
    qi, qt = q_o(ni, xi), q_o(nt, xi)
    if pol == "s":
        num, den = qi - qt, qi + qt
    else:
        u, v = nt * nt * qi, ni * ni * qt
        num, den = u - v, u + v
    if den == 0:
        msg = "the denominator of the Fresnel coefficient is 0"
        raise no_value(msg)
    return num / den


def t_o(pol: str, ni: mp.mpc, nt: mp.mpc, xi: mp.mpf) -> mp.mpc:
    """Route O: the Fresnel transmission coefficient from the normal indices."""
    qi, qt = q_o(ni, xi), q_o(nt, xi)
    if pol == "s":
        num, den = 2 * qi, qi + qt
    else:
        num, den = 2 * ni * nt * qi, nt * nt * qi + ni * ni * qt
    if den == 0:
        msg = "the denominator of the Fresnel coefficient is 0"
        raise no_value(msg)
    return num / den


def r_s(pol: str, ni: mp.mpc, nt: mp.mpc, xi: mp.mpf) -> mp.mpc:
    """Route S: s from (Ni^2 - Nt^2) / (qi + qt)^2; p from the cosines q / N."""
    qi, qt = q_s(ni, xi), q_s(nt, xi)
    if qi + qt == 0:
        msg = "the denominator of the Fresnel coefficient is 0"
        raise no_value(msg)
    with mp.workdps(HIGH):
        if pol == "s":
            r = (ni - nt) * (ni + nt) / (qi + qt) ** 2
        else:
            ci, ct = qi / ni, qt / nt
            r = (nt * ci - ni * ct) / (nt * ci + ni * ct)
    return +r


def t_s(pol: str, ni: mp.mpc, nt: mp.mpc, xi: mp.mpf) -> mp.mpc:
    """Route S: t_s = 1 + r_s and t_p = (Ni / Nt) (1 + r_p)."""
    r = r_s(pol, ni, nt, xi)
    return 1 + r if pol == "s" else ni / nt * (1 + r)


def flux(pol: str, n: mp.mpc, q: mp.mpc) -> mp.mpf:
    """Return the factor of the normal energy flux: Re q (s) or Re(N conj(q) / conj(N)) (p)."""
    if pol == "s":
        return q.real
    return (n * mp.conj(q) / mp.conj(n)).real


def power_t(pol: str, t: mp.mpc, ni: mp.mpc, nt: mp.mpc, qs: tuple[mp.mpc, mp.mpc]) -> mp.mpf:
    """Return |t|^2 flux(nt, qt) / flux(ni, qi); NoValue when flux(ni, qi) <= 0."""
    fi = flux(pol, ni, qs[0])
    if fi <= 0:
        msg = "no energy flux in the incident medium"
        raise no_value(msg)
    return abs(t) ** 2 * flux(pol, nt, qs[1]) / fi


def _iface(a: list[mp.mpf]) -> tuple[mp.mpc, mp.mpc, mp.mpf]:
    return _cx(a, 0), _cx(a, 2), a[4]


def normal_index_o(v: str, a: list[mp.mpf]) -> mp.mpf:
    """normal_index, route O."""
    return part(q_o(_cx(a, 0), a[2]), v)


def normal_index_s(v: str, a: list[mp.mpf]) -> mp.mpf:
    """normal_index, route S."""
    return part(q_s(_cx(a, 0), a[2]), v)


def fresnel_reflection_o(v: str, a: list[mp.mpf]) -> mp.mpf:
    """fresnel_reflection, route O."""
    return part(r_o(pol_of(v), *_iface(a)), v)


def fresnel_reflection_s(v: str, a: list[mp.mpf]) -> mp.mpf:
    """fresnel_reflection, route S."""
    return part(r_s(pol_of(v), *_iface(a)), v)


def fresnel_transmission_o(v: str, a: list[mp.mpf]) -> mp.mpf:
    """fresnel_transmission, route O."""
    return part(t_o(pol_of(v), *_iface(a)), v)


def fresnel_transmission_s(v: str, a: list[mp.mpf]) -> mp.mpf:
    """fresnel_transmission, route S."""
    return part(t_s(pol_of(v), *_iface(a)), v)


def interface_reflectance_o(v: str, a: list[mp.mpf]) -> mp.mpf:
    """interface_reflectance, route O."""
    return abs(r_o(v, *_iface(a))) ** 2


def interface_reflectance_s(v: str, a: list[mp.mpf]) -> mp.mpf:
    """interface_reflectance, route S."""
    r = r_s(v, *_iface(a))
    return r.real**2 + r.imag**2


def interface_transmittance_o(v: str, a: list[mp.mpf]) -> mp.mpf:
    """interface_transmittance, route O."""
    ni, nt, xi = _iface(a)
    return power_t(v, t_o(v, ni, nt, xi), ni, nt, (q_o(ni, xi), q_o(nt, xi)))


def interface_transmittance_s(v: str, a: list[mp.mpf]) -> mp.mpf:
    """interface_transmittance, route S."""
    ni, nt, xi = _iface(a)
    return power_t(v, t_s(v, ni, nt, xi), ni, nt, (q_s(ni, xi), q_s(nt, xi)))


# ---- film and stack ------------------------------------------------------------------------------

Media = tuple[mp.mpf, list[tuple[mp.mpc, mp.mpf]], mp.mpc, mp.mpf, mp.mpf]


def media(a: list[mp.mpf]) -> Media:
    """Split stack arguments: ambient; layers (re, im, d)...; substrate re, im; lambda; angle."""
    layers = [(_cx(a, i), a[i + 2]) for i in range(1, len(a) - 4, 3)]
    return a[0], layers, _cx(a, len(a) - 4), a[-2], a[-1]


def cached(fn: Callable[..., tuple[mp.mpc, mp.mpc]]) -> Callable[..., tuple[mp.mpc, mp.mpc]]:
    """Cache (r, t) by polarization, arguments and working precision.

    The routes call each method many times at the same points.
    """

    @functools.cache
    def inner(pol: str, key: tuple[mp.mpf, ...], prec: int, *,
              route_s: bool) -> tuple[mp.mpc, mp.mpc]:
        del prec
        if route_s:
            return fn(pol, list(key), route_s=True)
        return fn(pol, list(key))

    def outer(pol: str, a: list[mp.mpf], *, route_s: bool = False) -> tuple[mp.mpc, mp.mpc]:
        return inner(pol, tuple(a), mp.mp.prec, route_s=route_s)

    return outer


@cached
def matrix_rt(pol: str, a: list[mp.mpf], *, route_s: bool = False) -> tuple[mp.mpc, mp.mpc]:
    """Return (r, t) of a stack by the transfer matrix (Abeles form, mpmath)."""
    r_f, t_f, q_f = (r_s, t_s, q_s) if route_s else (r_o, t_o, q_o)
    n0, layers, ns, lam, th = media(a)
    xi = n0 * mp.sin(th)
    idx = [mp.mpc(n0, 0)] + [n for n, _ in layers] + [ns]
    r01, t01 = r_f(pol, idx[0], idx[1], xi), t_f(pol, idx[0], idx[1], xi)
    m = mp.matrix([[1, r01], [r01, 1]]) / t01
    for j, (n, d) in enumerate(layers, 1):
        delta = 2 * mp.pi * d * q_f(n, xi) / lam
        rj, tj = r_f(pol, idx[j], idx[j + 1], xi), t_f(pol, idx[j], idx[j + 1], xi)
        prop = mp.matrix([[mp.exp(-mp.j * delta), 0], [0, mp.exp(mp.j * delta)]])
        m = m * prop * mp.matrix([[1, rj], [rj, 1]]) / tj
    return m[1, 0] / m[0, 0], 1 / m[0, 0]


@cached
def recursion_rt(pol: str, a: list[mp.mpf]) -> tuple[mp.mpc, mp.mpc]:
    """Return (r, t) of a stack by the Airy recursion from the substrate up (mpmath)."""
    n0, layers, ns, lam, th = media(a)
    xi = n0 * mp.sin(th)
    idx = [mp.mpc(n0, 0)] + [n for n, _ in layers] + [ns]
    g, tau = r_o(pol, idx[-2], idx[-1], xi), t_o(pol, idx[-2], idx[-1], xi)
    for j in range(len(layers), 0, -1):
        n, d = layers[j - 1]
        beta = 2 * mp.pi * d * q_o(n, xi) / lam
        e1 = mp.exp(mp.j * beta)
        rj, tj = r_o(pol, idx[j - 1], n, xi), t_o(pol, idx[j - 1], n, xi)
        x = g * e1 * e1
        den = 1 + rj * x
        g, tau = (rj + x) / den, tj * tau * e1 / den
    return g, tau


@cached
def airy_rt(pol: str, a: list[mp.mpf]) -> tuple[mp.mpc, mp.mpc]:
    """Return (r, t) of one film by the Airy formula."""
    n0, layers, ns, lam, th = media(a)
    (n1, d), = layers
    xi = n0 * mp.sin(th)
    n0c = mp.mpc(n0, 0)
    r01, r12 = r_o(pol, n0c, n1, xi), r_o(pol, n1, ns, xi)
    t01, t12 = t_o(pol, n0c, n1, xi), t_o(pol, n1, ns, xi)
    beta = 2 * mp.pi * d * q_o(n1, xi) / lam
    e1, e2 = mp.exp(mp.j * beta), mp.exp(2 * mp.j * beta)
    den = 1 + r01 * r12 * e2
    return (r01 + r12 * e2) / den, t01 * t12 * e1 / den


def stack_power(pol: str, a: list[mp.mpf], t: mp.mpc) -> mp.mpf:
    """Return the transmittance into the substrate of a stack with total coefficient t."""
    n0, _, ns, _, th = media(a)
    xi = n0 * mp.sin(th)
    n0c = mp.mpc(n0, 0)
    return power_t(pol, t, n0c, ns, (q_o(n0c, xi), q_o(ns, xi)))


Rt = Callable[[str, list[mp.mpf]], tuple[mp.mpc, mp.mpc]]


def _matrix_s(pol: str, a: list[mp.mpf]) -> tuple[mp.mpc, mp.mpc]:
    return matrix_rt(pol, a, route_s=True)


def coeff(rt: Rt, which: int) -> Callable[[str, list[mp.mpf]], mp.mpf]:
    """Return the oracle of the part of r (which 0) or t (which 1) that the variant names."""
    return lambda v, a: part(rt(pol_of(v), a)[which], v)


def reflectance(rt: Rt) -> Callable[[str, list[mp.mpf]], mp.mpf]:
    """Return the oracle of |r|^2."""
    return lambda v, a: abs(rt(v, a)[0]) ** 2


def transmittance(rt: Rt) -> Callable[[str, list[mp.mpf]], mp.mpf]:
    """Return the oracle of the transmittance."""
    return lambda v, a: stack_power(v, a, rt(v, a)[1])


def absorptance(rt: Rt) -> Callable[[str, list[mp.mpf]], mp.mpf]:
    """Return the oracle of 1 - R - T."""

    def f(v: str, a: list[mp.mpf]) -> mp.mpf:
        r, t = rt(v, a)
        return 1 - abs(r) ** 2 - stack_power(v, a, t)

    return f


AIRY, MATRIX, MATRIX_S, RECURSION = airy_rt, matrix_rt, _matrix_s, recursion_rt


# ---- incoherent ----------------------------------------------------------------------------------


def internal_o(_v: str, a: list[mp.mpf]) -> mp.mpf:
    """internal_transmittance, route O: exp(-4 pi d Im(q) / lambda)."""
    q = q_o(_cx(a, 0), a[3])
    return mp.exp(-4 * mp.pi * a[2] * q.imag / a[4])


def internal_s(_v: str, a: list[mp.mpf]) -> mp.mpf:
    """internal_transmittance, route S: |exp(i beta)|^2."""
    q = q_s(_cx(a, 0), a[3])
    return abs(mp.exp(2 * mp.pi * mp.j * a[2] * q / a[4])) ** 2


def _ratio(x: mp.mpf) -> mp.mpf:
    if x >= 1:
        msg = "the reflection series does not converge"
        raise no_value(msg)
    return 1 / (1 - x)


def _series(x: mp.mpf) -> mp.mpf:
    if x >= 1:
        msg = "the reflection series does not converge"
        raise no_value(msg)
    return mp.nsum(lambda n: x**n, [0, mp.inf])


def cascade_r(v: list[mp.mpf], geo: Callable[[mp.mpf], mp.mpf]) -> mp.mpf:
    """Return the incoherent reflectance of v = [Rf, Tf, Rf', Tf', Rb, a]."""
    fr, ft, frb, ftb, br, a = v
    return fr + ft * ftb * br * a * a * geo(frb * br * a * a)


def cascade_t(v: list[mp.mpf], geo: Callable[[mp.mpf], mp.mpf]) -> mp.mpf:
    """Return the incoherent transmittance of v = [Tf, Rf', Rb, Tb, a]."""
    ft, frb, br, bt, a = v
    return ft * bt * a * geo(frb * br * a * a)


def cascade_r_o(_v: str, a: list[mp.mpf]) -> mp.mpf:
    """cascade_reflectance, route O."""
    return cascade_r(a, _ratio)


def cascade_r_s(_v: str, a: list[mp.mpf]) -> mp.mpf:
    """cascade_reflectance, route S (the series)."""
    return cascade_r(a, _series)


def cascade_t_o(_v: str, a: list[mp.mpf]) -> mp.mpf:
    """cascade_transmittance, route O."""
    return cascade_t(a, _ratio)


def cascade_t_s(_v: str, a: list[mp.mpf]) -> mp.mpf:
    """cascade_transmittance, route S (the series)."""
    return cascade_t(a, _series)


def _slab_parts(pol: str, a: list[mp.mpf], *, route_s: bool) -> list[mp.mpf]:
    """Return fr, ft, frb, ftb, br, bt, A of a bare slab (args n0, re, im, d, exit, lam, angle)."""
    r_f, t_f, q_f = (r_s, t_s, q_s) if route_s else (r_o, t_o, q_o)
    n0, ns, d, ne, lam, th = mp.mpc(a[0], 0), _cx(a, 1), a[3], mp.mpc(a[4], 0), a[5], a[6]
    xi = a[0] * mp.sin(th)

    def rr(ni: mp.mpc, nt: mp.mpc) -> mp.mpf:
        return abs(r_f(pol, ni, nt, xi)) ** 2

    def tt(ni: mp.mpc, nt: mp.mpc) -> mp.mpf:
        return power_t(pol, t_f(pol, ni, nt, xi), ni, nt, (q_f(ni, xi), q_f(nt, xi)))

    q = q_f(ns, xi)
    att = mp.exp(-4 * mp.pi * d * q.imag / lam)
    return [rr(n0, ns), tt(n0, ns), rr(ns, n0), tt(ns, n0), rr(ns, ne), tt(ns, ne), att]


def slab_r_o(v: str, a: list[mp.mpf]) -> mp.mpf:
    """slab_reflectance, route O."""
    fr, ft, frb, ftb, br, _, att = _slab_parts(v, a, route_s=False)
    return cascade_r([fr, ft, frb, ftb, br, att], _ratio)


def slab_r_s(v: str, a: list[mp.mpf]) -> mp.mpf:
    """slab_reflectance, route S."""
    fr, ft, frb, ftb, br, _, att = _slab_parts(v, a, route_s=True)
    return cascade_r([fr, ft, frb, ftb, br, att], _series)


def slab_t_o(v: str, a: list[mp.mpf]) -> mp.mpf:
    """slab_transmittance, route O."""
    _, ft, frb, _, br, bt, att = _slab_parts(v, a, route_s=False)
    return cascade_t([ft, frb, br, bt, att], _ratio)


def slab_t_s(v: str, a: list[mp.mpf]) -> mp.mpf:
    """slab_transmittance, route S."""
    _, ft, frb, _, br, bt, att = _slab_parts(v, a, route_s=True)
    return cascade_t([ft, frb, br, bt, att], _series)


# ---- ellipsometry --------------------------------------------------------------------------------


def _rho(a: list[mp.mpf]) -> mp.mpc:
    rp, rs = _cx(a, 0), _cx(a, 2)
    if rp == 0 or rs == 0:
        msg = "a reflection coefficient is 0"
        raise no_value(msg)
    return rp / rs


def ellipsometric_o(v: str, a: list[mp.mpf]) -> mp.mpf:
    """ellipsometric_angles, route O: psi = atan |rho|, delta = arg rho."""
    rho = _rho(a)
    return mp.atan(abs(rho)) if v == "psi" else mp.arg(rho)


def ellipsometric_s(v: str, a: list[mp.mpf]) -> mp.mpf:
    """ellipsometric_angles, route S: psi = asin(|rp| / hypot), delta = arg rp - arg rs."""
    _rho(a)
    rp, rs = _cx(a, 0), _cx(a, 2)
    if v == "psi":
        return mp.asin(abs(rp) / mp.sqrt(abs(rp) ** 2 + abs(rs) ** 2))
    dl = mp.arg(rp) - mp.arg(rs)
    if dl > mp.pi:
        dl -= 2 * mp.pi
    if dl <= -mp.pi:
        dl += 2 * mp.pi
    return dl


def pseudo_o(v: str, a: list[mp.mpf]) -> mp.mpf:
    """pseudo_dielectric, route O: n0^2 sin^2 th (1 + tan^2 th ((1 - rho) / (1 + rho))^2)."""
    rho = _rho(a)
    if rho == -1:
        msg = "rho = -1"
        raise no_value(msg)
    n0, th = a[4], a[5]
    g = (1 - rho) / (1 + rho)
    return part(n0 * n0 * mp.sin(th) ** 2 * (1 + mp.tan(th) ** 2 * g * g), v)


def _bulk_rho(n0: mp.mpf, th: mp.mpf, eps: mp.mpc) -> mp.mpc:
    nt = branch(mp.sqrt(eps))
    xi = n0 * mp.sin(th)
    n0c = mp.mpc(n0, 0)
    return r_o("p", n0c, nt, xi) / r_o("s", n0c, nt, xi)


def pseudo_s(v: str, a: list[mp.mpf]) -> mp.mpf:
    """pseudo_dielectric, route S: the eps of a bulk medium whose rho equals the row's rho."""
    rho = _rho(a)
    n0, th = a[4], a[5]
    start = pseudo_o("re", a) + mp.j * pseudo_o("im", a)
    eps = mp.findroot(lambda e: _bulk_rho(n0, th, e) - rho, start * (1 + mp.mpf(10) ** -8),
                      tol=mp.mpf(10) ** -100)
    return part(eps, v)


# ---- angles --------------------------------------------------------------------------------------


def brewster_o(_v: str, a: list[mp.mpf]) -> mp.mpf:
    """brewster_angle, route O: atan(n2 / n1)."""
    return mp.atan(a[1] / a[0])


def brewster_s(_v: str, a: list[mp.mpf]) -> mp.mpf:
    """brewster_angle, route S: asin(n2 / sqrt(n1^2 + n2^2))."""
    return mp.asin(a[1] / mp.sqrt(a[0] ** 2 + a[1] ** 2))


def critical_o(_v: str, a: list[mp.mpf]) -> mp.mpf:
    """critical_angle, route O: asin(n2 / n1)."""
    if a[1] >= a[0]:
        msg = "no total internal reflection"
        raise no_value(msg)
    return mp.asin(a[1] / a[0])


def critical_s(_v: str, a: list[mp.mpf]) -> mp.mpf:
    """critical_angle, route S: acos(sqrt(n1^2 - n2^2) / n1) at high precision."""
    if a[1] >= a[0]:
        msg = "no total internal reflection"
        raise no_value(msg)
    with mp.workdps(HIGH):
        v = mp.acos(mp.sqrt(a[0] ** 2 - a[1] ** 2) / a[0])
    return +v


def refraction_o(_v: str, a: list[mp.mpf]) -> mp.mpf:
    """refraction_angle, route O: asin(n1 sin th / n2)."""
    s = a[0] * mp.sin(a[2]) / a[1]
    if s > 1:
        msg = "total internal reflection"
        raise no_value(msg)
    return mp.asin(s)


def refraction_s(_v: str, a: list[mp.mpf]) -> mp.mpf:
    """refraction_angle, route S: atan2(s, sqrt(1 - s^2)) at high precision."""
    with mp.workdps(HIGH):
        s = a[0] * mp.sin(a[2]) / a[1]
        if s > 1:
            msg = "total internal reflection"
            raise no_value(msg)
        v = mp.atan2(s, mp.sqrt(1 - s * s))
    return +v


# ---- colour --------------------------------------------------------------------------------------

DELTA = mp.mpf(6) / 29
INDEX = {"x": 0, "y": 1, "z": 2, "l": 0, "a": 1, "b": 2}


def _quarters(a: list[mp.mpf]) -> list[list[mp.mpf]]:
    n = len(a) // 4
    return [a[i * n:(i + 1) * n] for i in range(4)]


def tristimulus_o(v: str, a: list[mp.mpf]) -> mp.mpf:
    """tristimulus, route O: 100 sum(s w) / sum(y)."""
    s, *w = _quarters(a)
    den = mp.fsum(w[1])
    if den == 0:
        msg = "the sum of the y weights is 0"
        raise no_value(msg)
    return 100 * mp.fsum(si * wi for si, wi in zip(s, w[INDEX[v]], strict=True)) / den


def tristimulus_s(v: str, a: list[mp.mpf]) -> mp.mpf:
    """tristimulus, route S: the normalized weights, summed in reverse order."""
    s, *w = _quarters(a)
    den = mp.fsum(reversed(w[1]))
    k = 100 / den
    return mp.fdot(list(reversed(s)), [k * x for x in reversed(w[INDEX[v]])])


def chromaticity_o(v: str, a: list[mp.mpf]) -> mp.mpf:
    """chromaticity, route O: X / (X + Y + Z) or Y / (X + Y + Z)."""
    sm = a[0] + a[1] + a[2]
    if sm == 0:
        msg = "X + Y + Z = 0"
        raise no_value(msg)
    return a[INDEX[v]] / sm


def chromaticity_s(v: str, a: list[mp.mpf]) -> mp.mpf:
    """chromaticity, route S: 1 / (1 + (others) / component)."""
    i = INDEX[v]
    if a[i] == 0:
        return mp.mpf(0)
    others = mp.fsum(a[j] for j in range(3) if j != i)
    return 1 / (1 + others / a[i])


def _f_o(t: mp.mpf) -> mp.mpf:
    return mp.cbrt(t) if t > DELTA**3 else t / (3 * DELTA**2) + 4 / mp.mpf(29)


def _f_s(t: mp.mpf) -> mp.mpf:
    if t > mp.mpf(216) / 24389:
        return mp.exp(mp.ln(t) / 3)
    return (t * (mp.mpf(29) / 6) ** 2 + mp.mpf(4) / 29 * 3) / 3


def _lab(v: str, a: list[mp.mpf], f: Callable[[mp.mpf], mp.mpf]) -> mp.mpf:
    with mp.workdps(HIGH):
        fx, fy, fz = (f(a[i] / a[i + 3]) for i in range(3))
        out = {"l": 116 * fy - 16, "a": 500 * (fx - fy), "b": 200 * (fy - fz)}[v]
    return +out


def cielab_o(v: str, a: list[mp.mpf]) -> mp.mpf:
    """cielab, route O."""
    return _lab(v, a, _f_o)


def cielab_s(v: str, a: list[mp.mpf]) -> mp.mpf:
    """cielab, route S (exp-log cube root, other algebra of the linear segment)."""
    return _lab(v, a, _f_s)


# ---- quarter-wave stacks -------------------------------------------------------------------------


def quarter_o(_v: str, a: list[mp.mpf]) -> mp.mpf:
    """quarter_wave_thickness, route O: lambda / (4 sqrt(n^2 - xi^2))."""
    n, lam, xi = a
    if xi >= n:
        msg = "no propagating wave"
        raise no_value(msg)
    with mp.workdps(HIGH):
        v = lam / (4 * mp.sqrt(n * n - xi * xi))
    return +v


def quarter_s(_v: str, a: list[mp.mpf]) -> mp.mpf:
    """quarter_wave_thickness, route S: lambda / (4 n cos(asin(xi / n)))."""
    n, lam, xi = a
    if xi >= n:
        msg = "no propagating wave"
        raise no_value(msg)
    with mp.workdps(HIGH):
        v = lam / (4 * n * mp.cos(mp.asin(xi / n)))
    return +v


def bragg_o(_v: str, a: list[mp.mpf]) -> mp.mpf:
    """bragg_reflectance, route O: ((n0 - Y) / (n0 + Y))^2, Y = (nH / nL)^(2N) ns."""
    h, low, pairs, n0, ns = a
    y = (h / low) ** (2 * pairs) * ns
    return ((n0 - y) / (n0 + y)) ** 2


def bragg_s(_v: str, a: list[mp.mpf]) -> mp.mpf:
    """bragg_reflectance, route S: the transfer matrix of (HL)^N at its design wavelength."""
    h, low, pairs, n0, ns = a
    layers: list[mp.mpf] = []
    for _ in range(int(pairs)):
        layers += [h, mp.mpf(0), 1 / (4 * h), low, mp.mpf(0), 1 / (4 * low)]
    r, _ = matrix_rt("s", [n0, *layers, ns, mp.mpf(0), mp.mpf(1), mp.mpf(0)])
    return abs(r) ** 2


def bandwidth_o(_v: str, a: list[mp.mpf]) -> mp.mpf:
    """bragg_bandwidth, route O: (4 / pi) asin(|nH - nL| / (nH + nL))."""
    return 4 / mp.pi * mp.asin(abs(a[0] - a[1]) / (a[0] + a[1]))


def bandwidth_s(_v: str, a: list[mp.mpf]) -> mp.mpf:
    """bragg_bandwidth, route S: (4 / pi) atan(|nH - nL| / (2 sqrt(nH nL)))."""
    return 4 / mp.pi * mp.atan(abs(a[0] - a[1]) / (2 * mp.sqrt(a[0] * a[1])))


# ---- route X: numpy float64 of the textbook forms ------------------------------------------------


def _np_q(n: complex, xi: float) -> complex:
    q = complex(np.sqrt(np.complex128(n) ** 2 - xi**2))
    if q.imag < 0 or (q.imag == 0 and q.real < 0):
        q = -q
    return q


def _np_rt(pol: str, ni: complex, nt: complex, xi: float) -> tuple[complex, complex]:
    ci, ct = _np_q(ni, xi) / ni, _np_q(nt, xi) / nt
    if pol == "s":
        den = ni * ci + nt * ct
        return (ni * ci - nt * ct) / den, 2 * ni * ci / den
    den = nt * ci + ni * ct
    return (nt * ci - ni * ct) / den, 2 * ni * ci / den


def _np_flux(pol: str, n: complex, xi: float) -> float:
    q = _np_q(n, xi)
    return q.real if pol == "s" else (n * np.conj(q) / np.conj(n)).real


def _np_matrix(pol: str, v: list[float]) -> tuple[complex, complex, float]:
    n0 = v[0]
    layers = [(complex(v[i], v[i + 1]), v[i + 2]) for i in range(1, len(v) - 4, 3)]
    ns, lam, th = complex(v[-4], v[-3]), v[-2], v[-1]
    xi = n0 * math.sin(th)
    idx = [complex(n0, 0)] + [n for n, _ in layers] + [ns]
    r01, t01 = _np_rt(pol, idx[0], idx[1], xi)
    m = np.array([[1, r01], [r01, 1]], dtype=np.complex128) / t01
    with np.errstate(all="ignore"):
        for j, (n, d) in enumerate(layers, 1):
            delta = 2 * math.pi * d * _np_q(n, xi) / lam
            rj, tj = _np_rt(pol, idx[j], idx[j + 1], xi)
            prop = np.array([[np.exp(-1j * delta), 0], [0, np.exp(1j * delta)]])
            m = m @ prop @ np.array([[1, rj], [rj, 1]]) / tj
        r, t = m[1, 0] / m[0, 0], 1 / m[0, 0]
    tt = abs(t) ** 2 * _np_flux(pol, ns, xi) / _np_flux(pol, complex(n0, 0), xi)
    return complex(r), complex(t), float(tt)


def _x_stack(kind: str) -> Callable[[str, list[float]], float | None]:
    def f(variant: str, v: list[float]) -> float | None:
        r, t, tt = _np_matrix(pol_of(variant), v)
        out = {"r": r, "t": t}
        if kind in out:
            z = out[kind]
            return z.real if variant.endswith("re") else z.imag
        rr = abs(r) ** 2
        return {"R": rr, "T": tt, "A": 1 - rr - tt}[kind]

    return f


def _x_iface(kind: str) -> Callable[[str, list[float]], float | None]:
    def f(variant: str, v: list[float]) -> float | None:
        pol = pol_of(variant)
        ni, nt, xi = complex(v[0], v[1]), complex(v[2], v[3]), v[4]
        r, t = _np_rt(pol, ni, nt, xi)
        if kind == "r":
            return r.real if variant.endswith("re") else r.imag
        if kind == "t":
            return t.real if variant.endswith("re") else t.imag
        if kind == "R":
            return abs(r) ** 2
        return abs(t) ** 2 * _np_flux(pol, nt, xi) / _np_flux(pol, ni, xi)

    return f


def _x_q(variant: str, v: list[float]) -> float:
    q = _np_q(complex(v[0], v[1]), v[2])
    return q.real if variant == "re" else q.imag


def _x_internal(_v: str, v: list[float]) -> float:
    q = _np_q(complex(v[0], v[1]), v[3])
    return math.exp(-4 * math.pi * v[2] * q.imag / v[4])


def _x_cascade_r(_v: str, v: list[float]) -> float:
    fr, ft, frb, ftb, br, a = v
    return fr + ft * ftb * br * a * a / (1 - frb * br * a * a)


def _x_cascade_t(_v: str, v: list[float]) -> float:
    ft, frb, br, bt, a = v
    return ft * bt * a / (1 - frb * br * a * a)


def _x_slab(kind: str) -> Callable[[str, list[float]], float | None]:
    def f(variant: str, v: list[float]) -> float | None:
        n0, ns, d, ne, lam, th = complex(v[0], 0), complex(v[1], v[2]), v[3], complex(v[4], 0), \
            v[5], v[6]
        xi = v[0] * math.sin(th)

        def rr(a: complex, b: complex) -> float:
            return abs(_np_rt(variant, a, b, xi)[0]) ** 2

        def tt(a: complex, b: complex) -> float:
            t = _np_rt(variant, a, b, xi)[1]
            return abs(t) ** 2 * _np_flux(variant, b, xi) / _np_flux(variant, a, xi)

        att = math.exp(-4 * math.pi * d * _np_q(ns, xi).imag / lam)
        x = rr(ns, n0) * rr(ns, ne) * att * att
        if kind == "R":
            return rr(n0, ns) + tt(n0, ns) * tt(ns, n0) * rr(ns, ne) * att * att / (1 - x)
        return tt(n0, ns) * tt(ns, ne) * att / (1 - x)

    return f


def _x_ellipsometric(variant: str, v: list[float]) -> float:
    rho = complex(v[0], v[1]) / complex(v[2], v[3])
    return math.atan(abs(rho)) if variant == "psi" else float(np.angle(rho))


def _x_pseudo(variant: str, v: list[float]) -> float:
    rho = complex(v[0], v[1]) / complex(v[2], v[3])
    n0, th = v[4], v[5]
    e = n0 * n0 * math.sin(th) ** 2 * (1 + math.tan(th) ** 2 * ((1 - rho) / (1 + rho)) ** 2)
    return e.real if variant == "re" else e.imag


def _x_angles(kind: str) -> Callable[[str, list[float]], float | None]:
    def f(_v: str, v: list[float]) -> float | None:
        if kind == "brewster":
            return math.atan(v[1] / v[0])
        if kind == "critical":
            return math.asin(v[1] / v[0])
        return math.asin(v[0] * math.sin(v[2]) / v[1])

    return f


def _x_tristimulus(variant: str, v: list[float]) -> float:
    a = np.array(v)
    s, wx, wy, wz = np.split(a, 4)
    w = {"x": wx, "y": wy, "z": wz}[variant]
    return float(100 * np.sum(s * w) / np.sum(wy))


def _x_chromaticity(variant: str, v: list[float]) -> float:
    return v[INDEX[variant]] / (v[0] + v[1] + v[2])


def _x_cielab(variant: str, v: list[float]) -> float:
    def f(t: float) -> float:
        return t ** (1 / 3) if t > (6 / 29) ** 3 else t / (3 * (6 / 29) ** 2) + 4 / 29

    fx, fy, fz = (f(v[i] / v[i + 3]) for i in range(3))
    return {"l": 116 * fy - 16, "a": 500 * (fx - fy), "b": 200 * (fy - fz)}[variant]


def _x_quarter(_v: str, v: list[float]) -> float:
    n, lam, xi = v
    return lam / (4 * math.sqrt(n * n - xi * xi))


def _x_bragg(_v: str, v: list[float]) -> float:
    h, low, pairs, n0, ns = v
    y = (h / low) ** (2 * pairs) * ns
    return ((n0 - y) / (n0 + y)) ** 2


def _x_bandwidth(_v: str, v: list[float]) -> float:
    return 4 / math.pi * math.asin(abs(v[0] - v[1]) / (v[0] + v[1]))


ROUTE_X: dict[str, Callable[[str, list[float]], float | None]] = {
    "normal_index": _x_q,
    "fresnel_reflection": _x_iface("r"),
    "fresnel_transmission": _x_iface("t"),
    "interface_reflectance": _x_iface("R"),
    "interface_transmittance": _x_iface("T"),
    "film_reflection": _x_stack("r"),
    "film_transmission": _x_stack("t"),
    "film_reflectance": _x_stack("R"),
    "film_transmittance": _x_stack("T"),
    "stack_reflection": _x_stack("r"),
    "stack_transmission": _x_stack("t"),
    "stack_reflectance": _x_stack("R"),
    "stack_transmittance": _x_stack("T"),
    "stack_absorptance": _x_stack("A"),
    "internal_transmittance": _x_internal,
    "cascade_reflectance": _x_cascade_r,
    "cascade_transmittance": _x_cascade_t,
    "slab_reflectance": _x_slab("R"),
    "slab_transmittance": _x_slab("T"),
    "ellipsometric_angles": _x_ellipsometric,
    "pseudo_dielectric": _x_pseudo,
    "brewster_angle": _x_angles("brewster"),
    "critical_angle": _x_angles("critical"),
    "refraction_angle": _x_angles("refraction"),
    "tristimulus": _x_tristimulus,
    "chromaticity": _x_chromaticity,
    "cielab": _x_cielab,
    "quarter_wave_thickness": _x_quarter,
    "bragg_reflectance": _x_bragg,
    "bragg_bandwidth": _x_bandwidth,
}


def x_value(fname: str, variant: str, args: list[float]) -> float | None:
    """Return the route X value of a row (numpy float64 of the textbook form)."""
    with np.errstate(all="ignore"):
        return ROUTE_X[fname](variant, args)
