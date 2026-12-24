"""Numbers with an uncertainty for the normal functions.

This module runs only after the plain call found an argument that is not a number. It never
imports an uncertainty package: it reads the attributes `nominal` and `std_dev` and uses the
operators of the caller's objects, so correlations stay intact before and after the call.
"""

from __future__ import annotations

import ctypes
import dataclasses
import itertools
import math
import warnings
from typing import Any

from . import _native
from ._errors import check

_NOTE_NEAR_LIMIT = 1
_NOTE_UNAVAILABLE = 2
_OUT_COUNT = {"T": 1, "C": 2, "2": 2, "3": 3}
_FIELDS = {
    "T": ("value",),
    "C": ("re", "im"),
    "ellipsometric_angles": ("psi", "delta"),
    "tir_phase_shifts": ("s", "p"),
    "v_coat_thicknesses": ("outer", "inner"),
}
_ARRAY_KINDS = frozenset("AMVNI")


class NearLimitWarning(UserWarning):
    """The interval nominal +/- 2 std_dev of an input reaches a limit or seam of the function."""


def is_uncertain(value: object) -> bool:
    """Tell whether the object has the attributes `nominal` and `std_dev`."""
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def _has_uncertain(value: object, depth: int = 2) -> bool:
    if is_uncertain(value):
        return True
    if is_uncertain(getattr(value, "real", None)) or is_uncertain(getattr(value, "imag", None)):
        return True
    if depth and isinstance(value, (list, tuple)):
        return any(_has_uncertain(item, depth - 1) for item in value)
    return False


@dataclasses.dataclass
class _Input:
    name: str
    nominal: float
    std_dev: float
    source: object | None


def _real(name: str, value: object) -> _Input:
    if is_uncertain(value):
        nominal = float(value.nominal)  # type: ignore[attr-defined]
        std_dev = float(value.std_dev)  # type: ignore[attr-defined]
        return _Input(name, nominal, std_dev, value if std_dev != 0.0 else None)
    return _Input(name, float(value), 0.0, None)  # type: ignore[arg-type]


def _complex(name: str, value: object) -> list[_Input]:
    if is_uncertain(value):
        return [_real(name, value), _Input(name, 0.0, 0.0, None)]
    parts = getattr(value, "real", None), getattr(value, "imag", None)
    if is_uncertain(parts[0]) or is_uncertain(parts[1]):
        return [_real(name, parts[0]), _real(name, parts[1])]
    z = complex(value)  # type: ignore[arg-type]
    return [_Input(name, z.real, 0.0, None), _Input(name, z.imag, 0.0, None)]


def _flatten(
    name: str, kinds: list[str], params: list[str], values: list[object]
) -> tuple[list[object], list[_Input]]:
    leads: list[object] = []
    inputs: list[_Input] = []
    items = iter(zip(params, values, strict=True))
    for kind in kinds:
        if kind == "N":
            continue
        param, value = next(items)
        if kind in _ARRAY_KINDS:
            if _has_uncertain(value):
                msg = f"{name}: {param} is an array input; it does not take an uncertain number"
                raise TypeError(msg)
        elif kind in "PU":
            leads.append(int(value))  # type: ignore[call-overload]
        elif kind == "T":
            inputs.append(_real(param, value))
        elif kind == "C":
            inputs.extend(_complex(param, value))
        elif kind == "L":
            index, thickness = value  # type: ignore[misc]
            inputs.extend(_complex(param, index))
            inputs.append(_real(param, thickness))
    return leads, inputs


def _correlation(inputs: list[_Input], real: type[ctypes.c_double]) -> object | None:
    count = len(inputs)
    matrix = [[1.0 if i == j else 0.0 for j in range(count)] for i in range(count)]
    used = False
    for i, first in enumerate(inputs):
        for j in range(i):
            second = inputs[j]
            if first.source is None or second.source is None:
                continue
            if first.source is second.source:
                r = 1.0
            else:
                covariance: Any = getattr(first.source, "covariance", None)
                if not callable(covariance):
                    continue
                cov: Any = covariance(second.source)
                r = float(cov) / (first.std_dev * second.std_dev)
                r = max(-1.0, min(1.0, r))
            if r != 0.0:
                matrix[i][j] = matrix[j][i] = r
                used = True
    if not used:
        return None
    return (real * (count * count))(*itertools.chain.from_iterable(matrix))


