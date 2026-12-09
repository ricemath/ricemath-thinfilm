"""Replay the complete Rust fixture stream through both public Python precisions."""

from __future__ import annotations

import os
import re
import struct
from dataclasses import dataclass, replace
from pathlib import Path
from typing import TYPE_CHECKING

import pyrmaththinfilm as thinfilm
import pytest
from pyrmaththinfilm import _errors, _native

if TYPE_CHECKING:
    from collections.abc import Callable, Iterable

# Wire argument kinds: T scalar, I integer, C complex, L layer, V triple,
# M counted layers, A counted spectrum (the fourth spectrum has no count).
# Integer positions are the I slots; M and A consume their own integer counts.
FUNCTIONS = (
    ("normal_index", "CT"),
    ("fresnel_reflection", "ICCT"),
    ("fresnel_transmission", "ICCT"),
    ("interface_reflectance", "ICCT"),
    ("interface_transmittance", "ICCT"),
    ("brewster_angle", "TT"),
    ("critical_angle", "TT"),
    ("refraction_angle", "TTT"),
    ("film_reflection", "ITLCTT"),
    ("film_transmission", "ITLCTT"),
    ("film_reflectance", "ITLCTT"),
    ("film_transmittance", "ITLCTT"),
    ("internal_transmittance", "LTT"),
    ("cascade_reflectance", "TTTTTT"),
    ("cascade_transmittance", "TTTTT"),
    ("slab_reflectance", "ITLTTT"),
    ("slab_transmittance", "ITLTTT"),
    ("pseudo_dielectric", "CCTT"),
    ("quarter_wave_thickness", "TTT"),
    ("bragg_reflectance", "TTITT"),
    ("bragg_bandwidth", "TT"),
    ("ellipsometric_angles", "CC"),
    ("chromaticity", "V"),
    ("cielab", "VV"),
    ("stack_reflection", "ITMCTT"),
    ("stack_transmission", "ITMCTT"),
    ("stack_reflectance", "ITMCTT"),
    ("stack_transmittance", "ITMCTT"),
    ("stack_absorptance", "ITMCTT"),
    ("tristimulus", "AAAA"),
    ("tir_phase_shifts", "TTT"),
    ("tir_phase_difference", "TTT"),
    ("penetration_depth", "TTTT"),
    ("xyz_from_cielab", "VV"),
    ("cielch", "V"),
    ("delta_e76", "VV"),
    ("delta_e2000", "VV"),
    ("stack_ellipsometric_angles", "TMCTT"),
    ("rho_from_angles", "TT"),
    ("ellipsometric_nsc", "TT"),
    ("pseudo_dielectric_from_angles", "TTTT"),
    ("film_phase_thickness", "TLTT"),
    ("film_extremum_wavelength", "TTTTT"),
    ("film_thickness_from_fringes", "TTTTT"),
    ("incoherent_stack_reflectance", "ITMTTT"),
    ("incoherent_stack_transmittance", "ITMTTT"),
    ("incoherent_stack_absorptance", "ITMTTT"),
    ("ideal_ar_index", "TT"),
    ("quarter_wave_ar_reflectance", "TTT"),
    ("v_coat_thicknesses", "TTTTT"),
    ("stack_layer_absorptance", "ITMCTTI"),
    ("stack_layer_absorptances", "ITMCTT"),
    ("stack_flux_at", "ITMCTTIT"),
    ("stack_absorption_density", "ITMCTTIT"),
    ("rough_reflection", "ICCTTT"),
    ("debye_waller_reflection", "ICCTTT"),
    ("rough_transmission", "ICCTTT"),
    ("rough_interface_reflectance", "ICCTTT"),
)
TABLE = {
    name: (getattr(thinfilm, name), getattr(thinfilm, name + "_f32"), layout)
    for name, layout in FUNCTIONS
}


@dataclass(frozen=True)
class Row:
    """One native call, with expected results kept as the original hex text."""

    precision: str
    name: str
    label: str
    arguments: tuple[object, ...]
    expected: str
    status: int
    field: str


