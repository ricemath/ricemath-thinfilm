"""The pyo3 exception classes equal the ctypes classes of python/pyrmaththinfilm/_errors.py."""

from __future__ import annotations

import ast
import re
from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from pathlib import Path
    from types import ModuleType

NUMBER_FIELDS = (
    (1, "expected", 7),
    (2, "found", 9),
    (4, "index", 3),
    (8, "expected_value", 0.5),
    (16, "found_value", -1.25),
)

# Kinds 1 to 5, an unknown kind, and invalid input / no value with an argument position.
STATUSES = (1, 2, 3, 4, 5, 6, 255, 1 + 256, 1 + 256 * 3, 2 + 256 * 2)


def _class_names(root: Path) -> list[str]:
    source = (root / "python" / "pyrmaththinfilm" / "_errors.py").read_text(encoding="utf-8")
    tree = ast.parse(source)
    return [node.name for node in tree.body if isinstance(node, ast.ClassDef)]


def _status_kind(cls: type) -> int | None:
    match = re.match(r"Kind (\d+):", cls.__doc__ or "")
    return int(match.group(1)) if match else None


def _ctypes_error(ctypes_errors: ModuleType, status: int, numbers: int) -> Exception:
    detail = ctypes_errors.Detail()
    detail.set = numbers
    detail.field = b"thickness"
    detail.reason = b"is negative"
    for bit, field, value in NUMBER_FIELDS:
        if numbers & bit:
            setattr(detail, field, value)
    with pytest.raises(ctypes_errors.ThinfilmError) as caught:
        ctypes_errors.check(status, detail)
    return caught.value


def _pyo3_error(native: ModuleType, status: int, numbers: int) -> Exception:
    values = {field: value for bit, field, value in NUMBER_FIELDS if numbers & bit}
    with pytest.raises(native.ThinfilmError) as caught:
        native.check(status, "thickness", "is negative", values)
    return caught.value


def test_pyo3_error_classes_equal_the_ctypes_error_classes(
    root: Path, native: ModuleType, ctypes_errors: ModuleType
) -> None:
    """Given each class of _errors.py: name, base names, field names and status number equal."""
    names = _class_names(root)
    assert names == [
        "ThinfilmError",
        "InvalidInputError",
        "NoValueError",
        "NullPointerError",
        "PanicError",
        "UnknownError",
    ]
    for name in names:
        ours, theirs = getattr(native, name), getattr(ctypes_errors, name)
        assert ours.__name__ == theirs.__name__ == name
        assert [b.__name__ for b in ours.__bases__] == [b.__name__ for b in theirs.__bases__]
        assert [b.__name__ for b in ours.__mro__] == [b.__name__ for b in theirs.__mro__]
        assert _status_kind(ours) == _status_kind(theirs)
        assert ours.__module__ == "pyrmaththinfilm._native_pyo3"
    for kind in (1, 2, 3, 4, 5):
        ours = _pyo3_error(native, kind, 31)
        theirs = _ctypes_error(ctypes_errors, kind, 31)
        assert sorted(vars(ours)) == sorted(vars(theirs))
        assert _status_kind(type(ours)) == kind


@pytest.mark.parametrize("status", STATUSES)
@pytest.mark.parametrize("numbers", [0, 31, 5])
def test_each_status_maps_to_the_same_class(
    native: ModuleType, ctypes_errors: ModuleType, status: int, numbers: int
) -> None:
    """Given a C status, the pyo3 module raises the same class, status, message and fields."""
    ours = _pyo3_error(native, status, numbers)
    theirs = _ctypes_error(ctypes_errors, status, numbers)
    assert type(ours).__name__ == type(theirs).__name__
    assert ours.status == theirs.status == status
    assert str(ours) == str(theirs)
    assert vars(ours) == vars(theirs)


def test_status_zero_raises_nothing(native: ModuleType) -> None:
    """Given status 0, check raises nothing, as in the ctypes layer."""
    assert native.check(0, "", "") is None


@pytest.mark.parametrize(
    "case",
    [
        ("invalid_input", "d", ["n", "d"], "InvalidInputError", 1 + 256 * 2),
        ("invalid_input", "x", ["n", "d"], "InvalidInputError", 1),
        ("no_value", "", ["n"], "NoValueError", 2),
    ],
)
def test_core_errors_map_to_the_class_of_their_c_status(
    native: ModuleType, case: tuple[str, str, list[str], str, int]
) -> None:
    """Given a core error, the pyo3 module raises the class of its C status code."""
    kind, name, inputs, cls, status = case
    with pytest.raises(getattr(native, cls)) as caught:
        native.raise_core_error(kind, name, "why", inputs)
    assert caught.value.status == status
    assert caught.value.reason == "why"
    with pytest.raises(TypeError):
        native.raise_core_error("other", name, "why", inputs)
