"""The compiled module says gil_used = false: the import does not turn the GIL on."""

import json
import os
import subprocess
import sys
import sysconfig
from pathlib import Path

import pyrmaththinfilm
from gil_probe import compare

HERE = Path(__file__).parent
FREE = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_import_keeps_the_gil_state() -> None:
    """A fresh process reads the same value before and after the import."""
    package_dir = str(Path(pyrmaththinfilm.__file__).resolve().parent.parent)
    env = dict(os.environ)
    env["PYTHONPATH"] = os.pathsep.join(filter(None, [package_dir, env.get("PYTHONPATH", "")]))
    done = subprocess.run(
        [sys.executable, str(HERE / "gil_probe.py")],
        capture_output=True,
        text=True,
        check=False,
        timeout=30,
        cwd=HERE,
        env=env,
    )
    assert done.returncode == 0, f"gil_probe failed: {done.stderr}"
    seen = json.loads(done.stdout)
    assert compare(before=seen["before"], after=seen["after"], free_threaded=FREE)
    if FREE:
        assert seen == {"before": False, "after": False}


def test_compare_rejects_a_wrong_pair() -> None:
    """The compare function says no when the import turned the GIL on."""
    assert not compare(before=False, after=True, free_threaded=False)
    assert not compare(before=False, after=True, free_threaded=True)
    assert not compare(before=True, after=True, free_threaded=True)
    assert compare(before=True, after=True, free_threaded=False)
    assert compare(before=False, after=False, free_threaded=True)
