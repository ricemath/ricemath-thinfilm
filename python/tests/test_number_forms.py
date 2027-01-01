"""Check automatic number forms and their generated registry coverage."""

from __future__ import annotations

import ast
import csv
import inspect
import struct
import subprocess
import sys
from collections.abc import Callable, Iterable
from fractions import Fraction
from pathlib import Path
from typing import cast

import numpy as np
import pyrmaththinfilm as tf
import pytest
from number_examples import EXAMPLES
from pyrmaththinfilm import _errors, _functions
from pyrmaththinfilm._number_forms import FORMS


def test_existing_stub_signatures() -> None:
    """Given existing signatures, when forms are generated, then every signature remains."""
    package = Path(__file__).resolve().parents[1]
    original = ast.parse((package / "tools/number_forms.pyi.in").read_text())
    generated = ast.parse((package / "pyrmaththinfilm/__init__.pyi").read_text())
    signatures = {
        (node.name, ast.dump(node.args), ast.dump(node.returns))
        for node in generated.body
        if isinstance(node, ast.FunctionDef) and node.returns is not None
    }
    for node in original.body:
        if isinstance(node, ast.FunctionDef) and node.returns is not None:
            assert (node.name, ast.dump(node.args), ast.dump(node.returns)) in signatures, node.name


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
        assert list(inspect.signature(getattr(tf, name)).parameters) == params
        assert row["f32"] == "-" or (single and callable(getattr(tf, name + "_f32")))
        assert row["ratio"] == "-" or ratio != "-" or f"`{name}`" in page
        assert row["integer"] == "-" or integer or f"`{name}`" in page


def _parts(value: object) -> tuple:
    if isinstance(value, (float, int, Fraction)):
        return (value,)
    assert isinstance(value, Iterable)
    return tuple(value)


def _example_cases() -> list:

    return [
        (name, form)
        for name in EXAMPLES
        for form in ("plain", "f32", "ratio", "integer")
        if form in {"plain", "f32"} or FORMS[name][4] != "-"
    ]


@pytest.mark.parametrize(("name", "form"), _example_cases())
def test_registry_examples(name: str, form: str) -> None:
    """Given each listed example, when each form runs, then it matches plain or exact output."""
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
        cast("Callable[..., object]", tf.chromaticity)([Fraction(1), Fraction(2), Fraction(3)])
    with pytest.raises(tf.NoValueError, match="does not fit"):
        tf.quarter_wave_ar_reflectance(2**53 + 1, 2, 4)


@pytest.mark.parametrize("name", [n for n, f in FORMS.items() if f[4] != "-"])
def test_large_integer_each_ratio(name: str) -> None:
    """Given a large integer, when each rounded ratio form runs, then conversion fails."""
    args = list(EXAMPLES[name][0](tf))
    codes = FORMS[name][1]
    args = [Fraction(v) if k == "T" else v for v, k in zip(args, codes, strict=True)]
    args[codes.index("T")] = 2**53 + 1
    if FORMS[name][4] != "exact":
        with pytest.raises(ValueError, match=r"exact|represent"):
            getattr(tf, name)(*args)
    else:
        try:
            result = getattr(tf, name)(*args)
        except (ValueError, ArithmeticError):
            return
        assert isinstance(result, Fraction)


def test_no_numpy_import() -> None:
    """Given a fresh process, when imported and used, then NumPy is not imported."""
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys; import pyrmaththinfilm as t; "
                "assert 'numpy' not in sys.modules; assert t.ideal_ar_index(1, 4) == 2.0; "
                "assert 'numpy' not in sys.modules"
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
        timeout=10,
    )
    assert result.returncode == 0, result.stderr


def test_mixed_and_keywords() -> None:
    """Given mixed or keyword arguments, when dispatched, then the plain form stays available."""
    result = tf.quarter_wave_ar_reflectance(ambient=1, film=2, substrate=4.0)
    assert isinstance(result, float)
    assert abs(result) < 1e-15
    result = tf.quarter_wave_ar_reflectance(Fraction(1), Fraction(2), 4.0)
    assert isinstance(result, float)
    with pytest.raises(TypeError, match="bool"):
        tf.chromaticity([1.0, True, 2.0])


@pytest.mark.parametrize("name", [n for n, f in FORMS.items() if "T" in f[1]])
def test_float32_range_each_function(name: str) -> None:
    """Given an out-of-range real, when each single form runs, then it rejects overflow."""
    if name not in EXAMPLES:
        pytest.fail(f"no registry example for {name}")
    args = list(EXAMPLES[name][0](tf))
    args[FORMS[name][1].index("T")] = 1e40
    with pytest.raises(ValueError, match="float32 range"):
        getattr(tf, name + "_f32")(*args)


@pytest.mark.parametrize("name", [n for n, f in FORMS.items() if f[5]])
def test_integer_dispatch_each_function(name: str) -> None:
    """Given integer real inputs, when called, then dispatch matches the plain form."""
    args = [
        int(v) if k == "T" else v
        for v, k in zip(EXAMPLES[name][0](tf), FORMS[name][1], strict=True)
    ]
    float_args = [float(v) if k == "T" else v for v, k in zip(args, FORMS[name][1], strict=True)]
    failure = None
    expected = None
    try:
        expected = _functions.FUNCTIONS[name](*float_args)
    except _errors.ThinfilmError as error:
        # Integer examples can cross an optical domain boundary in either backend.
        failure = (error.kind, error.name)
    if failure is not None:
        with pytest.raises(tf.ThinfilmError) as raised:
            getattr(tf, name)(*args)
        assert (raised.value.kind, raised.value.name) == failure
        return
    result = getattr(tf, name)(*args)
    if FORMS[name][4] == "exact":
        assert isinstance(result, Fraction)
        assert result == EXAMPLES[name][1](*[Fraction(v) for v in args])
    else:
        assert [struct.pack("d", v) for v in _parts(result)] == [
            struct.pack("d", v) for v in _parts(expected)
        ]
