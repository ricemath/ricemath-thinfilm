"""Replay Rust core bit patterns through the public ctypes package."""

from __future__ import annotations

import ast
import ctypes
import dataclasses
import inspect
import os
import re
import struct
import subprocess
import sys
from pathlib import Path

import pyrmaththinfilm as thinfilm
import pytest
from pyrmaththinfilm import _functions, _native

ROOT = Path(__file__).resolve().parents[2]
NAMES = re.findall(r'c"(\w+)"', (ROOT / "wasm/src/lib.rs").read_text())[:58]
PUBLIC = dict(_functions.TABLE[:29])


def _numbers(text: str) -> list[float]:
    return (
        [] if text == "-" else [struct.unpack(">d", bytes.fromhex(v))[0] for v in text.split(";")]
    )


def _arguments(name: str, values: list[float]) -> list[object]:
    if name == "tristimulus":
        arrays = []
        for _ in range(3):
            size = int(values.pop(0))
            arrays.append(values[:size])
            del values[:size]
        return [*arrays, values]
    args = []
    for kind in _native.PROTOTYPES[name][0].split():
        count = {"C": 2, "L": 3, "V": 3}.get(kind, 1)
        chunk, values = values[:count], values[count:]
        if kind == "C":
            args.append(complex(*chunk))
        elif kind == "L":
            args.append(thinfilm.Layer(complex(*chunk[:2]), chunk[2]))
        elif kind in {"P", "U"}:
            args.append(int(chunk[0]))
        else:
            args.append(chunk if kind == "V" else chunk[0])
    assert not values
    return args


def _cases() -> list[tuple]:
    rows = []
    path = Path(os.environ["RICEMATH_THINFILM_RESULTS"])
    for line in path.read_text().splitlines():
        if not line.startswith("R\t"):
            continue
        _, precision, number, label, args, result, status, field = line.split("\t")
        name = NAMES[int(number)]
        if name in PUBLIC:
            rows.append((name, precision, label, args, result, int(status), field))
    return rows


CASES = _cases()


@pytest.mark.parametrize("case", CASES)
def test_core_bits(case: tuple) -> None:
    """Given Rust results, calling either precision preserves bits or error details."""
    name, precision, label, args, result, status, field = case
    single = precision == "f32"
    function = getattr(thinfilm, name + ("_f32" if single else ""))
    arguments = _arguments(name, _numbers(args))
    if status:
        with pytest.raises(thinfilm.ThinfilmError) as raised:
            function(*arguments)
        error = raised.value
        assert error.status == status, label
        assert error.name == ("" if field == "-" else field), label
        assert error.position == ((status >> 8) - 1 if status >= 256 else None)
        detail = _native.Detail()
        real = _native.SCALAR[single]
        native = getattr(_native.lib, "rm_thinfilm_" + function.__name__)
        packed = []
        values = iter(arguments)
        for kind in _native.PROTOTYPES[name][0].split():
            if kind == "N":
                array = arguments[-1]
                assert isinstance(array, list)
                packed.append(len(array))
                continue
            value = next(values)
            cplx, layer = _native.STRUCTS[single]
            if kind == "C":
                assert isinstance(value, complex)
                value = ctypes.byref(cplx(value.real, value.imag))
            elif kind == "L":
                assert isinstance(value, thinfilm.Layer)
                value = ctypes.byref(
                    layer(cplx(value.index.real, value.index.imag), value.thickness)
                )
            elif kind in {"V", "A"}:
                assert isinstance(value, list)
                value = (real * len(value))(*value)
            packed.append(value)
        output = (real * 3)()
        assert native(*packed, output, ctypes.byref(detail)) == status
        assert error.reason == detail.reason.decode()
        assert isinstance(
            error, thinfilm.InvalidInputError if status & 255 == 1 else ArithmeticError
        )
    else:
        value = function(*arguments)
        actual = (
            dataclasses.astuple(value)
            if dataclasses.is_dataclass(value) and not isinstance(value, type)
            else (value,)
        )
        # Hex patterns come from one native Rust core run, never the Python binding.
        fmt = "<f" if single else "<d"
        assert [struct.pack(fmt, v) for v in actual] == [
            struct.pack(fmt, v) for v in _numbers(result)
        ], label


def test_coverage() -> None:
    """Given the replay, every public function has two valid inputs at each precision."""
    for name in PUBLIC:
        for precision in ("f64", "f32"):
            valid = {r[3] for r in CASES if r[0] == name and r[1] == precision and r[5] == 0}
            assert len(valid) >= 2, (name, precision)
    for name in ("brewster_angle", "cielab", "normal_index", "film_reflectance"):
        assert any(r[0] == name and r[5] for r in CASES), name


def test_stubs_and_version() -> None:
    """Given the package, exports match its stubs and version matches Cargo.toml."""
    stub = ast.parse((ROOT / "python/pyrmaththinfilm/__init__.pyi").read_text())
    declarations = {n.name: n for n in stub.body if isinstance(n, (ast.FunctionDef, ast.ClassDef))}
    declarations.update(
        (target.id, declarations[node.value.id])
        for node in stub.body
        if isinstance(node, ast.Assign) and isinstance(node.value, ast.Name)
        for target in node.targets
        if isinstance(target, ast.Name) and node.value.id in declarations
    )
    assert set(vars(thinfilm)["__all__"]) <= declarations.keys()
    for name, node in declarations.items():
        if isinstance(node, ast.FunctionDef):
            assert list(inspect.signature(getattr(thinfilm, name)).parameters) == [
                arg.arg for arg in node.args.args
            ]
    version = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.MULTILINE)
    assert version is not None
    assert thinfilm.__version__ == version[1]


def test_missing_library(tmp_path: Path) -> None:
    """Given an explicit missing library, importing names both loader locations."""
    missing = tmp_path / "missing.so"
    env = os.environ | {"RICEMATH_THINFILM_LIB": str(missing)}
    result = subprocess.run(  # The executable and import are fixed test inputs.
        [sys.executable, "-c", "import pyrmaththinfilm"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    assert result.returncode != 0
    assert "LibraryNotFoundError" in result.stderr
    assert str(missing) in result.stderr
    assert str(_native.BUNDLED) in result.stderr
    assert str(_native.DEFAULT) in result.stderr
