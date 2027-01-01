"""Thin-film optics over ricemath-thinfilm.

The package uses the compiled pyo3 module pyrmaththinfilm._native_pyo3 when it is present (the
wheel holds it). Otherwise it uses the ctypes layer over the C library. Both layers have the same
public names, signatures, error classes, fields and messages.
"""

from __future__ import annotations

import importlib

from ._library_error import LibraryNotFoundError

try:
    _layer = importlib.import_module(f"{__name__}._native_pyo3")
except ImportError:
    _layer = None

if _layer is not None:
    import importlib.metadata as _metadata

    _CLASS_NAMES = (
        "ThinfilmError",
        "InvalidInputError",
        "NoValueError",
        "NullPointerError",
        "PanicError",
        "UnknownError",
        "NearLimitWarning",
        "Polarization",
        "Complex",
        "Layer",
        "PhaseShifts",
        "Chromaticity",
        "XYZ",
        "Lab",
        "LCh",
    )
    _NOT_PUBLIC = {"check", "raise_core_error"}
    globals().update({name: getattr(_layer, name) for name in _CLASS_NAMES})
    _PUBLIC_FUNCTIONS = {
        name: getattr(_layer, name)
        for name in dir(_layer)
        if not name.startswith("_")
        and name not in _CLASS_NAMES
        and name not in _NOT_PUBLIC
        and callable(getattr(_layer, name))
    }
    try:
        __version__ = _metadata.version("pyrmaththinfilm")
    except _metadata.PackageNotFoundError:
        __version__ = "0.0.0"
    _NATIVE = "pyo3"
else:
    from . import _functions, _native
    from ._errors import (
        InvalidInputError,
        NoValueError,
        NullPointerError,
        PanicError,
        ThinfilmError,
        UnknownError,
    )
    from ._functions import (
        XYZ,
        Chromaticity,
        Complex,
        Lab,
        Layer,
        LCh,
        PhaseShifts,
        Polarization,
    )

    _PUBLIC_FUNCTIONS = _functions.FUNCTIONS.copy()
    __version__ = _native.lib.rm_thinfilm_version().decode()
    from ._uncertain import NearLimitWarning

    _NATIVE = "ctypes"

from ._number_dispatch import _install

_install(_PUBLIC_FUNCTIONS, globals())
globals().update(_PUBLIC_FUNCTIONS)
__all__ = [
    "XYZ",
    "Chromaticity",
    "Complex",
    "InvalidInputError",
    "LCh",
    "Lab",
    "Layer",
    "LibraryNotFoundError",
    "NearLimitWarning",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "PhaseShifts",
    "Polarization",
    "ThinfilmError",
    "UnknownError",
]
# The function names come from the compiled module or the C API table at import time; pyright
# cannot list them.
__all__ += list(_PUBLIC_FUNCTIONS)  # pyright: ignore[reportUnsupportedDunderAll]
