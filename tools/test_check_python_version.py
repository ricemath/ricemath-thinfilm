"""Tests for tools/check_python_version.py.

Run with: python3 -I tools/test_check_python_version.py
"""

import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_python_version


def write_tree(root: str, crate: str, python: str) -> None:
    """Write a root Cargo.toml and a python/pyproject.toml with the given versions."""
    base = Path(root)
    (base / "python").mkdir(parents=True, exist_ok=True)
    cargo = f'[package]\nname = "x"\nversion = "{crate}"\n'
    (base / "Cargo.toml").write_text(cargo, encoding="utf-8")
    (base / "python" / "pyproject.toml").write_text(
        f'[project]\nname = "y"\nversion = "{python}"\n', encoding="utf-8"
    )


def test_different_versions_fail() -> None:
    """A pyproject version that differs from the crate is a problem."""
    with tempfile.TemporaryDirectory() as root:
        write_tree(root, "0.1.1", "0.1.0")
        assert len(check_python_version.check(root)) == 1


def test_equal_versions_pass() -> None:
    """Equal versions give no problem."""
    with tempfile.TemporaryDirectory() as root:
        write_tree(root, "0.1.1", "0.1.1")
        assert check_python_version.check(root) == []


def test_real_tree_passes() -> None:
    """The repository itself has equal versions."""
    assert check_python_version.check(str(Path(__file__).resolve().parent.parent)) == []


if __name__ == "__main__":
    test_different_versions_fail()
    test_equal_versions_pass()
    test_real_tree_passes()
    print("check_python_version tests passed")
