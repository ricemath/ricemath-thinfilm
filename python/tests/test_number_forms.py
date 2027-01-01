"""Check automatic number forms and their generated registry coverage."""

from __future__ import annotations

from fractions import Fraction

import pyrmaththinfilm as tf
import pytest


def test_exact_dispatch() -> None:
    """Given exact inputs, when an exact formula runs, then it returns a Fraction."""
    result = tf.quarter_wave_ar_reflectance(1, 2, 4)
    assert isinstance(result, Fraction)
    assert result == Fraction(0)


def test_large_integer() -> None:
    """Given an unrepresentable integer, when rounded or mixed forms run, then they fail."""
    with pytest.raises(ValueError, match=r"exact|represent"):
        tf.brewster_angle(2**53 + 1, 1)
    with pytest.raises(ValueError, match=r"exact|represent"):
        tf.brewster_angle(2**53 + 1, 1.0)


def test_bool_refused() -> None:
    """Given bool in a real slot, when called, then it is refused."""
    with pytest.raises(TypeError):
        tf.brewster_angle(incident=True, transmitted=1.0)
