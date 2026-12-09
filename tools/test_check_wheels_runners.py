#!/usr/bin/env python3
"""Tests for tools/check_wheels_runners.py. Run: python3 -I tools/test_check_wheels_runners.py"""
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_wheels_runners  # noqa: E402

OLD = "macos-" + "13"
OLD14 = "macos-" + "14"
NEW = "macos-15-intel"


def write_workflow(root, name, text):
    folder = Path(root) / ".github" / "workflows"
    folder.mkdir(parents=True, exist_ok=True)
    (folder / name).write_text(text, encoding="utf-8")


class RetiredRunnerCheck(unittest.TestCase):
    def test_retired_macos13_fails(self):
        with tempfile.TemporaryDirectory() as root:
            write_workflow(root, "wheels.yml", f"    os: {OLD}\n")
            hits = check_wheels_runners.find_retired(root)
            self.assertEqual(len(hits), 1)
            self.assertIn("wheels.yml:1", hits[0])

    def test_retired_macos14_fails(self):
        with tempfile.TemporaryDirectory() as root:
            write_workflow(root, "wheels.yml", f"    os: {OLD14}\n")
            self.assertEqual(len(check_wheels_runners.find_retired(root)), 1)

    def test_current_runners_pass(self):
        with tempfile.TemporaryDirectory() as root:
            write_workflow(root, "wheels.yml", f"    os: {NEW}\n    os: macos-15\n")
            self.assertEqual(check_wheels_runners.find_retired(root), [])

    def test_no_workflow_folder_passes(self):
        with tempfile.TemporaryDirectory() as root:
            self.assertEqual(check_wheels_runners.find_retired(root), [])


if __name__ == "__main__":
    unittest.main()
