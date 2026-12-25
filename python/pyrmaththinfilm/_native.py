"""Load the C library and describe its functions for ctypes."""

from __future__ import annotations

import ctypes
import importlib.util
import os
import sys
from pathlib import Path

from ._library_error import LibraryNotFoundError

ENV = "RICEMATH_THINFILM_LIB"
_PREFIX, _SUFFIX = {"darwin": ("lib", ".dylib"), "win32": ("", ".dll")}.get(
    sys.platform, ("lib", ".so")
)
NAME = f"{_PREFIX}ricemath_thinfilm_capi{_SUFFIX}"
BUNDLED = Path(__file__).resolve().parent / "_lib" / NAME
DEFAULT = Path(__file__).resolve().parents[2] / "target" / "release" / NAME
SCALAR = {False: ctypes.c_double, True: ctypes.c_float}

# Argument kinds: T real, P polarization code, U unsigned 32-bit, N length of the array before it,
# I layer index, C complex, L layer, M layers, V three reals, A array of reals (pointers).
# Output kinds: T real, C complex, 2 or 3 reals, A one real per layer.
# Order of the exports of capi/src/lib.rs.
PROTOTYPES = {
    "normal_index": ("C T", "C"),
    "fresnel_reflection": ("P C C T", "C"),
    "fresnel_transmission": ("P C C T", "C"),
    "interface_reflectance": ("P C C T", "T"),
    "interface_transmittance": ("P C C T", "T"),
    "brewster_angle": ("T T", "T"),
    "critical_angle": ("T T", "T"),
    "refraction_angle": ("T T T", "T"),
    "film_reflection": ("P T L C T T", "C"),
    "film_transmission": ("P T L C T T", "C"),
    "film_reflectance": ("P T L C T T", "T"),
    "film_transmittance": ("P T L C T T", "T"),
    "internal_transmittance": ("L T T", "T"),
    "cascade_reflectance": ("T T T T T T", "T"),
    "cascade_transmittance": ("T T T T T", "T"),
    "slab_reflectance": ("P T L T T T", "T"),
    "slab_transmittance": ("P T L T T T", "T"),
    "pseudo_dielectric": ("C C T T", "C"),
    "quarter_wave_thickness": ("T T T", "T"),
    "bragg_reflectance": ("T T U T T", "T"),
    "bragg_bandwidth": ("T T", "T"),
    "ellipsometric_angles": ("C C", "2"),
    "chromaticity": ("V", "2"),
    "cielab": ("V V", "3"),
    "stack_reflection": ("P T M N C T T", "C"),
    "stack_transmission": ("P T M N C T T", "C"),
    "stack_reflectance": ("P T M N C T T", "T"),
    "stack_transmittance": ("P T M N C T T", "T"),
    "stack_absorptance": ("P T M N C T T", "T"),
    "tristimulus": ("A A A A N", "3"),
    "tir_phase_shifts": ("T T T", "2"),
    "tir_phase_difference": ("T T T", "T"),
    "penetration_depth": ("T T T T", "T"),
    "xyz_from_cielab": ("V V", "3"),
    "cielch": ("V", "3"),
    "delta_e76": ("V V", "T"),
    "delta_e2000": ("V V", "T"),
    "rough_reflection": ("P C C T T T", "C"),
    "debye_waller_reflection": ("P C C T T T", "C"),
    "rough_transmission": ("P C C T T T", "C"),
    "rough_interface_reflectance": ("P C C T T T", "T"),
    "film_phase_thickness": ("T L T T", "C"),
    "film_extremum_wavelength": ("T T T T T", "T"),
    "film_thickness_from_fringes": ("T T T T T", "T"),
    "incoherent_stack_reflectance": ("P T M N T T T", "T"),
    "incoherent_stack_transmittance": ("P T M N T T T", "T"),
    "incoherent_stack_absorptance": ("P T M N T T T", "T"),
    "ideal_ar_index": ("T T", "T"),
    "quarter_wave_ar_reflectance": ("T T T", "T"),
    "v_coat_thicknesses": ("T T T T T", "2"),
    "stack_layer_absorptance": ("P T M N C T T I", "T"),
    "stack_layer_absorptances": ("P T M N C T T", "A"),
    "stack_flux_at": ("P T M N C T T I T", "T"),
    "stack_absorption_density": ("P T M N C T T I T", "T"),
    "stack_ellipsometric_angles": ("T M N C T T", "2"),
    "rho_from_angles": ("T T", "C"),
    "ellipsometric_nsc": ("T T", "3"),
    "pseudo_dielectric_from_angles": ("T T T T", "C"),
}
FIXED = {
    "rm_thinfilm_error_kind": ([ctypes.c_int32], ctypes.c_int32),
    "rm_thinfilm_error_kind_name": ([ctypes.c_int32], ctypes.c_char_p),
    "rm_thinfilm_version": ([], ctypes.c_char_p),
}


