"""The compiled module says gil_used = false: the import does not turn the GIL on."""

import json
import subprocess
import sys
import sysconfig
from pathlib import Path

from gil_probe import compare

PROBE = Path(__file__).with_name("gil_probe.py")
FREE = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_import_keeps_the_gil_state() -> None:
    """A fresh process reads the same value before and after the import."""
    done = subprocess.run(
        [sys.executable, str(PROBE)], capture_output=True, text=True, check=True
    )
    seen = json.loads(done.stdout)
    assert compare(seen["before"], seen["after"], FREE)
    if FREE:
        assert seen == {"before": False, "after": False}


def test_compare_rejects_a_wrong_pair() -> None:
    """The compare function says no when the import turned the GIL on."""
    assert not compare(False, True, False)
    assert not compare(False, True, True)
    assert not compare(True, True, True)
    assert compare(True, True, False)
    assert compare(False, False, True)
