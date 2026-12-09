"""Gate check of GitHub Actions pins (standard library only): python3 -I tools/check_action_pins.py.

Scans .github/workflows/*.yml. Fails when a workflow pins pypa/gh-action-pypi-publish to the
commit aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b (it does not exist upstream), and when a
`uses: owner/repo@<ref>` line has a ref that is not 40 lowercase hexadecimal characters.
The check makes no network call. `--self-test` runs the built-in cases.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
BAD_PYPI_PIN = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*([^\s#]+)")
SHA_OK = re.compile(r"^[0-9a-f]{40}$")


def check_text(name: str, text: str) -> list[str]:
    """Return one error per bad line of a workflow text, naming the file and line."""
    errors = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PYPI_PIN in line and "pypa/gh-action-pypi-publish@" in line:
            errors.append(f"{name}:{number}: pypa/gh-action-pypi-publish pinned to nonexistent "
                          f"commit {BAD_PYPI_PIN}; use 7245906fb61fa33a13554f9d5fb856fe61758086 "
                          "(v1.14.3)")
        match = USES.match(line)
        if match and "@" in match.group(1) and not match.group(1).startswith("./"):
            ref = match.group(1).rsplit("@", 1)[1]
            if not SHA_OK.match(ref):
                errors.append(f"{name}:{number}: action ref '{ref}' is not a 40 lowercase hex "
                              "commit sha")
    return errors


def self_test() -> None:
    """Check the bad pin, a short sha, and a correct file."""
    bad = ("jobs:\n  p:\n    steps:\n"
           f"      - uses: pypa/gh-action-pypi-publish@{BAD_PYPI_PIN} # v1.14.3\n")
    short = "jobs:\n  b:\n    steps:\n      - uses: actions/checkout@3d3c42e5\n"
    good = ("jobs:\n  p:\n    steps:\n"
            "      - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086"
            " # v1.14.3\n"
            "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n")
    got = check_text("bad.yml", bad)
    if len(got) != 1 or "bad.yml:4:" not in got[0]:
        sys.exit(f"self-test: bad pin not reported at line 4: {got}")
    got = check_text("short.yml", short)
    if len(got) != 1 or "short.yml:4:" not in got[0]:
        sys.exit(f"self-test: short sha not reported at line 4: {got}")
    got = check_text("good.yml", good)
    if got:
        sys.exit(f"self-test: correct file reported: {got}")
    print("check_action_pins self-test: 3 cases passed")


def main() -> None:
    """Check every workflow file of the repository."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return
    errors = []
    files = sorted((ROOT / ".github" / "workflows").glob("*.yml"))
    for path in files:
        rel = path.relative_to(ROOT).as_posix()
        errors += check_text(rel, path.read_text(encoding="utf-8"))
    if errors:
        sys.exit("\n".join(errors))
    print(f"action pins: {len(files)} workflow files, all shas are 40 lowercase hex")


if __name__ == "__main__":
    main()