class Detail(ctypes.Structure):
    """Mirror of rm_thinfilm_error_detail."""

    _fields_ = (
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    )


def _structs(real: type) -> tuple[type, type]:
    class Complex(ctypes.Structure):
        _fields_ = (("re", real), ("im", real))

    class Layer(ctypes.Structure):
        _fields_ = (("index", Complex), ("thickness", real))

    return Complex, Layer


STRUCTS = {single: _structs(real) for single, real in SCALAR.items()}


def _argtypes(kinds: str, real: type) -> list[type]:
    codes = {
        "T": real,
        "P": ctypes.c_int32,
        "U": ctypes.c_uint32,
        "N": ctypes.c_size_t,
        "I": ctypes.c_size_t,
    }
    return [codes.get(kind, ctypes.c_void_p) for kind in kinds.split()]


def _module_file() -> Path | None:
    """Return the file of the pyo3 module, found without importing it."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return Path(spec.origin) if spec is not None and spec.origin else None


def _choose(given: str | None, module: Path | None) -> Path:
    """Pick the library path: the variable, _lib/, the release build, then the module file."""
    if given:
        return Path(given)
    if BUNDLED.is_file():
        return BUNDLED
    if DEFAULT.is_file() or module is None:
        return DEFAULT
    return module


def load() -> ctypes.CDLL:
    """Open the C library: variable, _lib/, release build, else the pyo3 module file."""
    given = os.environ.get(ENV)
    module = _module_file()
    path = _choose(given, module)
    if not path.is_file():
        msg = (
            f"C library not found: {ENV} is {given!r}; installed wheel location is {BUNDLED}; "
            f"default location is {DEFAULT}; pyo3 module file is {module}"
        )
        raise LibraryNotFoundError(msg)
    library = ctypes.CDLL(str(path))
    for name, (kinds, _) in PROTOTYPES.items():
        for single, suffix in ((False, ""), (True, "_f32")):
            function = getattr(library, f"rm_thinfilm_{name}{suffix}")
            function.argtypes = [
                *_argtypes(kinds, SCALAR[single]),
                ctypes.c_void_p,
                ctypes.c_void_p,
            ]
            function.restype = ctypes.c_int32
    for name, (kinds, _) in PROTOTYPES.items():
        for single, suffix in ((False, ""), (True, "_f32")):
            function = getattr(library, "rm_thinfilm_" + name + "_propagate" + suffix, None)
            if function is not None:
                leads = " ".join(k for k in kinds.split() if k in "PU")
                function.argtypes = [
                    *_argtypes(leads, SCALAR[single]),
                    *[ctypes.c_void_p] * 8,
                ]
                function.restype = ctypes.c_int32
    library.rm_thinfilm_uncertain_note_text.argtypes = [ctypes.c_int32]
    library.rm_thinfilm_uncertain_note_text.restype = ctypes.c_char_p
    for name, (argtypes, restype) in FIXED.items():
        getattr(library, name).argtypes = argtypes
        getattr(library, name).restype = restype
    return library


lib = load()
