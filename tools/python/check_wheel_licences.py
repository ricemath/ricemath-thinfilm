"""Check that each wheel carries the repository licence files unchanged."""

from __future__ import annotations

import sys
import zipfile
from pathlib import Path

NAMES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normalized(data: bytes) -> bytes:
    """Normalize line endings so Windows checkout conversion does not cause false failures."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def fail(message: str) -> None:
    """Raise a licence check error with the supplied detail."""
    raise ValueError(message)


def check(folder: Path, root: Path) -> None:
    """Raise ValueError when a wheel lacks or changes a licence file."""
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        fail(f"no wheel files found in {folder}")
    expected = {name: normalized((root / name).read_bytes()) for name in NAMES}
    for wheel_path in wheels:
        with zipfile.ZipFile(wheel_path) as wheel:
            for name in NAMES:
                suffix = f".dist-info/licenses/{name}"
                inside = [path for path in wheel.namelist() if path.endswith(suffix)]
                if len(inside) != 1:
                    fail(f"{wheel_path}: expected one {suffix}, found {inside}")
                if normalized(wheel.read(inside[0])) != expected[name]:
                    fail(f"{wheel_path}: {name} differs from the repository file")


def main() -> int:
    """Run the command line wheel check."""
    if len(sys.argv) != 2:
        print(f"usage: {Path(sys.argv[0]).name} FOLDER", file=sys.stderr)
        return 2
    try:
        check(Path(sys.argv[1]), Path(__file__).resolve().parents[2])
    except (OSError, ValueError, zipfile.BadZipFile) as error:
        print(error, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
