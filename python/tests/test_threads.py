"""Compare concurrent native calls with serial calls over every fixture argument."""

from __future__ import annotations

import struct
from concurrent.futures import ThreadPoolExecutor
from time import monotonic
from typing import TYPE_CHECKING

import ricemath_thinfilm as thinfilm
from test_replay import TABLE, Row, load_rows

if TYPE_CHECKING:
    from collections.abc import Callable, Iterable


def outcome(
    row: Row,
) -> tuple[type, tuple[bytes, ...]] | tuple[type[thinfilm.ThinfilmError], int, str]:
    """Capture result types and bits, or the error class, status and name."""
    function_f64, function_f32, _ = TABLE[row.name]
    function: Callable[..., float | Iterable[float]] = (
        function_f32 if row.precision == "f32" else function_f64
    )
    try:
        result = function(*row.arguments)
    except thinfilm.ThinfilmError as error:
        return type(error), error.status, error.name
    values = (result,) if isinstance(result, (int, float)) else tuple(result)
    return type(result), tuple(struct.pack(">d", value) for value in values)


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when every row runs four times, then serial bits agree."""
    started = monotonic()
    rows, end = load_rows()
    assert rows
    assert len(rows) == end
    for precision in ("f64", "f32"):
        assert {row.name for row in rows if row.precision == precision} == set(TABLE)
    serial = [outcome(row) for row in rows]
    assert any(issubclass(result[0], thinfilm.ThinfilmError) for result in serial)

    def check_partition(partition: int) -> None:
        for index in range(partition, len(rows), 8):
            row = rows[index]
            assert outcome(row) == serial[index], (row.precision, row.name, row.label)

    # The C library has no state; each call makes its own detail struct.
    # ctypes.CDLL releases the interpreter lock during each native call.
    with ThreadPoolExecutor(max_workers=8) as executor:
        list(executor.map(check_partition, list(range(8)) * 4))
    assert monotonic() - started < 20, "thread replay must finish within 20 seconds"
