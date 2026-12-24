"""Small stand-in for an uncertain number: nominal, std_dev, operators, covariance."""

from __future__ import annotations

import itertools
import math

_ids = itertools.count()
_Terms = dict[int, tuple[float, float]]


class U:
    """First-order number: nominal value plus a linear map over independent base variables."""

    def __init__(
        self, nominal: float, std_dev: float = 0.0, _terms: _Terms | None = None
    ) -> None:
        """Make a base variable (std_dev above 0) or an exact number."""
        self.nominal = nominal
        if _terms is None:
            _terms = {next(_ids): (1.0, std_dev)} if std_dev else {}
        self._terms = _terms

    @property
    def std_dev(self) -> float:
        """Standard deviation of the independent base variables."""
        return math.sqrt(sum((c * s) ** 2 for c, s in self._terms.values()))

    def covariance(self, other: U) -> float:
        """Covariance with another number of this class."""
        total = 0.0
        for key, (c, s) in self._terms.items():
            if key in other._terms:  # noqa: SLF001
                total += c * other._terms[key][0] * s * s  # noqa: SLF001
        return total

    @staticmethod
    def _lift(other: U | float) -> U:
        return other if isinstance(other, U) else U(float(other), _terms={})

    def __add__(self, other: U | float) -> U:
        """Add; the base variables combine."""
        other = self._lift(other)
        terms = dict(self._terms)
        for key, (c, s) in other._terms.items():  # noqa: SLF001
            terms[key] = (terms[key][0] + c, s) if key in terms else (c, s)
        return U(self.nominal + other.nominal, _terms=terms)

    __radd__ = __add__

    def __neg__(self) -> U:
        """Negate."""
        return U(-self.nominal, _terms={k: (-c, s) for k, (c, s) in self._terms.items()})

    def __sub__(self, other: U | float) -> U:
        """Subtract."""
        return self + (-self._lift(other))

    def __rsub__(self, other: U | float) -> U:
        """Subtract from."""
        return self._lift(other) - self

    def __mul__(self, other: U | float) -> U:
        """Multiply to first order."""
        other = self._lift(other)
        terms = {k: (c * other.nominal, s) for k, (c, s) in self._terms.items()}
        for key, (c, s) in other._terms.items():  # noqa: SLF001
            same = terms[key][0] if key in terms else 0.0
            terms[key] = (same + c * self.nominal, s)
        return U(self.nominal * other.nominal, _terms=terms)

    __rmul__ = __mul__
