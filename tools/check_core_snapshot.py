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


def check(folder):
    """Return a list of error strings for the folder."""
    folder = Path(folder)
    snap = folder / "SNAPSHOT"
    if not snap.is_file() or snap.is_symlink():
        return [f"{snap}: SNAPSHOT is missing"]
    wanted = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "file":
            wanted[parts[2]] = parts[1]
    errors = []
    found = set()
    for dirpath, dirnames, filenames in os.walk(folder, followlinks=False):
        for name in dirnames + filenames:
            full = Path(dirpath) / name
            if full.is_symlink():
                errors.append(f"{full.relative_to(folder)}: linked file")
        for name in filenames:
            full = Path(dirpath) / name
            rel = full.relative_to(folder).as_posix()
            if rel != "SNAPSHOT" and not full.is_symlink():
                found.add(rel)
    for rel, digest in sorted(wanted.items()):
        full = folder / rel
        if rel not in found:
            if not full.is_symlink():
                errors.append(f"{rel}: missing")
            continue
        if hashlib.sha256(full.read_bytes()).hexdigest() != digest:
            errors.append(f"{rel}: changed")
    for rel in sorted(found - set(wanted)):
        errors.append(f"{rel}: extra file")
    return errors


def self_test():
    """Run the checker on copies below target/ and return an exit code."""
    base = ROOT / "target" / "check_core_snapshot_selftest"
    if base.exists():
        shutil.rmtree(base)
    base.mkdir(parents=True)
    ok = True

    def fresh(tag):
        dest = base / tag
        shutil.copytree(DEFAULT, dest)
        return dest

    def expect(tag, mutate, word):
        nonlocal ok
        dest = fresh(tag)
        mutate(dest)
        errs = check(dest)
        if not any(word in e for e in errs):
            print(f"self-test {tag}: expected '{word}', got {errs}", file=sys.stderr)
            ok = False

    def change(d):
        f = d / "src" / "measured.rs"
        f.write_bytes(f.read_bytes() + b" ")

    def remove(d):
        (d / "src" / "measured.rs").unlink()

    def extra(d):
        (d / "src" / "extra.rs").write_text("x", encoding="utf-8")

    def link(d):
        f = d / "src" / "lib.rs"
        f.unlink()
        f.symlink_to(d / "src" / "float.rs")

    expect("changed", change, "src/measured.rs: changed")
    expect("missing", remove, "src/measured.rs: missing")
    expect("extra", extra, "src/extra.rs: extra file")
    expect("linked", link, "linked file")
    if check(fresh("clean")):
        print("self-test: clean copy failed", file=sys.stderr)
        ok = False
    shutil.rmtree(base)
    return 0 if ok else 1


def main(argv):
    """Entry point."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    folder = argv[1] if len(argv) > 1 else DEFAULT
    errors = check(folder)
    for e in errors:
        print(f"check_core_snapshot: {e}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
