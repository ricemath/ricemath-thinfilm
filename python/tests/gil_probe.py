"""Print the state of the GIL before and after the import of the package, in a fresh process."""

import importlib
import json
import sys


def state() -> bool:
    """Return True when the GIL is on (a Python without the call always has it)."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def compare(*, before: bool, after: bool, free_threaded: bool) -> bool:
    """Return True when the import left the GIL as it must be."""
    return (not before and not after) if free_threaded else before == after


def main() -> None:
    """Print the two values as JSON."""
    before = state()
    importlib.import_module("pyrmaththinfilm")  # the import is the thing that is measured

    print(json.dumps({"before": before, "after": state()}))


if __name__ == "__main__":
    main()
