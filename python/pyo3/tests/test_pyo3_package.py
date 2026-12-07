"""The pyo3 package: outside the root workspace, pinned, linted, importable, no unsafe."""

from __future__ import annotations

import json
import re
import shutil
import subprocess
import tomllib
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType


def _toml(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


def test_pyo3_package_is_outside_the_root_workspace(root: Path) -> None:
    """Given the head, cargo metadata at the root has no python/pyo3 member; the lock exists."""
    cargo = shutil.which("cargo")
    assert cargo is not None
    out = subprocess.run(
        [cargo, "metadata", "--offline", "--no-deps", "--format-version", "1"],
        cwd=root,
        capture_output=True,
        check=True,
        text=True,
        timeout=50,
    ).stdout
    metadata = json.loads(out)
    members = [Path(p["manifest_path"]).parent for p in metadata["packages"]]
    assert root / "python" / "pyo3" not in members
    assert "pyrmthinfilm-pyo3" not in {p["name"] for p in metadata["packages"]}
    assert (root / "python" / "pyo3" / "Cargo.lock").is_file()
    assert _toml(root / "Cargo.toml")["workspace"]["exclude"] == ["python/pyo3"]


def test_pyo3_package_manifest_is_pinned_and_linted(root: Path) -> None:
    """Given python/pyo3/Cargo.toml: cdylib, exact pyo3 pin with the features, root lints."""
    manifest = _toml(root / "python" / "pyo3" / "Cargo.toml")
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    pyo3 = manifest["dependencies"]["pyo3"]
    assert re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"])
    assert sorted(pyo3["features"]) == ["abi3-py311", "extension-module"]
    assert manifest["dependencies"]["ricemath-thinfilm"] == {"path": "../.."}
    assert manifest["lints"] == {"workspace": True}
    assert manifest["workspace"]["lints"] == _toml(root / "Cargo.toml")["workspace"]["lints"]


def test_pyo3_module_imports(native: ModuleType) -> None:
    """Given the module built by the gate step, the import succeeds with the full name."""
    assert native.__name__ == "pyrmthinfilm._native_pyo3"
    assert native.__spec__.name == "pyrmthinfilm._native_pyo3"


def test_no_unsafe_and_no_numpy_crate(root: Path) -> None:
    """Given python/pyo3/src, there is no unsafe keyword and no numpy crate dependency."""
    sources = sorted((root / "python" / "pyo3" / "src").rglob("*.rs"))
    assert sources
    for source in sources:
        assert not re.search(r"\bunsafe\b", source.read_text(encoding="utf-8")), source
    manifest = _toml(root / "python" / "pyo3" / "Cargo.toml")
    assert "numpy" not in manifest["dependencies"]
    lock = (root / "python" / "pyo3" / "Cargo.lock").read_text(encoding="utf-8")
    assert 'name = "numpy"' not in lock


def test_gate_runs_the_pyo3_step(root: Path) -> None:
    """Given tools/gate.sh, the pyo3 step builds, lints and installs, and has no SKIPPED line."""
    gate = (root / "tools" / "gate.sh").read_text(encoding="utf-8")
    start = gate.index('step "Python: pyo3 package')
    body = gate[start : gate.index("\nstep ", start + 1)]
    assert "SKIPPED" not in body
    assert "cargo build" in body
    assert "cargo clippy" in body
    assert "-- -D warnings" in body
    assert "maturin develop" in body
    assert "-m python/pyo3/Cargo.toml" in body
    assert "pyproject" not in body
