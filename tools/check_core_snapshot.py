"""Check the vendored copy of the shared number crate against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test
Each `file <sha256> <path>` line of SNAPSHOT must match one file; a missing, extra, changed or
linked file is an error that names the file. Python standard library only.
"""

import hashlib
import os
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def read_wanted(snap: Path) -> dict[str, str]:
    """Return path -> sha256 from the `file` lines of SNAPSHOT."""
    wanted = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "file":
            wanted[parts[2]] = parts[1]
    return wanted


def scan(folder: Path) -> tuple[set[str], list[str]]:
    """Return the regular files below folder (except SNAPSHOT) and the linked paths."""
    found: set[str] = set()
    linked: list[str] = []
    for dirpath, dirnames, filenames in os.walk(folder, followlinks=False):
        for name in dirnames + filenames:
            full = Path(dirpath) / name
            rel = full.relative_to(folder).as_posix()
            if full.is_symlink():
                linked.append(f"{rel}: linked file")
            elif name in filenames and rel != "SNAPSHOT":
                found.add(rel)
    return found, linked


def check(folder: Path) -> list[str]:
    """Return a list of error strings for the folder."""
    snap = folder / "SNAPSHOT"
    if not snap.is_file() or snap.is_symlink():
        return [f"{snap}: SNAPSHOT is missing"]
    wanted = read_wanted(snap)
    found, errors = scan(folder)
    for rel, digest in sorted(wanted.items()):
        if rel in found:
            if hashlib.sha256((folder / rel).read_bytes()).hexdigest() != digest:
                errors.append(f"{rel}: changed")
        elif not (folder / rel).is_symlink():
            errors.append(f"{rel}: missing")
    errors.extend(f"{rel}: extra file" for rel in sorted(found - set(wanted)))
    return errors


def change(d: Path) -> None:
    """Change one byte count of a file."""
    f = d / "src" / "measured.rs"
    f.write_bytes(f.read_bytes() + b" ")


def remove(d: Path) -> None:
    """Remove a file."""
    (d / "src" / "measured.rs").unlink()


def extra(d: Path) -> None:
    """Add a file."""
    (d / "src" / "extra.rs").write_text("x", encoding="utf-8")


def link(d: Path) -> None:
    """Replace a file with a link."""
    f = d / "src" / "lib.rs"
    f.unlink()
    f.symlink_to(d / "src" / "float.rs")


def self_test() -> int:
    """Run the checker on copies below target/ and return an exit code."""
    base = ROOT / "target" / "check_core_snapshot_selftest"
    if base.exists():
        shutil.rmtree(base)
    base.mkdir(parents=True)
    cases = [
        ("changed", change, "src/measured.rs: changed"),
        ("missing", remove, "src/measured.rs: missing"),
        ("extra", extra, "src/extra.rs: extra file"),
        ("linked", link, "linked file"),
        ("clean", None, ""),
    ]
    bad = 0
    for tag, mutate, word in cases:
        dest = base / tag
        shutil.copytree(DEFAULT, dest)
        if mutate:
            mutate(dest)
        errs = check(dest)
        if (word and not any(word in e for e in errs)) or (not word and errs):
            print(f"self-test {tag}: unexpected result {errs}", file=sys.stderr)
            bad += 1
    shutil.rmtree(base)
    return 1 if bad else 0


def main(argv: list[str]) -> int:
    """Entry point."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    folder = Path(argv[1]) if len(argv) > 1 else DEFAULT
    errors = check(folder)
    for e in errors:
        print(f"check_core_snapshot: {e}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
