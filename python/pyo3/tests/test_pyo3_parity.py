"""The pyo3 functions equal the ctypes functions of python/pyrmaththinfilm.

Each test compares the two layers in one process; no expected value is typed here.
"""

from __future__ import annotations

import array
import ast
import ctypes
import importlib
import inspect
import math
import sys
import threading
import time
from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from collections.abc import Callable
    from pathlib import Path
    from types import ModuleType

# Names of __all__ that have no meaning for the pyo3 module (it loads no C library).
NOT_IN_PYO3 = {"LibraryNotFoundError"}

# Inputs by C argument kind and parameter name; a name that is not here takes 0.5.
REALS = {
    "incident": 1.5,
    "transmitted": 1.0,
    "angle": 0.9,
    "wavelength": 550.0,
    "roughness": 2.0,
    "tangential_index": 0.3,
    "ambient": 1.0,
    "exit": 1.52,
    "thickness": 120.0,
    "film_index": 1.38,
    "order": 2.0,
    "wavelength_1": 500.0,
    "wavelength_2": 600.0,
    "front_reflectance": 0.04,
    "front_transmittance": 0.96,
    "front_reflectance_back": 0.04,
    "front_transmittance_back": 0.96,
    "back_reflectance": 0.05,
    "back_transmittance": 0.95,
    "internal": 0.9,
    "index": 1.5,
    "high": 2.3,
    "low": 1.45,
    "substrate": 1.52,
    "film": 1.38,
    "outer": 2.0,
    "inner": 1.6,
    "psi": 0.5,
    "delta": 1.0,
    "depth": 10.0,
}
COMPLEX = {"incident": 1.0, "transmitted": complex(1.5, 0.01), "r_p": complex(0.2, 0.1)}
LAYERS = [(complex(1.45, 0.0), 100.0), (complex(2.0, 0.01), 50.0)]
TRIPLES = {"white": (95.047, 100.0, 108.883), "lab2": (52.0, 18.0, -12.0)}
SPECTRUM = [0.1, 0.4, 0.9, 0.6, 0.2]


@pytest.fixture(scope="session")
def ctypes_package(ctypes_errors: ModuleType) -> ModuleType:
    """Return the ctypes package of the source tree (loaded by the ctypes_errors fixture)."""
    return sys.modules[ctypes_errors.__name__.rpartition(".")[0]]


def _part(ctypes_package: ModuleType, name: str) -> ModuleType:
    return importlib.import_module(f"{ctypes_package.__name__}.{name}")


def _functions(ctypes_package: ModuleType) -> dict[str, Callable[..., object]]:
    return _part(ctypes_package, "_functions").FUNCTIONS


def _value(kind: str, name: str) -> object:
    fixed = {"P": 0, "U": 3, "I": 1, "L": (complex(1.38, 0.001), 120.0), "M": LAYERS, "A": SPECTRUM}
    by_name = {
        "C": COMPLEX.get(name, complex(1.52, 0.0)),
        "V": TRIPLES.get(name, (40.0, 42.0, 30.0)),
    }
    return fixed.get(kind, by_name.get(kind, REALS.get(name, 0.5)))


def _arguments(ctypes_package: ModuleType, name: str) -> dict[str, object]:
    base = name.removesuffix("_f32")
    kinds = [k for k in _part(ctypes_package, "_native").PROTOTYPES[base][0].split() if k != "N"]
    params = list(inspect.signature(_functions(ctypes_package)[name]).parameters)
    return {p: _value(k, p) for p, k in zip(params, kinds, strict=True)}


def _outcome(function: Callable[..., object], *args: object, **kwargs: object) -> tuple:
    try:
        result = function(*args, **kwargs)
    except (ArithmeticError, ValueError, TypeError, RuntimeError, ctypes.ArgumentError) as error:
        return ("error", type(error).__name__, getattr(error, "status", None))
    numbers = (result,) if isinstance(result, float) else tuple(result)  # type: ignore[call-overload]
    return ("ok", type(result).__name__, numbers)


