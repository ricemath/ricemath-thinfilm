"""The public functions, built from one table over the C library."""

from __future__ import annotations

import ctypes
import dataclasses
import enum
import inspect
from typing import TYPE_CHECKING

from . import _native, _uncertain
from ._errors import check

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator


class Polarization(enum.IntEnum):
    """Polarization code of the C library."""

    S = 0
    P = 1


class _Fields:
    def __iter__(self) -> Iterator[float]:
        assert dataclasses.is_dataclass(self)
        assert not isinstance(self, type)
        return iter(dataclasses.astuple(self))


@dataclasses.dataclass(frozen=True)
class Complex(_Fields):
    """Complex number as the C library returns it."""

    re: float
    im: float

    def __complex__(self) -> complex:
        """Return the Python complex number."""
        return complex(self.re, self.im)


@dataclasses.dataclass(frozen=True)
class Layer(_Fields):
    """Complex index and thickness of one layer."""

    index: complex
    thickness: float


@dataclasses.dataclass(frozen=True)
class PhaseShifts(_Fields):
    """Phase shifts of the s and p waves."""

    s: float
    p: float


@dataclasses.dataclass(frozen=True)
class Chromaticity(_Fields):
    """CIE chromaticity coordinates."""

    x: float
    y: float


@dataclasses.dataclass(frozen=True)
class XYZ(_Fields):
    """CIE tristimulus values."""

    x: float
    y: float
    z: float


@dataclasses.dataclass(frozen=True)
class Lab(_Fields):
    """CIELAB values."""

    lightness: float
    a: float
    b: float


@dataclasses.dataclass(frozen=True)
class LCh(_Fields):
    """CIELCh values."""

    lightness: float
    chroma: float
    hue: float


_RESULTS = {
    "tir_phase_shifts": PhaseShifts,
    "chromaticity": Chromaticity,
    "tristimulus": XYZ,
    "xyz_from_cielab": XYZ,
    "cielab": Lab,
    "cielch": LCh,
}
_STACK = "polarization ambient layers substrate wavelength angle"
# Name and parameter names in C order. The twin with the suffix _f32 is made for each row.
TABLE = (
    ("brewster_angle", "incident transmitted"),
    ("critical_angle", "incident transmitted"),
    ("refraction_angle", "incident transmitted angle"),
    ("tir_phase_shifts", "incident transmitted angle"),
    ("tir_phase_difference", "incident transmitted angle"),
    ("penetration_depth", "incident transmitted angle wavelength"),
    ("tristimulus", "spectrum x_weights y_weights z_weights"),
    ("chromaticity", "xyz"),
    ("cielab", "xyz white"),
    ("xyz_from_cielab", "lab white"),
    ("cielch", "lab"),
    ("delta_e76", "lab1 lab2"),
    ("delta_e2000", "lab1 lab2"),
    ("normal_index", "index tangential_index"),
    ("fresnel_reflection", "polarization incident transmitted tangential_index"),
    ("fresnel_transmission", "polarization incident transmitted tangential_index"),
    ("interface_reflectance", "polarization incident transmitted tangential_index"),
    ("interface_transmittance", "polarization incident transmitted tangential_index"),
    (
        "rough_reflection",
        "polarization incident transmitted tangential_index wavelength roughness",
    ),
    (
        "debye_waller_reflection",
        "polarization incident transmitted tangential_index wavelength roughness",
    ),
    (
        "rough_transmission",
        "polarization incident transmitted tangential_index wavelength roughness",
    ),
    (
        "rough_interface_reflectance",
        "polarization incident transmitted tangential_index wavelength roughness",
    ),
    ("film_reflection", "polarization ambient film substrate wavelength angle"),
    ("film_transmission", "polarization ambient film substrate wavelength angle"),
    ("film_reflectance", "polarization ambient film substrate wavelength angle"),
    ("film_transmittance", "polarization ambient film substrate wavelength angle"),
    ("film_phase_thickness", "ambient film wavelength angle"),
    ("film_extremum_wavelength", "ambient film_index thickness angle order"),
    (
        "film_thickness_from_fringes",
        "ambient film_index angle wavelength_1 wavelength_2",
    ),
    ("internal_transmittance", "layer tangential_index wavelength"),
    (
        "cascade_reflectance",
        (
            "front_reflectance front_transmittance front_reflectance_back "
            "front_transmittance_back back_reflectance internal"
        ),
    ),
    (
        "cascade_transmittance",
        "front_transmittance front_reflectance_back back_reflectance back_transmittance internal",
    ),
    ("slab_reflectance", "polarization ambient slab exit wavelength angle"),
    ("slab_transmittance", "polarization ambient slab exit wavelength angle"),
    (
        "incoherent_stack_reflectance",
        "polarization ambient layers exit wavelength angle",
    ),
    (
        "incoherent_stack_transmittance",
        "polarization ambient layers exit wavelength angle",
    ),
    (
        "incoherent_stack_absorptance",
        "polarization ambient layers exit wavelength angle",
    ),
    ("quarter_wave_thickness", "index wavelength tangential_index"),
    ("bragg_reflectance", "high low pairs ambient substrate"),
    ("ideal_ar_index", "ambient substrate"),
    ("quarter_wave_ar_reflectance", "ambient film substrate"),
    ("v_coat_thicknesses", "ambient outer inner substrate wavelength"),
    ("bragg_bandwidth", "high low"),
    ("stack_reflection", _STACK),
    ("stack_transmission", _STACK),
    ("stack_reflectance", _STACK),
    ("stack_transmittance", _STACK),
    ("stack_absorptance", _STACK),
    ("stack_layer_absorptance", _STACK + " layer"),
    ("stack_layer_absorptances", _STACK),
    ("stack_flux_at", _STACK + " layer depth"),
    ("stack_absorption_density", _STACK + " layer depth"),
    ("ellipsometric_angles", "r_p r_s"),
    ("pseudo_dielectric", "r_p r_s ambient angle"),
    ("stack_ellipsometric_angles", "ambient layers substrate wavelength angle"),
    ("rho_from_angles", "psi delta"),
    ("ellipsometric_nsc", "psi delta"),
    ("pseudo_dielectric_from_angles", "psi delta ambient angle"),
)


