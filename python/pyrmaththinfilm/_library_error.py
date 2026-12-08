"""The error class of a missing C library; this module loads no library."""

from __future__ import annotations


class LibraryNotFoundError(OSError):
    """The C library file is in neither of the two places."""
