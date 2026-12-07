"""Thin-film optics over the C library of ricemath-thinfilm, with ctypes only."""

from __future__ import annotations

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
from ._native import LibraryNotFoundError

globals().update(_functions.FUNCTIONS)
__version__ = _native.lib.rm_thinfilm_version().decode()
__all__ = [
    "XYZ",
    "Chromaticity",
    "Complex",
    "InvalidInputError",
    "LCh",
    "Lab",
    "Layer",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "PhaseShifts",
    "Polarization",
    "ThinfilmError",
    "UnknownError",
]
# The function names come from the C API table at import time; pyright cannot list them.
__all__ += list(_functions.FUNCTIONS)  # pyright: ignore[reportUnsupportedDunderAll]