def decode_numbers(text: str) -> list[float]:
    """Decode the stream's f64 hex words, including widened f32 values."""
    if text == "-":
        return []
    words = text.split(";")
    assert all(re.fullmatch(r"[0-9a-f]{16}", word) for word in words), text
    return [struct.unpack(">d", bytes.fromhex(word))[0] for word in words]


def decode_arguments(layout: str, values: list[float]) -> tuple[object, ...]:
    """Group wire scalars into public arguments without changing their precision."""
    offset = 0
    arguments: list[object] = []

    def take(count: int) -> list[float]:
        nonlocal offset
        assert count >= 0, "negative argument count"
        assert offset + count <= len(values), "short argument list"
        chunk = values[offset : offset + count]
        offset += count
        return chunk

    def integer() -> int:
        value = take(1)[0]
        result = int(value)
        assert value == result, "noninteger wire argument"
        return result

    def layer() -> thinfilm.Layer:
        re_part, im_part, thickness = take(3)
        return thinfilm.Layer(complex(re_part, im_part), thickness)

    for position, kind in enumerate(layout):
        if kind == "M":
            arguments.append([layer() for _ in range(integer())])
        elif kind == "A":
            size = integer() if position < 3 else len(values) - offset
            arguments.append(take(size))
        elif kind == "I":
            arguments.append(integer())
        elif kind == "C":
            arguments.append(complex(*take(2)))
        elif kind == "L":
            arguments.append(layer())
        else:
            assert kind in {"T", "V"}, kind
            arguments.append(take(3) if kind == "V" else take(1)[0])
    assert offset == len(values), "unused wire arguments"
    return tuple(arguments)


def decode_line(line: str) -> Row:
    """Decode one R line for replay here or in the thread test."""
    columns = line.split("\t")
    assert len(columns) == 8, "malformed R row"
    tag, precision, number, label, args, expected, status, field = columns
    assert tag == "R", "invalid row tag"
    assert precision in {"f64", "f32"}, "invalid precision"
    index = int(number)
    assert 0 <= index < len(FUNCTIONS), f"unknown function ID {index}"
    name, layout = FUNCTIONS[index]
    decode_numbers(expected)
    return Row(
        precision,
        name,
        label,
        decode_arguments(layout, decode_numbers(args)),
        expected,
        int(status),
        field,
    )


def load_rows() -> tuple[list[Row], int]:
    """Read the required fixture stream and reject missing or malformed framing."""
    given = os.environ.get("RICEMATH_THINFILM_RESULTS")
    assert given, "RICEMATH_THINFILM_RESULTS must name the Rust fixture results file"
    rows = []
    end = None
    for line in Path(given).read_text().splitlines():
        assert end is None, "row after END or duplicate END"
        if line.startswith("END "):
            assert re.fullmatch(r"END \d+", line), "malformed END"
            end = int(line[4:])
        else:
            rows.append(decode_line(line))
    assert end is not None, "missing END"
    return rows, end


def c_status(row: Row) -> int:
    """Insert C slice-length parameters into the logical Rust error position."""
    position, kind = divmod(row.status, 256)
    layout = TABLE[row.name][2]
    # capi/src/lib.rs stack_more_export uses stack_call's shared input list:
    # layer and depth have no position there; their core detail names survive.
    if (
        row.name in {"stack_layer_absorptance", "stack_flux_at", "stack_absorption_density"}
        and position > 6
    ):
        return kind
    # docs/c-api.md: a layer slice is layers, layers_len; later inputs shift.
    added_lengths = layout[: max(position - 1, 0)].count("M")
    return kind + 256 * (position + added_lengths)


