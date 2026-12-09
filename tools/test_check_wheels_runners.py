"""Tests for tools/check_wheels_runners.py.

Run with: python3 -I tools/test_check_wheels_runners.py
"""

import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_wheels_runners

OLD_13 = "macos-" + "13"
OLD_14 = "macos-" + "14"
NEW_INTEL = "macos-15-intel"
NEW_ARM = "macos-15"


def write_workflow(root: str, name: str, text: str) -> None:
    """Write one workflow file under the root's .github/workflows folder."""
    folder = Path(root) / ".github" / "workflows"
    folder.mkdir(parents=True, exist_ok=True)
    (folder / name).write_text(text, encoding="utf-8")


def test_retired_macos13_fails() -> None:
    """A workflow naming the retired macos-13 runner is reported on its line."""
    with tempfile.TemporaryDirectory() as root:
        write_workflow(root, "wheels.yml", f"    os: {OLD_13}\n")
        hits = check_wheels_runners.find_retired(root)
        assert len(hits) == 1
        assert "wheels.yml:1" in hits[0]


def test_retired_macos14_fails() -> None:
    """A workflow naming the retired macos-14 runner is reported."""
    with tempfile.TemporaryDirectory() as root:
        write_workflow(root, "wheels.yml", f"    os: {OLD_14}\n")
        assert len(check_wheels_runners.find_retired(root)) == 1


def test_current_runners_pass() -> None:
    """Workflows naming only the current runners produce no hits."""
    with tempfile.TemporaryDirectory() as root:
        write_workflow(root, "wheels.yml", f"    os: {NEW_INTEL}\n    os: {NEW_ARM}\n")
        assert check_wheels_runners.find_retired(root) == []


def test_no_workflow_folder_passes() -> None:
    """A tree without a workflow folder produces no hits."""
    with tempfile.TemporaryDirectory() as root:
        assert check_wheels_runners.find_retired(root) == []


if __name__ == "__main__":
    for name, case in sorted(globals().items()):
        if name.startswith("test_") and callable(case):
            case()
    print("check_wheels_runners tests: OK")
