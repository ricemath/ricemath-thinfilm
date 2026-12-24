"""Small stand-in for an uncertain number: nominal, std_dev, operators, covariance."""

from __future__ import annotations

import itertools
import math

_ids = itertools.count()


class U:
    """First-order number: nominal value plus a linear map over independent base variables."""

    def __init__(self, nominal, std_dev=0.0, _terms=None):
        self.nominal = nominal
        if _terms is None:
            _terms = {next(_ids): (1.0, std_dev)} if std_dev else {}
        self._terms = _terms

    @property
    def std_dev(self):
        return math.sqrt(sum((c * s) ** 2 for c, s in self._terms.values()))

    def covariance(self, other):
        total = 0.0
        for key, (c, s) in self._terms.items():
            if key in other._terms:
                total += c * other._terms[key][0] * s * s
        return total

    def _lift(self, other):
        return other if isinstance(other, U) else U(float(other), _terms={})

    def __add__(self, other):
        other = self._lift(other)
        terms = dict(self._terms)
        for key, (c, s) in other._terms.items():
            terms[key] = (terms[key][0] + c, s) if key in terms else (c, s)
        return U(self.nominal + other.nominal, _terms=terms)

    __radd__ = __add__

    def __neg__(self):
        return U(-self.nominal, _terms={k: (-c, s) for k, (c, s) in self._terms.items()})

    def __sub__(self, other):
        return self + (-self._lift(other))

    def __rsub__(self, other):
        return self._lift(other) - self

    def __mul__(self, other):
        other = self._lift(other)
        terms = {k: (c * other.nominal, s) for k, (c, s) in self._terms.items()}
        for key, (c, s) in other._terms.items():
            terms[key] = (
                (terms[key][0] + c * self.nominal, s) if key in terms else (c * self.nominal, s)
            )
        return U(self.nominal * other.nominal, _terms=terms)

    __rmul__ = __mul__