def _pack(kind: str, value: object, *, single: bool) -> object:
    real = _native.SCALAR[single]
    cplx, layer = _native.STRUCTS[single]

    def one(item: object) -> object:
        index, thickness = item  # type: ignore[misc]
        z = complex(index)
        return layer(cplx(z.real, z.imag), thickness)

    match kind:
        case "T" | "P" | "U" | "I":
            return value
        case "C":
            z = complex(value)  # type: ignore[arg-type]
            return ctypes.byref(cplx(z.real, z.imag))
        case "L":
            return ctypes.byref(one(value))  # type: ignore[arg-type]
        case "M":
            return (layer * len(value))(*map(one, value))  # type: ignore[arg-type]
        case _:
            items = tuple(value)  # type: ignore[call-overload]
            if kind == "V" and len(items) != 3:
                msg = "expected three values"
                raise ValueError(msg)
            return (real * len(items))(*items)


def _rename(functions: tuple[Callable[..., object], ...], label: str) -> None:
    for fn in functions:
        fn.__name__ = label
        setattr(fn, "__qualname__", label)  # noqa: B010


def _make(name: str, params: list[str], *, single: bool) -> Callable[..., object]:
    suffix = "_f32" if single else ""
    function = getattr(_native.lib, f"rm_thinfilm_{name}{suffix}")
    kinds, out_kind = _native.PROTOTYPES[name]
    signature = inspect.Signature(
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in params]
    )
    real = _native.SCALAR[single]
    cplx = _native.STRUCTS[single][0]
    out_type = {"T": real, "C": cplx, "2": real * 2, "3": real * 3}.get(out_kind)

    can_propagate = hasattr(_native.lib, f"rm_thinfilm_{name}_propagate") and not (
        set(kinds.split()) & set("AMVNI")
    )

    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        try:
            return plain(bound)
        except (TypeError, ctypes.ArgumentError):
            # The plain path found an argument that is not a number.
            if not _uncertain.is_candidate(tuple(bound.values())):
                raise
            if not can_propagate:
                _uncertain.check_arrays(name, params, kinds.split(), list(bound.values()))
                raise
            return _uncertain.propagate(name, params, list(bound.values()), single=single)

    def plain(bound: dict[str, object]) -> object:
        values = iter(bound.values())
        c_args: list[object] = []
        for kind in kinds.split():
            if kind == "N":
                array = c_args[-1]
                assert isinstance(array, ctypes.Array)
                c_args.append(len(array))
            else:
                c_args.append(_pack(kind, next(values), single=single))
        count = c_args[kinds.split().index("N")] if "N" in kinds else 0
        out, detail = (out_type or real * count)(), _native.Detail()  # type: ignore[operator]
        reference = out if out_kind in "23A" else ctypes.byref(out)
        check(function(*c_args, reference, ctypes.byref(detail)), detail)
        if out_kind == "T":
            return out.value
        if out_kind == "C":
            return Complex(out.re, out.im)
        return _RESULTS[name](*out) if name in _RESULTS else tuple(out)

    _rename((plain, call), name + suffix)
    call.__module__ = "pyrmaththinfilm"
    call.__doc__ = f"Call rm_thinfilm_{name}{suffix}({', '.join(params)}); see docs/c-api.md."
    call.__signature__ = signature  # type: ignore[attr-defined]
    return call


FUNCTIONS = {
    name + suffix: _make(name, params.split(), single=bool(suffix))
    for name, params in TABLE
    for suffix in ("", "_f32")
}
