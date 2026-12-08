"""Build the pyrmaththinfilm platform wheel with the ricemath-thinfilm C library inside."""

from __future__ import annotations

import os
import shutil
import sys
from pathlib import Path

from setuptools import setup
from setuptools.command.build_py import build_py
from setuptools.dist import Distribution

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools before 70.1 keeps the command in the wheel package.
    from wheel.bdist_wheel import bdist_wheel

ROOT = Path(__file__).resolve().parent.parent
LIBRARY = {
    "darwin": "libricemath_thinfilm_capi.dylib",
    "win32": "ricemath_thinfilm_capi.dll",
}.get(sys.platform, "libricemath_thinfilm_capi.so")


def release_dir() -> Path:
    """Return the cargo release folder, honouring CARGO_TARGET_DIR and CARGO_BUILD_TARGET."""
    target = Path(os.environ.get("CARGO_TARGET_DIR") or ROOT / "target")
    if not target.is_absolute():
        target = ROOT / target
    triple = os.environ.get("CARGO_BUILD_TARGET")
    return target / triple / "release" if triple else target / "release"


class BuildWithLibrary(build_py):
    """Build the C library with cargo and copy it into the build copy of pyrmaththinfilm/_lib/."""

    def run(self) -> None:
        """Run cargo, the standard build_py, then copy the shared library."""
        cargo = shutil.which("cargo")
        if cargo is None:
            msg = "cargo is required to build the pyrmaththinfilm wheel"
            raise RuntimeError(msg)
        # The setuptools spawn runs the fixed cargo command without a shell; the manifest path
        # selects the repository root, so cargo writes to its target/ folder.
        manifest = str(ROOT / "Cargo.toml")
        package = "ricemath-thinfilm-capi"
        self.spawn(
            [cargo, "build", "--release", "--locked", "--manifest-path", manifest, "-p", package],
        )
        super().run()
        source = release_dir() / LIBRARY
        if not source.is_file():
            msg = f"cargo did not produce {source}"
            raise FileNotFoundError(msg)
        destination = Path(self.build_lib) / "pyrmaththinfilm" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / LIBRARY)


# bdist_wheel comes from one of two imports above, so pyright cannot prove it is a class.
class PlatformWheel(bdist_wheel):  # pyright: ignore[reportGeneralTypeIssues]
    """Tag the wheel py3-none-<platform>: ctypes needs no CPython ABI."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and drop the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """Mark the distribution as holding a native library, so the wheel is never -any."""

    def has_ext_modules(self) -> bool:
        """Return True: the wheel holds a platform shared library."""
        return True


setup(
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    distclass=BinaryDistribution,
)
