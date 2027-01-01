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


def test_registry_coverage() -> None:
    """Given every registry form, when coverage runs, then it exists or has a page reason."""
    import csv
    from pathlib import Path

    from pyrmaththinfilm._number_forms import FORMS

    root = Path(__file__).resolve().parents[2]
    page = (root / "python/README.md").read_text().split("## Number types")[1]
    rows = csv.DictReader((root / "docs/number-forms.tsv").open(), delimiter="\t")
    for row in rows:
        name = row["function"]
        if all(row[k] == "-" for k in ("f32", "ratio", "integer")):
            continue
        if name not in FORMS:
            assert f"`{name}`" in page, name
            continue
        params, _, _, single, ratio, integer = FORMS[name]
        assert callable(getattr(tf, name))
        assert list(__import__("inspect").signature(getattr(tf, name)).parameters) == params
        assert row["f32"] == "-" or (single and callable(getattr(tf, name + "_f32")))
        assert row["ratio"] == "-" or ratio != "-" or f"`{name}`" in page
        assert row["integer"] == "-" or integer or f"`{name}`" in page


def _parts(value: object) -> tuple:
    if isinstance(value, (float, int, Fraction)):
        return (value,)
    return tuple(value)


def _example_cases() -> list:
    from number_examples import EXAMPLES
    from pyrmaththinfilm._number_forms import FORMS

    return [
        (name, form)
        for name in EXAMPLES
        for form in ("plain", "f32", "ratio", "integer")
        if form in {"plain", "f32"} or FORMS[name][4] != "-"
    ]


@pytest.mark.parametrize(("name", "form"), _example_cases())
def test_registry_examples(name: str, form: str) -> None:
    """Given each listed example, when each form runs, then it matches plain or exact output."""
    import struct

    from number_examples import EXAMPLES
    from pyrmaththinfilm import _functions
    from pyrmaththinfilm._number_forms import FORMS

    example, formula = EXAMPLES[name]
    args = list(example(tf))
    codes = FORMS[name][1]
    suffix = "_f32" if form == "f32" else ""
    if form in {"ratio", "integer"}:
        args = [Fraction(v) if k == "T" else v for v, k in zip(args, codes, strict=True)]
        # Fractions with denominator 1 exercise Python's int dispatch without changing the example.
        if form == "integer":
            args = [int(v) if isinstance(v, Fraction) and v.denominator == 1 else v for v in args]
    expected_args = [float(v) if isinstance(v, Fraction) else v for v in args]
    expected = _functions.FUNCTIONS[name + suffix](*expected_args)
    result = getattr(tf, name + suffix)(*args)
    if form in {"ratio", "integer"} and formula is not None:
        assert isinstance(result, Fraction)
        assert result == formula(*[Fraction(v) for v in args])
    else:
        fmt = "f" if form == "f32" else "d"
        assert [struct.pack(fmt, v) for v in _parts(result)] == [
            struct.pack(fmt, v) for v in _parts(expected)
        ]


def test_float32_dispatch() -> None:
    """Given float32 inputs, when the plain name runs, then it uses the single form."""
    import numpy as np
    from number_examples import EXAMPLES
    from pyrmaththinfilm._number_forms import FORMS

    for name, (example, _) in EXAMPLES.items():
        codes = FORMS[name][1]
        if set(codes) - {"T", "U"}:
            continue
        args = [np.float32(v) if k == "T" else v for v, k in zip(example(tf), codes, strict=True)]
        actual, expected = getattr(tf, name)(*args), getattr(tf, name + "_f32")(*args)
        assert _parts(actual) == _parts(expected), name


def test_boundaries() -> None:
    """Given invalid number representations, when called, then they fail without truncation."""
    with pytest.raises(ZeroDivisionError):
        tf.ideal_ar_index(Fraction(1, 0), Fraction(4))
    with pytest.raises(ValueError, match="float32 range"):
        tf.ideal_ar_index_f32(1.0, 1e40)
    with pytest.raises(OverflowError):
        tf.ideal_ar_index(2**63, 1)
    with pytest.raises(TypeError, match="ratio form"):
        tf.chromaticity([Fraction(1), Fraction(2), Fraction(3)])
    assert isinstance(tf.quarter_wave_ar_reflectance(2**53 + 1, 2, 4), Fraction)