def compare_call(row: Row) -> str | None:
    """Return a diagnostic on any status, result bit or detail-field difference."""
    function_f64, function_f32, _ = TABLE[row.name]
    function: Callable[..., float | Iterable[float]] = (
        function_f32 if row.precision == "f32" else function_f64
    )
    status, field, encoded = 0, "-", "-"
    try:
        result = function(*row.arguments)
    except thinfilm.ThinfilmError as error:
        status, field = error.status, error.name or "-"
    else:
        values = (result,) if isinstance(result, (int, float)) else tuple(result)
        encoded = ";".join(struct.pack(">d", value).hex() for value in values) or "-"
    actual = (status, encoded, field)
    expected = (c_status(row), row.expected, row.field)
    if actual != expected:
        return f"{row.precision} {row.name} {row.label}: expected {expected}, got {actual}"
    return None


def test_fixture_rows_replay() -> None:
    """Given Rust rows, when Python replays all calls, then bits and details agree."""
    rows, _ = load_rows()
    differences = []
    count = 0
    for row in rows:
        difference = compare_call(row)
        if difference:
            count += 1
            if len(differences) < 10:
                differences.append(difference)
    assert count == 0, f"{count} differing rows (first ten):\n" + "\n".join(differences)


def test_every_function_covered() -> None:
    """Given the stream, when counted, then all functions and END are covered."""
    rows, end = load_rows()
    source = Path(__file__).resolve().parents[2] / "wasm/src/lib.rs"
    names_block = source.read_text().split("names! {", 1)[1].split("}", 1)[0]
    names = re.findall(r'c"(\w+)"', names_block)
    assert names == [name for name, _ in FUNCTIONS], "function ID table differs from Rust"
    assert len(TABLE) == len(FUNCTIONS), "duplicate table entry"
    assert len(rows) == end, f"END {end}, read {len(rows)} R rows"
    for precision in ("f64", "f32"):
        seen = {row.name for row in rows if row.precision == precision}
        assert seen == set(TABLE), f"{precision}: missing functions {set(TABLE) - seen}"