def is_candidate(args: tuple[object, ...]) -> bool:
    """Tell whether an argument of a failed plain call is an uncertain number."""
    return any(_has_uncertain(a) for a in args)


_CLASSES: dict[str, type] = {}


def _result_class(name: str, out_kind: str, count: int) -> type:
    cls = _CLASSES.get(name)
    if cls is None:
        names = _FIELDS.get(name) or _FIELDS.get(out_kind)
        if names is None or len(names) != count:
            names = tuple(f"out{i}" for i in range(count))
        title = "Uncertain" + "".join(part.title() for part in name.split("_"))
        cls = dataclasses.make_dataclass(
            title,
            [(n, object) for n in names]
            + [("unavailable", dict, dataclasses.field(default_factory=dict))],
            frozen=True,
        )
        type.__setattr__(cls, "__module__", "pyrmaththinfilm")
        _CLASSES[name] = cls
    return cls


def check_arrays(name: str, params: list[str], kinds: list[str], values: list[object]) -> None:
    """Raise the clear type error for an uncertain number in an array input."""
    _flatten(name, kinds, params, values)


def propagate(name: str, params: list[str], values: list[object], *, single: bool) -> object:
    """Run the `_propagate` export and build results from the caller's own operators."""
    kinds, out_kind = _native.PROTOTYPES[name]
    leads, inputs = _flatten(name, kinds.split(), params, values)
    real = _native.SCALAR[single]
    count, outputs = len(inputs), _OUT_COUNT[out_kind]
    suffix = "_f32" if single else ""
    function = getattr(_native.lib, f"rm_thinfilm_{name}_propagate{suffix}")
    nominal = (real * count)(*(i.nominal for i in inputs))
    std_dev = (real * count)(*(i.std_dev for i in inputs))
    correlation = _correlation(inputs, real)
    out_value, out_std = (real * outputs)(), (real * outputs)()
    out_note, gradient = (ctypes.c_int32 * outputs)(), (real * (outputs * count))()
    detail = _native.Detail()
    code = function(
        *leads,
        nominal,
        std_dev,
        correlation,
        out_value,
        out_std,
        out_note,
        gradient,
        ctypes.byref(detail),
    )
    check(code, detail)
    result_class = _result_class(name, out_kind, outputs)
    field_names = [f.name for f in dataclasses.fields(result_class)][:outputs]
    fields: list[object] = []
    reasons: dict[str, str] = {}
    warned: set[str] = set()
    for k, field in enumerate(field_names):
        kind = out_note[k] & 255
        position = (out_note[k] >> 8) - 1
        origin = inputs[position].name if 0 <= position < count else ""
        if kind == _NOTE_UNAVAILABLE:
            text = _native.lib.rm_thinfilm_uncertain_note_text(out_note[k]).decode()
            reasons[field] = f"{text} (input {origin})" if origin else text
            fields.append(None)
            continue
        if kind == _NOTE_NEAR_LIMIT and origin not in warned:
            warned.add(origin)
            warnings.warn(
                f"{name}: input {origin} is within 2 std_dev of a limit or seam",
                NearLimitWarning,
                stacklevel=3,
            )
        row = gradient[k * count : (k + 1) * count]
        fields.append(_build(out_value[k], out_std[k], row, inputs, correlation))
    if outputs == 1:
        return fields[0]
    return result_class(*fields, unavailable=reasons)


def _build(
    value: float,
    std: float,
    gradient: list[float],
    inputs: list[_Input],
    correlation: object,
) -> object:
    terms = [
        (g, i, x)
        for i, (g, x) in enumerate(zip(gradient, inputs, strict=True))
        if x.source is not None and g
    ]
    if not terms:
        return value
    count = len(inputs)
    variance = 0.0
    for g1, i, x1 in terms:
        for g2, j, x2 in terms:
            r = 1.0 if i == j else (correlation[i * count + j] if correlation is not None else 0.0)  # type: ignore[index]
            variance += g1 * g2 * x1.std_dev * x2.std_dev * r
    own = math.sqrt(max(variance, 0.0))
    scale = std / own if own > 0.0 and math.isfinite(std) else 1.0
    if abs(scale - 1.0) <= 1e-12:
        scale = 1.0
    result: object = value
    for g, _, x in terms:
        result = result + (g * scale) * (x.source - x.nominal)  # type: ignore[operator]
    return result
