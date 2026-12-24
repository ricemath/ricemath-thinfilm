"""Error classes for the status codes of the C library."""

from __future__ import annotations

from ._native import Detail, lib

_NUMBERS = (
    (1, "expected"),
    (2, "found"),
    (4, "index"),
    (8, "expected_value"),
    (16, "found_value"),
)


class ThinfilmError(Exception):
    """A C call failed; fields come from the status code and the detail struct."""

    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None

    def __init__(self, status: int, detail: Detail) -> None:
        """Copy the fields of the detail struct, which the call owns."""
        self.status = status
        self.kind = lib.rm_thinfilm_error_kind(status)
        self.kind_name = lib.rm_thinfilm_error_kind_name(status).decode()
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= 256 else None
        for bit, field in _NUMBERS:
            setattr(self, field, getattr(detail, field) if detail.set & bit else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(ThinfilmError, ValueError):
    """Kind 1: an argument is outside its domain."""


class NoValueError(ThinfilmError, ArithmeticError):
    """Kind 2: the input is valid and the result does not exist."""


class NullPointerError(ThinfilmError, ValueError):
    """Kind 3: a required pointer is null."""


class PanicError(ThinfilmError, RuntimeError):
    """Kind 4: the library had an internal error."""


class UnknownError(ThinfilmError, RuntimeError):
    """Kind 5: the error has no other class."""


_BY_KIND = {
    1: InvalidInputError,
    2: NoValueError,
    3: NullPointerError,
    4: PanicError,
    6: InvalidInputError,  # bad std_dev
    7: InvalidInputError,  # bad correlation
    8: NoValueError,  # every output unavailable
}


def check(code: int, detail: Detail) -> None:
    """Raise the class of the status code unless it is 0."""
    if code:
        raise _BY_KIND.get(lib.rm_thinfilm_error_kind(code), UnknownError)(code, detail)