def test_missing_results_fails(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given an unset results variable, when loading, then fail and name it."""
    monkeypatch.delenv("RICEMATH_THINFILM_RESULTS", raising=False)
    with pytest.raises(AssertionError, match="RICEMATH_THINFILM_RESULTS"):
        load_rows()


def test_comparison_detects_differences() -> None:
    """Given a matching scalar row, when one expected field changes, then report it."""
    rows, _ = load_rows()
    for precision in ("f64", "f32"):
        row = next(
            row
            for row in rows
            if row.name == "brewster_angle" and row.precision == precision and row.status == 0
        )
        assert compare_call(row) is None
        changed_bits = f"{int(row.expected, 16) ^ 1:016x}"
        for changed in (
            replace(row, expected=changed_bits),
            replace(row, status=1),
            replace(row, field="unexpected_field"),
        ):
            difference = compare_call(changed)
            assert difference is not None
            assert row.name in difference
            assert row.label in difference


@pytest.mark.parametrize("precision", ["f64", "f32"])
def test_slice_error_positions(precision: str) -> None:
    """Given slice errors, when replayed, then C positions and named errors agree."""
    rows, _ = load_rows()
    seen_before, seen_after, seen_unpositioned = set(), set(), set()
    for row in rows:
        layout = TABLE[row.name][2]
        if row.precision != precision or row.status & 255 != 1 or "M" not in layout:
            continue
        position = row.status >> 8
        if c_status(row) == 1:
            seen_unpositioned.add(row.field)
        elif position > layout.index("M") + 1:
            seen_after.add(row.name)
        else:
            seen_before.add(row.name)
        assert compare_call(row) is None
        for changed in (
            replace(row, status=row.status ^ 1),
            replace(row, field="unexpected_field"),
        ):
            assert compare_call(changed) is not None
        if position <= layout.index("M") + 1:
            assert compare_call(replace(row, status=row.status + 256)) is not None
    sliced = {name for name, layout in FUNCTIONS if "M" in layout}
    assert seen_before == sliced
    assert seen_after == sliced - {"stack_ellipsometric_angles"}
    assert seen_unpositioned == {"layer", "depth"}


def test_documented_c_error_positions() -> None:
    """Given core errors, when translated, then documented C positions are used."""
    rows, _ = load_rows()
    # docs/c-api.md inserts layers_len before substrate; stack_call leaves
    # layer and depth unpositioned while preserving their detail names.
    cases = (
        ("stack_reflectance", "layers", 3, 3),
        ("stack_reflectance", "substrate", 4, 5),
        ("stack_reflectance", "wavelength", 5, 6),
        ("stack_reflectance", "angle", 6, 7),
        ("stack_layer_absorptance", "layer", 7, 0),
        ("stack_flux_at", "depth", 8, 0),
    )
    for precision in ("f64", "f32"):
        for name, field, logical_position, c_position in cases:
            matching = [
                row
                for row in rows
                if row.precision == precision
                and row.name == name
                and row.field == field
                and row.status == 256 * logical_position + 1
            ]
            assert matching, f"missing {precision} {name} {field} error fixture"
            for row in matching:
                assert c_status(row) == 256 * c_position + 1
                assert compare_call(row) is None


@pytest.mark.parametrize(
    ("contents", "message"),
    [
        ("", "missing END"),
        ("END invalid\n", "malformed END"),
        ("END 0\nEND 0\n", "row after END or duplicate END"),
        ("END 0\nR\n", "row after END or duplicate END"),
    ],
)
def test_invalid_stream_fails(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, contents: str, message: str
) -> None:
    """Given broken framing, when loading rows, then reject the stream explicitly."""
    stream = tmp_path / "results.tsv"
    stream.write_text(contents)
    monkeypatch.setenv("RICEMATH_THINFILM_RESULTS", str(stream))
    with pytest.raises(AssertionError, match=message):
        load_rows()


@pytest.mark.parametrize(
    ("code", "error_type"),
    [
        (1, _errors.InvalidInputError),
        (2, _errors.NoValueError),
        (3, _errors.NullPointerError),
        (4, _errors.PanicError),
        (5, _errors.UnknownError),
    ],
)
def test_error_variant_mapping(code: int, error_type: type[Exception]) -> None:
    """Given safe synthetic C details, when decoded, then every error class preserves fields.

    The ctypes classes of _errors are used here: with the pyo3 module the public classes are the
    classes of pyrmaththinfilm._native_pyo3, and the replay above checks them.
    """
    detail = _native.Detail()
    detail.code, detail.field, detail.reason = code, b"wavelength", b"verification error"
    detail.set = 31
    detail.expected, detail.found, detail.index = 3, 2, 1
    detail.expected_value, detail.found_value = 4.0, -1.0
    with pytest.raises(error_type) as raised:
        _errors.check(code, detail)
    error = raised.value
    assert isinstance(error, _errors.ThinfilmError)
    assert (error.status, error.kind) == (code, code)
    assert error.kind_name
    assert (error.name, error.reason, error.position) == ("wavelength", "verification error", None)
    assert (error.expected, error.found, error.index) == (3, 2, 1)
    assert (error.expected_value, error.found_value) == (4.0, -1.0)
    detail.reason = b"changed after call"
    assert error.reason == "verification error"


@pytest.mark.parametrize("single", [False, True])
def test_public_error_variants(*, single: bool) -> None:
    """Given invalid and undefined public calls, when evaluated, then error variants differ."""
    invalid = thinfilm.brewster_angle_f32 if single else thinfilm.brewster_angle
    undefined = thinfilm.critical_angle_f32 if single else thinfilm.critical_angle
    with pytest.raises(thinfilm.InvalidInputError) as raised:
        invalid(0.0, float("nan"))
    assert raised.value.name == "incident"
    assert raised.value.position == 0
    assert raised.value.reason
    with pytest.raises(thinfilm.NoValueError) as raised:
        undefined(1.0, 1.5)
    assert raised.value.kind == 2
    assert raised.value.reason