def _same(left: tuple, right: tuple, *, single: bool) -> bool:
    if left[:2] != right[:2] or left[0] == "error":
        return left == right
    tolerance = 1e-6 if single else 1e-12
    return len(left[2]) == len(right[2]) and all(
        math.isclose(a, b, rel_tol=tolerance, abs_tol=tolerance)
        or (math.isnan(a) and math.isnan(b))
        for a, b in zip(left[2], right[2], strict=True)
    )


def test_every_public_name_exists(ctypes_package: ModuleType, native: ModuleType) -> None:
    """Given both layers, when the public names are compared, then each exists in pyo3."""
    names = set(ctypes_package.__all__) - NOT_IN_PYO3
    missing = sorted(name for name in names if not hasattr(native, name))
    assert not missing
    assert len(_functions(ctypes_package)) == 2 * len(_part(ctypes_package, "_functions").TABLE)


def test_signatures_are_equal(ctypes_package: ModuleType, native: ModuleType) -> None:
    """Given each function, when the signatures are compared, then they are equal."""
    for name, function in _functions(ctypes_package).items():
        expected = [
            (p.name, p.kind, p.default) for p in inspect.signature(function).parameters.values()
        ]
        found = [
            (p.name, p.kind, p.default)
            for p in inspect.signature(getattr(native, name)).parameters.values()
        ]
        assert found == expected, name


def test_results_and_f32_forms(ctypes_package: ModuleType, native: ModuleType) -> None:
    """Given each function in f64 and f32 form, when both layers run it, then results agree."""
    for name, function in _functions(ctypes_package).items():
        arguments = _arguments(ctypes_package, name)
        expected = _outcome(function, **arguments)
        found = _outcome(getattr(native, name), **arguments)
        assert _same(found, expected, single=name.endswith("_f32")), (
            name,
            found,
            expected,
        )
        positional = _outcome(getattr(native, name), *arguments.values())
        assert _same(positional, expected, single=name.endswith("_f32")), name


ERROR_CASES = (
    ("brewster_angle", {"incident": -1.0}),
    ("critical_angle", {"incident": 1.0, "transmitted": 1.5}),
    ("fresnel_reflection", {"polarization": 7}),
    ("stack_reflectance", {"polarization": 2}),
    ("stack_reflectance", {"layers": LAYERS * 40}),
    ("incoherent_stack_reflectance", {"layers": LAYERS * 40}),
    ("stack_ellipsometric_angles", {"layers": LAYERS * 40}),
    ("stack_flux_at", {"layer": 9}),
    ("chromaticity", {"xyz": (1.0, 2.0)}),
    ("chromaticity", {"xyz": (0.0, 0.0, 0.0)}),
    ("chromaticity", {"xyz": ("a", 1.0, 2.0)}),
    ("cielab", {"xyz": 5}),
    ("film_reflectance", {"film": (1.38,)}),
    ("film_reflectance", {"film": (1.38, "thick")}),
    ("normal_index", {"index": "x"}),
    (
        "tristimulus",
        {"spectrum": [], "x_weights": [], "y_weights": [], "z_weights": []},
    ),
    ("tristimulus", {"spectrum": [math.nan] * 5}),
    ("quarter_wave_thickness", {"wavelength": -1.0}),
)


@pytest.mark.parametrize(("name", "change"), ERROR_CASES)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_error_classes_are_equal(
    ctypes_package: ModuleType, native: ModuleType, name: str, change: dict, suffix: str
) -> None:
    """Given an input that makes ctypes raise, when pyo3 gets it, then the class is the same."""
    arguments = _arguments(ctypes_package, name + suffix) | change
    expected = _outcome(_functions(ctypes_package)[name + suffix], **arguments)
    found = _outcome(getattr(native, name + suffix), **arguments)
    assert expected[0] == "error", expected
    assert found == expected


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_scalar_of_wrong_type(ctypes_package: ModuleType, native: ModuleType, suffix: str) -> None:
    """A str for a real argument: ctypes raises its own ArgumentError, pyo3 raises TypeError.

    This is the one known difference of error class: ctypes.ArgumentError exists only in ctypes.
    """
    name = "brewster_angle" + suffix
    expected = _outcome(_functions(ctypes_package)[name], "1.5", 1.0)
    assert expected[:2] == ("error", "ArgumentError")
    assert _outcome(getattr(native, name), "1.5", 1.0)[:2] == ("error", "TypeError")


