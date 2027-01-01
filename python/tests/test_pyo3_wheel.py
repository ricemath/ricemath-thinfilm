"""The maturin wheel: build config, contents, pyo3 module first, ctypes fallback, parity.

The gate wheel step sets PYRMATHTHINFILM_WHEEL to the built wheel and runs this file with the
Python of a fresh virtual environment that has the wheel installed. Without that variable the
tests that need the installed wheel are skipped; the config and fallback tests always run.
"""

from __future__ import annotations

import importlib
import inspect
import os
import re
import sys
import tomllib
import zipfile
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
WHEEL = os.environ.get("PYRMATHTHINFILM_WHEEL")
needs_wheel = pytest.mark.skipif(not WHEEL, reason="PYRMATHTHINFILM_WHEEL is not set")
CTYPES_FILES = ("__init__.py", "_errors.py", "_functions.py", "_native.py", "_library_error.py")
ERROR_NAMES = (
    "ThinfilmError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)


def test_wheel_build_config() -> None:
    """Given pyproject.toml and wheels.yml, when read, then maturin pyo3 abi3 and no publish."""
    project = tomllib.loads((ROOT / "python" / "pyproject.toml").read_text())
    assert project["build-system"]["build-backend"] == "maturin"
    maturin = project["tool"]["maturin"]
    assert maturin["bindings"] == "pyo3"
    assert maturin["module-name"] == "pyrmaththinfilm._native_pyo3"
    assert maturin["manifest-path"] == "pyo3/Cargo.toml"
    crate = tomllib.loads((ROOT / "python" / "pyo3" / "Cargo.toml").read_text())
    assert "pyo3/abi3-py311" in crate["features"]["abi3"]
    assert crate["features"]["default"] == ["abi3"]
    workflow = (ROOT / ".github" / "workflows" / "wheels.yml").read_text()
    # The platform template builds with the maturin module, not with maturin-action.
    assert "maturin build --release --locked" in workflow
    assert "cibuildwheel" not in workflow
    for platform in ("linux-x86_64", "linux-aarch64", "macos-x86_64", "macos-arm64", "windows"):
        assert f"name: {platform}" in workflow, platform
    assert "secrets" not in workflow
    # Only the trusted-publishing job may upload; no token-based upload command is allowed.
    upload_pattern = r"upload-pypi|twine|maturin upload|PYPI_TOKEN|password:"
    assert not re.search(upload_pattern, workflow, re.IGNORECASE)
    assert "pypa/gh-action-pypi-publish@" in workflow
    assert "id-token: write" in workflow


@needs_wheel
def test_wheel_contents() -> None:
    """Given the built wheel, when its files are listed, then pyo3 module and ctypes layer."""
    assert WHEEL is not None
    names = zipfile.ZipFile(WHEEL).namelist()
    assert any(re.fullmatch(r"pyrmaththinfilm/_native_pyo3[.\w-]*\.(so|pyd)", n) for n in names)
    for name in CTYPES_FILES:
        assert f"pyrmaththinfilm/{name}" in names, name


@needs_wheel
def test_installed_wheel_uses_pyo3() -> None:
    """Given the installed wheel, when pyrmaththinfilm is imported, then _native_pyo3 is in use."""
    package = importlib.import_module("pyrmaththinfilm")
    assert vars(package)["_NATIVE"] == "pyo3"
    layer = vars(package)["_layer"]
    assert layer.__name__ == "pyrmaththinfilm._native_pyo3"
    assert not Path(layer.__file__).resolve().is_relative_to(ROOT / "python")
    assert inspect.unwrap(package.brewster_angle) is layer.brewster_angle
    assert package.ThinfilmError is layer.ThinfilmError


def test_fallback_to_ctypes(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no importable pyo3 module, when pyrmaththinfilm is imported, then ctypes serves it."""
    first = importlib.import_module("pyrmaththinfilm")
    names = sorted(first.__all__)
    # A None entry in sys.modules makes the import of that module fail with ImportError;
    # monkeypatch puts the first package back after the test.
    monkeypatch.setitem(sys.modules, "pyrmaththinfilm._native_pyo3", None)
    monkeypatch.delitem(sys.modules, "pyrmaththinfilm")
    fallback = importlib.import_module("pyrmaththinfilm")
    assert fallback is not first
    assert vars(fallback)["_NATIVE"] == "ctypes"
    assert sorted(fallback.__all__) == names
    for name in ERROR_NAMES:
        assert getattr(fallback, name).__module__ == "pyrmaththinfilm._errors"


@needs_wheel
def test_signatures_are_equal() -> None:
    """Given both layers, when public names are compared, then signatures and errors are equal."""
    package = importlib.import_module("pyrmaththinfilm")
    functions = importlib.import_module("pyrmaththinfilm._functions").FUNCTIONS
    errors = importlib.import_module("pyrmaththinfilm._errors")
    layer = vars(package)["_layer"]
    public = set(package.__all__) - set(ERROR_NAMES) - {"LibraryNotFoundError"}
    assert set(functions) <= public
    for name, function in functions.items():
        compiled = inspect.signature(getattr(layer, name))
        assert str(compiled) == str(inspect.signature(function)), name
    for name in ERROR_NAMES:
        mine, theirs = getattr(layer, name), getattr(errors, name)
        assert [c.__name__ for c in mine.__mro__] == [c.__name__ for c in theirs.__mro__], name
