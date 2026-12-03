"""Replay incoherent, quarter-wave, stack and ellipsometry Rust results through ctypes."""

from __future__ import annotations

import ctypes
import dataclasses
import os
import re
import struct
from pathlib import Path

import pytest
import ricemath_thinfilm as thinfilm
from ricemath_thinfilm import _functions, _native
from test_part1 import _numbers

ROOT = Path(__file__).resolve().parents[2]
NAMES = re.findall(r'c"(\w+)"', (ROOT / "wasm/src/lib.rs").read_text())[:58]
PUBLIC = dict(_functions.TABLE[29:])


def _arguments(name: str, values: list[float]) -> list[object]:
    args: list[object] = []
    for kind in _native.PROTOTYPES[name][0].split():
        if kind == "N":
            continue
        if kind == "M":
            size = int(values.pop(0))
            layers = []
            for _ in range(size):
                layers.append(thinfilm.Layer(complex(*values[:2]), values[2]))
                del values[:3]
            args.append(layers)
            continue
        count = {"C": 2, "L": 3}.get(kind, 1)
        chunk, values = values[:count], values[count:]
        if kind == "C":
            args.append(complex(*chunk))
        elif kind == "L":
            args.append(thinfilm.Layer(complex(*chunk[:2]), chunk[2]))
        else:
            args.append(int(chunk[0]) if kind in {"P", "U", "I"} else chunk[0])
    assert not values
    return args


def _cases() -> list[tuple]:
    rows = []
    for line in Path(os.environ["RICEMATH_THINFILM_RESULTS"]).read_text().splitlines():
        if line.startswith("R\t"):
            _, precision, number, label, args, result, status, field = line.split("\t")
            name = NAMES[int(number)]
            if name in PUBLIC:
                rows.append((name, precision, label, args, result, int(status), field))
    return rows


CASES = _cases()


def _native_error(
    name: str, arguments: list[object], *, single: bool
) -> tuple[int, _native.Detail]:
    packed = []
    values = iter(arguments)
    cplx, layer = _native.STRUCTS[single]
    for kind in _native.PROTOTYPES[name][0].split():
        if kind == "N":
            packed.append(len(packed[-1]))
            continue
        value = next(values)
        if kind == "C":
            assert isinstance(value, complex)
            value = ctypes.byref(cplx(value.real, value.imag))
        elif kind == "L":
            assert isinstance(value, thinfilm.Layer)
            value = ctypes.byref(layer(cplx(value.index.real, value.index.imag), value.thickness))
        elif kind == "M":
            assert isinstance(value, list)
            value = (ctypes.ARRAY(layer, len(value)))(
                *(layer(cplx(v.index.real, v.index.imag), v.thickness) for v in value)
            )
        packed.append(value)
    detail = _native.Detail()
    out = (_native.SCALAR[single] * 64)()
    native = getattr(_native.lib, "rm_thinfilm_" + name + ("_f32" if single else ""))
    return native(*packed, out, ctypes.byref(detail)), detail


@pytest.mark.parametrize("case", CASES)
def test_core_bits_and_errors(case: tuple) -> None:
    """Given Rust hex results, when either twin runs, then bits and error details agree."""
    name, precision, label, args, result, status, field = case
    single = precision == "f32"
    function = getattr(thinfilm, name + ("_f32" if single else ""))
    arguments = _arguments(name, _numbers(args))
    if status:
        with pytest.raises(thinfilm.ThinfilmError) as raised:
            function(*arguments)
        error = raised.value
        native_status, detail = _native_error(name, arguments, single=single)
        assert error.status == native_status == detail.code, label
        assert error.status & 255 == status & 255
        assert error.name == ("" if field == "-" else field) == detail.field.decode()
        assert error.reason == detail.reason.decode()
        assert error.position == ((native_status >> 8) - 1 if native_status >= 256 else None)
        assert isinstance(
            error, thinfilm.InvalidInputError if status & 255 == 1 else ArithmeticError
        )
    else:
        value = function(*arguments)
        actual = (
            dataclasses.astuple(value)
            if dataclasses.is_dataclass(value) and not isinstance(value, type)
            else value
            if isinstance(value, tuple)
            else (value,)
        )
        # Hex patterns come from one native Rust core run, never the Python binding.
        # f32 output is compared through struct.pack("<f", v), including signed zero.
        fmt = "<f" if single else "<d"
        assert [struct.pack(fmt, v) for v in actual] == [
            struct.pack(fmt, v) for v in _numbers(result)
        ], label


def test_coverage() -> None:
    """Given the replay, then all 29 functions have two valid inputs for each twin."""
    assert len(PUBLIC) == 29
    for name in PUBLIC:
        for precision in ("f64", "f32"):
            valid = {r[3] for r in CASES if r[0] == name and r[1] == precision and r[5] == 0}
            assert len(valid) >= 2, (name, precision)
    for name in (
        "internal_transmittance",
        "quarter_wave_thickness",
        "stack_reflectance",
        "pseudo_dielectric",
    ):
        for precision in ("f64", "f32"):
            assert any(r[0] == name and r[1] == precision and r[5] for r in CASES), (
                name,
                precision,
            )