def _buffers() -> list[tuple[str, object, str]]:
    doubles = array.array("d", SPECTRUM)
    strided = array.array("d", [v for v in SPECTRUM for _ in range(2)])
    return [
        ("array.array d", doubles, ""),
        ("array.array f", array.array("f", SPECTRUM), "_f32"),
        ("array.array d to f32", doubles, "_f32"),
        ("memoryview", memoryview(doubles), ""),
        ("bytes-like memoryview", memoryview(doubles.tobytes()), ""),
        ("cast memoryview", memoryview(doubles.tobytes()).cast("d"), ""),
        ("non-contiguous memoryview", memoryview(strided)[::2], ""),
        ("non-contiguous memoryview f32", memoryview(strided)[::2], "_f32"),
        (
            "two-dimensional memoryview",
            memoryview(doubles.tobytes()).cast("B", (5, 8)),
            "",
        ),
        ("tuple", tuple(SPECTRUM), ""),
    ]


@pytest.mark.parametrize(("label", "buffer", "suffix"), _buffers())
def test_buffer_protocol_inputs(
    ctypes_package: ModuleType,
    native: ModuleType,
    label: str,
    buffer: object,
    suffix: str,
) -> None:
    """Given a buffer input, when pyo3 gets it, then the outcome equals the ctypes outcome."""
    weights = (buffer, buffer, buffer, buffer)
    expected = _outcome(_functions(ctypes_package)["tristimulus" + suffix], *weights)
    found = _outcome(getattr(native, "tristimulus" + suffix), *weights)
    assert _same(found, expected, single=bool(suffix)), label


def test_gil_is_released_around_pure_math(native: ModuleType) -> None:
    """Given a long tristimulus call, when a second thread runs, then it progresses meanwhile."""
    values = array.array("d", [0.5]) * 4_000_000
    ticks: list[float] = []
    stop = threading.Event()

    def count() -> None:
        while not stop.is_set():
            ticks.append(time.perf_counter())
            time.sleep(0.0002)

    worker = threading.Thread(target=count)
    worker.start()
    try:
        time.sleep(0.01)
        windows = []
        for _ in range(5):
            start = time.perf_counter()
            native.tristimulus(values, values, values, values)
            windows.append((start, time.perf_counter()))
    finally:
        stop.set()
        worker.join()
    inside = sum(1 for t in ticks for start, end in windows if start < t < end)
    assert inside >= 3 * len(windows), (inside, windows)


def _stub_parameters(tree: ast.Module) -> dict[str, list[str]]:
    functions: dict[str, list[str]] = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            functions[node.name] = [a.arg for a in node.args.args]
    for node in tree.body:
        if (
            isinstance(node, ast.Assign)
            and isinstance(node.value, ast.Name)
            and node.value.id in functions
        ):
            for target in node.targets:
                assert isinstance(target, ast.Name)
                functions[target.id] = functions[node.value.id]
    return functions


def test_stubs_match_the_module(root: Path, ctypes_package: ModuleType, native: ModuleType) -> None:
    """Given the .pyi stubs, when each stub is compared with the pyo3 function, then they agree."""
    folder = root / "python" / "pyrmaththinfilm"
    public = _stub_parameters(ast.parse((folder / "__init__.pyi").read_text(encoding="utf-8")))
    own_tree = ast.parse((folder / "_native_pyo3.pyi").read_text(encoding="utf-8"))
    own = _stub_parameters(own_tree)
    # ruff's isort puts each `as` import in its own statement, so collect the names of all of them.
    imported = {
        alias.name
        for node in own_tree.body
        if isinstance(node, ast.ImportFrom) and node.level == 1
        for alias in node.names
    }
    assert imported >= set(public)
    stubs = public | own
    names = [*_functions(ctypes_package), "check", "raise_core_error"]
    for name in names:
        parameters = list(inspect.signature(getattr(native, name)).parameters)
        assert stubs.get(name) == parameters, name
