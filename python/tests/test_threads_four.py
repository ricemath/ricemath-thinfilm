"""Four threads replay the fixture rows; the free-threaded build keeps the GIL off."""

from __future__ import annotations

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from itertools import chain

from test_replay import load_rows
from test_threads import outcome


def test_four_threads_equal_one_thread_bits() -> None:
    """Given four threads, when each runs a quarter of the rows, then the bits equal one thread."""
    rows, _ = load_rows()
    assert rows
    serial = [outcome(row) for row in rows]

    def run(part: int) -> list[tuple[int, object]]:
        return [(index, outcome(rows[index])) for index in range(part, len(rows), 4)]

    with ThreadPoolExecutor(max_workers=4) as executor:
        parts = list(executor.map(run, range(4)))
    results = dict(chain.from_iterable(parts))
    assert len(results) == len(rows)
    assert all(results[index] == serial[index] for index in range(len(rows)))


def test_import_keeps_gil_state() -> None:
    """Given the GIL is off before the import, when the package is imported, then it stays off."""
    done = subprocess.run(  # The executable and code are fixed test inputs.
        [
            sys.executable,
            "-c",
            (
                "import sys\n"
                "if not hasattr(sys, '_is_gil_enabled') or sys._is_gil_enabled():\n"
                "    raise SystemExit(0)\n"
                "import pyrmaththinfilm\n"
                "raise SystemExit(1 if sys._is_gil_enabled() else 0)\n"
            ),
        ],
        check=False,
        timeout=30,
    )
    assert done.returncode == 0
