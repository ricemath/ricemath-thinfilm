"""Select number forms without changing the existing floating backend."""

from __future__ import annotations

import ctypes
import functools
import importlib
import inspect
import math
import struct
import sys
from collections.abc import Callable, Iterable
from fractions import Fraction
from typing import SupportsFloat, TypeGuard, cast

from ._number_forms import FORMS


class _Ratio(ctypes.Structure):
    _fields_ = (("num", ctypes.c_int64), ("den", ctypes.c_int64))


def _is_float32(value: object) -> TypeGuard[SupportsFloat]:
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _leaves(value: object) -> list:
    if isinstance(value, complex):
        return [value.real, value.imag]
    if isinstance(value, (list, tuple)):
        return [leaf for part in value for leaf in _leaves(part)]
    if hasattr(value, "__dataclass_fields__") and isinstance(value, Iterable):
        return [leaf for part in value for leaf in _leaves(part)]
    return [value]


def _checked(value: object, *, single: bool) -> object:
    if isinstance(value, bool):
        msg = "bool is not a real number input"
        raise TypeError(msg)
    if isinstance(value, int) and int(float(value)) != value:
        msg = "integer cannot be represented exactly as float"
        raise ValueError(msg)
    if single and isinstance(value, (float, int, Fraction)):
        number = float(value)
        if math.isfinite(number):
            try:
                struct.pack("f", number)
            except OverflowError as error:
                msg = "real input is outside the float32 range"
                raise ValueError(msg) from error
    return float(value) if isinstance(value, (int, Fraction)) or _is_float32(value) else value


def _convert(value: object, *, single: bool) -> object:
    if isinstance(value, (list, tuple)):
        return tuple(_convert(v, single=single) for v in value)
    if hasattr(value, "__dataclass_fields__") and isinstance(value, Iterable):
        constructor = cast("Callable[..., object]", type(value))
        return constructor(*(_convert(v, single=single) for v in value))
    if isinstance(value, complex):
        _checked(value.real, single=single)
        _checked(value.imag, single=single)
        return value
    return _checked(value, single=single)


def _ratio_call(name: str, values: list, namespace: dict) -> object:
    _native = importlib.import_module("pyrmaththinfilm._native")
    _, codes, output, _, ratio, _ = FORMS[name]
    exact = ratio == "exact"

    arguments, types = [], []
    integer = all(
        isinstance(v, int) and not isinstance(v, bool)
        for v, k in zip(values, codes, strict=True)
        if k == "T"
    )
    suffix = "_i64" if integer and FORMS[name][5] else "_ratio"
    for value, kind in zip(values, codes, strict=True):
        if kind != "T":
            arguments.append(value)
            types.append(ctypes.c_uint32)
            continue
        fraction = Fraction(value)
        if not (-(2**63) <= fraction.numerator < 2**63 and fraction.denominator < 2**63):
            msg = "ratio components must fit signed 64 bits"
            raise OverflowError(msg)
        arguments.append(
            fraction.numerator
            if suffix == "_i64"
            else _Ratio(fraction.numerator, fraction.denominator)
        )
        types.append(ctypes.c_int64 if suffix == "_i64" else _Ratio)
    cplx = _native.STRUCTS[False][0]
    out_type = (
        _Ratio
        if exact
        else {"T": ctypes.c_double, "C": cplx, "2": ctypes.c_double * 2, "3": ctypes.c_double * 3}[
            output
        ]
    )
    out, detail = out_type(), _native.Detail()
    function = getattr(_native.lib, "rm_thinfilm_" + name + suffix)
    function.argtypes = [*types, ctypes.c_void_p, ctypes.c_void_p]
    function.restype = ctypes.c_int32
    status = function(*arguments, ctypes.byref(out), ctypes.byref(detail))
    if status:
        # Both public backends use the same caller-owned detail constructor.
        kind = _native.lib.rm_thinfilm_error_kind(status)
        exception = namespace["InvalidInputError" if kind == 1 else "NoValueError"]
        if namespace.get("_NATIVE") == "pyo3":
            namespace["_layer"].check(status, detail.field.decode(), detail.reason.decode(), None)
        raise exception(status, detail)
    if exact:
        return Fraction(out.num, out.den)
    if output == "T":
        return out.value
    if output == "C":
        return namespace["Complex"](out.re, out.im)
    assert isinstance(out, ctypes.Array)
    return namespace["PhaseShifts"](*out) if name == "tir_phase_shifts" else tuple(out)


def _wrap(
    name: str,
    plain: Callable[..., object],
    single_fn: Callable[..., object],
    namespace: dict,
    *,
    explicit: bool,
) -> Callable[..., object]:
    params, codes, _, has_f32, ratio, _ = FORMS[name]
    signature = inspect.signature(plain)

    @functools.wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        values = [
            tuple(bound.arguments[p]) if k in {"V", "A", "M"} else bound.arguments[p]
            for p, k in zip(params, codes, strict=True)
        ]
        real = [
            leaf
            for value, kind in zip(values, codes, strict=True)
            if kind not in {"P", "U", "I"}
            for leaf in _leaves(value)
        ]
        if any(isinstance(v, bool) for v in real):
            msg = "bool is not a real number input"
            raise TypeError(msg)
        automatic = bool(real) and all(_is_float32(v) for v in real)
        single = explicit or (has_f32 and automatic)
        if (
            not single
            and ratio != "-"
            and real
            and all(isinstance(v, (int, Fraction)) for v in real)
        ):
            return _ratio_call(name, values, namespace)
        if ratio == "-" and any(isinstance(v, Fraction) for v in real):
            msg = "this aggregate input layout has no ratio form"
            raise TypeError(msg)
        # The unchanged all-float path includes uncertain values handled by the backend.
        converted = [
            _convert(v, single=single) if k not in {"P", "U", "I"} else v
            for v, k in zip(values, codes, strict=True)
        ]
        return (single_fn if single else plain)(*converted)

    return call


def _install(functions: dict, namespace: dict) -> None:
    for name in FORMS:
        if name in functions:
            plain, single = functions[name], functions[name + "_f32"]
            functions[name] = _wrap(name, plain, single, namespace, explicit=False)
            functions[name + "_f32"] = _wrap(name, single, single, namespace, explicit=True)
