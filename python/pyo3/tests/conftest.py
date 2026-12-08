"""Fixtures of the pyo3 tests: the pyo3 module and the ctypes package of the source tree."""

from __future__ import annotations

import importlib
import importlib.util
import sys
from pathlib import Path
from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[3]
SOURCE_PACKAGE = ROOT / "python" / "pyrmaththinfilm"
ALIAS = "_ctypes_pyrmaththinfilm"


@pytest.fixture(scope="session")
def root() -> Path:
    """Return the repository root."""
    return ROOT


@pytest.fixture(scope="session")
def native() -> ModuleType:
    """Import the module that the gate step installed with maturin develop."""
    return importlib.import_module("pyrmaththinfilm._native_pyo3")


@pytest.fixture(scope="session")
def ctypes_errors() -> ModuleType:
    """Load the module _errors.py of the source tree under another package name.

    The installed package pyrmaththinfilm holds the pyo3 module; the ctypes package of the source
    tree is loaded as its own package so that both can be compared in one process.
    """
    if ALIAS not in sys.modules:
        spec = importlib.util.spec_from_file_location(
            ALIAS, SOURCE_PACKAGE / "__init__.py", submodule_search_locations=[str(SOURCE_PACKAGE)]
        )
        assert spec is not None
        assert spec.loader is not None
        package = importlib.util.module_from_spec(spec)
        sys.modules[ALIAS] = package
        spec.loader.exec_module(package)
    return importlib.import_module(f"{ALIAS}._errors")
