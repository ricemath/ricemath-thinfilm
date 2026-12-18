"""Write the COBOL replay program and its case file.

Usage: python3 -I cobol/tools/gen_replay.py LIBRARY CASES_OUT PROGRAM_OUT

The program is written from capi/include/ricemath_thinfilm.h. The case file has one row per
fixture row of tests/fixtures (the oracle value is the expected result) and, for each function
that has no fixture row, one row whose expected result is the result of the C library itself
(read through ctypes). Every number is written as the bits of the C type, in hexadecimal,
so that COBOL reads exactly the value that the fixture holds.
"""
from __future__ import annotations

import ctypes
import re
import struct
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

ROOT = Path(__file__).resolve().parent.parent.parent
SKIP = {"rm_thinfilm_error_kind", "rm_thinfilm_error_kind_name", "rm_thinfilm_version"}
COMP = {"re": 0, "im": 1, "psi": 0, "delta": 1, "x": 0, "y": 1, "z": 2, "l": 0, "a": 1, "b": 2,
        "-": 0}
DEFAULTS = {"polarization": 0.0, "wavelength": 550.0, "wavelength_1": 500.0, "wavelength_2": 600.0,
            "thickness": 100.0, "angle": 0.4, "psi": 0.5, "delta": 1.5, "tangential_index": 0.3,
            "pairs": 4.0, "layer": 0.0, "depth": 20.0, "order": 2.0, "roughness": 2.0,
            "ambient": 1.0, "incident": 1.5, "transmitted": 1.0, "index": 1.5, "high": 2.3,
            "low": 1.4, "substrate": 1.52, "exit": 1.0, "film": 1.38, "film_index": 1.38,
            "outer": 1.38, "inner": 2.1, "front_reflectance": 0.04, "front_transmittance": 0.9,
            "front_reflectance_back": 0.05, "front_transmittance_back": 0.9,
            "back_reflectance": 0.04, "back_transmittance": 0.9, "internal": 0.8}
VEC = {"xyz": [30.0, 40.0, 50.0], "white": [95.0, 100.0, 108.0], "lab": [50.0, 10.0, -20.0],
       "lab1": [50.0, 10.0, -20.0], "lab2": [52.0, 12.0, -18.0]}


class Param:
    """One parameter of a C function of the header."""

    def __init__(self, text: str, *, f32: bool) -> None:
        """Parse the parameter text of the header."""
        self.text, self.f32 = text, f32
        m = re.match(r"(const )?(\w+)\s*(\*?)\s*(\w+)(\[(\d+)\])?$", text.strip())
        self.ctype, self.ptr, self.name = m.group(2), bool(m.group(3)), m.group(4)
        self.count = int(m.group(6)) if m.group(6) else 0
        self.const = bool(m.group(1))
        if self.ctype == "rm_thinfilm_error_detail":
            self.kind = "detail"
        elif self.name == "out":
            self.kind = "out"
            self.size = self.count or (2 if "complex" in self.ctype else 1)
        elif self.ctype.startswith("rm_thinfilm_complex"):
            self.kind = "c"
        elif self.ctype.startswith("rm_thinfilm_layer"):
            self.kind = "l"
        elif self.count:
            self.kind = "v"
        elif self.ptr:
            self.kind = "S"
        elif self.ctype == "size_t" and self.name.endswith("_len"):
            self.kind = "len"
        elif self.ctype in ("int32_t", "uint32_t", "size_t"):
            self.kind = "i"
        else:
            self.kind = "s"


def parse(header: str) -> list:
    """Return (name, f32, params) for each function of the header."""
    funcs = []
    for m in re.finditer(r"^(?:int32_t|const char \*) (rm_thinfilm_\w+)\((.*)\);$", header,
                          re.MULTILINE):
        name = m.group(1)
        if name in SKIP:
            continue
        f32 = name.endswith("_f32")
        params = [Param(p, f32=f32) for p in m.group(2).split(", ")]
        funcs.append((name, f32, params))
    return funcs


def wire_layout(params: list) -> bool:
    """Return the kinds of the wire values: the count first when a variable array exists."""
    return any(p.kind == "S" or (p.kind == "l" and p.name not in ("film", "layer", "slab"))
                   for p in params)


def numbers(params: list) -> tuple[int, int]:
    """Return the number of fixed wire values and the size of one variable element."""
    fixed, per = 0, 0
    for p in params:
        if p.kind in ("i", "s"):
            fixed += 1
        elif p.kind == "c":
            fixed += 2
        elif p.kind == "v":
            fixed += p.count
        elif p.kind == "l":
            if p.name in ("film", "layer", "slab"):
                fixed += 3
            else:
                per += 3
        elif p.kind == "S":
            per += 1
    return fixed, per


def bits(value: float, *, f32: bool) -> str:
    """Return the bits of the C value as 16 hexadecimal digits."""
    if f32:
        word = struct.unpack("<I", struct.pack("<f", value))[0]
        return f"00000000{word:08x}"
    word = struct.unpack("<Q", struct.pack("<d", value))[0]
    return f"{word:016x}"


def build_wire(params: list, values: list) -> tuple[int, list]:
    """Order the plain values (polarization first, then fixture arguments) as the wire."""
    fixed, per = numbers(params)
    n = (len(values) - fixed) // per if per else 0
    if per and len(values) != fixed + per * n:
        msg = "argument count"
        raise ValueError(msg)
    return n, values


def default_values(params: list, n: int = 3) -> list:
    """Return default wire values for the parameters."""
    values = []
    for p in params:
        if p.kind in ("i", "s"):
            values.append(DEFAULTS[p.name])
        elif p.kind == "c":
            values += [1.5, 0.1] if p.name != "substrate" else [1.52, 0.0]
        elif p.kind == "v":
            values += VEC[p.name]
        elif p.kind == "l":
            if p.name in ("film", "layer", "slab"):
                values += [1.38, 0.0, 100.0]
            else:
                for q in range(n):
                    values += [1.38 + 0.4 * q, 0.0, 100.0]
        elif p.kind == "S":
            values += [float(q + 1) * 0.1 for q in range(n * 1)] if p.name == "spectrum" else [
                0.5 + 0.1 * q for q in range(n)]
    return values


class _CallBuilder:
    """Collect the ctypes argument types and values of one call of the C library."""

    def __init__(self, values: list, n: int, *, f32: bool) -> None:
        """Make the C structure types for the float type."""
        self.real = ctypes.c_float if f32 else ctypes.c_double
        real = self.real

        class Cx(ctypes.Structure):
            _fields_ = [("re", real), ("im", real)]

        class Ly(ctypes.Structure):
            _fields_ = [("re", real), ("im", real), ("th", real)]

        class Det(ctypes.Structure):
            _fields_ = [("code", ctypes.c_int32), ("set", ctypes.c_uint32),
                        ("e", ctypes.c_uint64), ("f", ctypes.c_uint64),
                        ("i", ctypes.c_uint64), ("ev", ctypes.c_double),
                        ("fv", ctypes.c_double), ("field", ctypes.c_char * 32),
                        ("reason", ctypes.c_char * 128)]

        self.cx, self.ly, self.det = Cx, Ly, Det
        self.it = iter(values)
        self.n = n
        self.args: list = []
        self.types: list = []
        self.keep: list = []
        self.out = None

    def pointer(self, obj: ctypes.Structure | ctypes.Array) -> None:
        """Add a pointer to the object, and keep the object alive."""
        self.keep.append(obj)
        self.types.append(ctypes.c_void_p)
        self.args.append(ctypes.addressof(obj))

    def add(self, p: Param) -> None:
        """Add the argument of one parameter."""
        kind = p.kind
        if kind in ("i", "s", "len"):
            self._scalar(p)
        elif kind in ("c", "l"):
            self._struct(p)
        elif kind == "v":
            self.pointer((self.real * p.count)(*[next(self.it) for _ in range(p.count)]))
        elif kind == "out":
            self.out = (self.real * p.size)()
            self.pointer(self.out)
        elif kind != "S":
            self.pointer(self.det())

    def _scalar(self, p: Param) -> None:
        """Add a scalar argument."""
        if p.kind == "i":
            ints = {"size_t": ctypes.c_size_t, "uint32_t": ctypes.c_uint32}
            self.types.append(ints.get(p.ctype, ctypes.c_int32))
            self.args.append(int(next(self.it)))
        elif p.kind == "s":
            self.types.append(self.real)
            self.args.append(next(self.it))
        else:
            self.types.append(ctypes.c_size_t)
            self.args.append(self.n)

    def _struct(self, p: Param) -> None:
        """Add a complex number or a layer array."""
        it = self.it
        if p.kind == "c":
            self.pointer(self.cx(next(it), next(it)))
            return
        count = 1 if p.name in ("film", "layer", "slab") else self.n
        arr = (self.ly * count)()
        for q in range(count):
            arr[q] = self.ly(next(it), next(it), next(it))
        self.pointer(arr)

    def spectrum(self) -> None:
        """Replace the arguments with the four arrays of a spectrum call."""
        n, real = self.n, self.real
        arrays = [(real * n)(*[next(self.it) for _ in range(n)]) for _ in range(4)]
        self.keep.append(arrays)
        self.args = [ctypes.addressof(arr) for arr in arrays]
        self.out = (real * 1)()
        det = self.det()
        self.args += [n, ctypes.addressof(self.out), ctypes.addressof(det)]
        self.types = [ctypes.c_void_p] * 4 + [ctypes.c_size_t, ctypes.c_void_p,
                                              ctypes.c_void_p]


def c_call(lib: ctypes.CDLL, name: str, params: list, values: list, *, f32: bool) -> tuple:
    """Call the C library and return (status, out list)."""
    fn = getattr(lib, name)
    fn.restype = ctypes.c_int32
    fixed, per = numbers(params)
    n = (len(values) - fixed) // per if per else 0
    call = _CallBuilder(values, n, f32=f32)
    for p in params:
        call.add(p)
    if any(p.kind == "S" for p in params):
        call.spectrum()
    fn.argtypes = call.types
    status = fn(*call.args)
    return status, list(call.out) if call.out is not None else []


def read_tsv(path: Path) -> list:
    """Return the rows of a fixture file without comments and header."""
    rows = []
    for line in path.read_text().splitlines():
        if line.startswith(("#", "function\t")):
            continue
        rows.append(line.split("\t"))
    return rows


def count_of(params: list, values: list) -> int:
    """Return the element count of the variable array."""
    fixed, per = numbers(params)
    return (len(values) - fixed) // per if per else 0


def case_rows(funcs: list, lib: ctypes.CDLL) -> list:
    """Return the case rows: fixture rows first, then rows with the C result."""
    by_name = {f[0]: f for f in funcs}
    rows, seen = [], set()
    for f32, tsv in ((False, "values.tsv"), (True, "values_f32.tsv")):
        for function, variant, args, error, o, _od, scale, k, _x in read_tsv(
                ROOT / "tests/fixtures" / tsv):
            name = "rm_thinfilm_" + function + ("_f32" if f32 else "")
            _n, _f, params = by_name[name]
            values = [float(v) for v in args.split(";")] if args not in ("", "-") else []
            parts = variant.split(".")
            if any(p.name == "polarization" for p in params):
                pol = {"s": 0.0, "p": 1.0}[parts[0]]
                values = [pol, *values]
                part = parts[1] if len(parts) > 1 else "-"
            else:
                part = parts[0]
            if error == "-":
                kind, oval, sc, kk = 0, float(o), float(scale), float(k)
            else:
                kind, oval, sc, kk = (2 if error == "NoValue" else 1), 0.0, 0.0, 0.0
            rows.append(("F32" if f32 else "F64", name, COMP[part], kind, oval, sc, kk, values,
                         count_of(params, values)))
            seen.add(name)
    for name, f32, params in funcs:
        if name in seen:
            continue
        values = default_values(params)
        status, out = c_call(lib, name, params, values, f32=f32)
        kind = status % 256
        rows.append(("F32" if f32 else "F64", name, 0, kind, out[0] if out and kind == 0 else 0.0,
                     0.0, 0.0, values, count_of(params, values)))
    return rows


def write_cases(rows: list, path: str) -> int:
    """Write the case file and return the longest token count."""
    longest = 0
    with Path(path).open("w") as out:
        for prec, name, comp, kind, o, sc, k, values, count in rows:
            f32 = prec == "F32"
            o_bits = bits(o, f32=False)
            toks = [prec, name, str(comp), str(kind), o_bits, bits(sc, f32=False),
                    bits(k, f32=False), str(count), str(len(values)),
                    *[bits(v, f32=f32) for v in values]]
            longest = max(longest, len(toks))
            out.write(" ".join(toks) + "\n")
    return longest


_HEAD = (
    "      * Generated by cobol/tools/gen_replay.py from capi/include/ricemath_thinfilm.h.",
    "      * Replays the fixture rows and the C results; do not edit by hand.",
    "       IDENTIFICATION DIVISION.",
    "       PROGRAM-ID. REPLAY.",
    "       ENVIRONMENT DIVISION.",
    "       INPUT-OUTPUT SECTION.",
    "       FILE-CONTROL.",
    "           SELECT CASES ASSIGN TO CASES-NAME",
    "               ORGANIZATION IS LINE SEQUENTIAL.",
    "       DATA DIVISION.",
    "       FILE SECTION.",
    "       FD CASES.",
)


_STORAGE_FIXED = (
    "       WORKING-STORAGE SECTION.",
    "       01 CASES-NAME PIC X(256).",
    "       COPY RMTHIN-DETAIL.",
    "       COPY RMTHIN-CONSTANTS.",
    "       01 PTR BINARY-LONG.",
    "       01 TOK PIC X(64).",
    "       01 PREC PIC X(3).",
    "       01 FNAME PIC X(64).",
    "       01 COMP-IX BINARY-LONG.",
    "       01 EXP-KIND BINARY-LONG.",
    "       01 N BINARY-LONG.",
    "       01 NV BINARY-LONG.",
    "       01 P BINARY-LONG.",
    "       01 Q BINARY-LONG.",
    "       01 RC BINARY-LONG.",
    "       01 KIND BINARY-LONG.",
    "       01 TOTAL BINARY-LONG VALUE 0.",
    "       01 FAILS BINARY-LONG VALUE 0.",
    "       01 HEX-LO BINARY-LONG UNSIGNED.",
    "       01 HEX-HI BINARY-LONG UNSIGNED.",
    "       01 DEC-AREA.",
    "           05 DEC-LO BINARY-LONG UNSIGNED.",
    "           05 DEC-HI BINARY-LONG UNSIGNED.",
    "       01 DEC-D REDEFINES DEC-AREA COMP-2.",
    "       01 DEC-F REDEFINES DEC-AREA COMP-1.",
    "       01 DIGIT-IX BINARY-LONG.",
    "       01 ACC BINARY-DOUBLE UNSIGNED.",
    "       01 O-D COMP-2.",
    "       01 SC-D COMP-2.",
    "       01 K-D COMP-2.",
    "       01 DIFF COMP-2.",
    "       01 LIM COMP-2.",
    "       01 EPS COMP-2.",
    "       01 GOOD PIC X.",
    "       01 EOF-FLAG PIC X VALUE 'N'.",
    "       01 NP USAGE POINTER VALUE NULL.",
    "       01 NOT-A-NUMBER COMP-2.",
)


_MAIN_PARAS = (
    "       LINKAGE SECTION.",
    "       01 TEXT-VIEW PIC X(16).",
    "       PROCEDURE DIVISION.",
    "       MAIN-PARA.",
    "           ACCEPT CASES-NAME FROM COMMAND-LINE",
    "           OPEN INPUT CASES",
    "           PERFORM UNTIL EOF-FLAG = 'Y'",
    "               READ CASES AT END MOVE 'Y' TO EOF-FLAG",
    "                   NOT AT END PERFORM ONE-CASE",
    "               END-READ",
    "           END-PERFORM",
    "           CLOSE CASES",
    "           PERFORM STATUS-CHECKS",
    "           DISPLAY 'replayed ' TOTAL ' rows, ' FAILS ' failures'",
    "           IF FAILS > 0 MOVE 1 TO RETURN-CODE END-IF",
    "           STOP RUN.",
    "       NEXT-TOKEN.",
    "           MOVE SPACES TO TOK",
    "           UNSTRING CASE-LINE DELIMITED BY SPACE INTO TOK",
    "               WITH POINTER PTR.",
    "       DECODE-HEX.",
    "           MOVE 0 TO HEX-HI HEX-LO",
    "           PERFORM VARYING DIGIT-IX FROM 1 BY 1 UNTIL DIGIT-IX > 16",
    "               IF TOK(DIGIT-IX:1) <= '9'",
    "                   COMPUTE ACC = FUNCTION ORD(TOK(DIGIT-IX:1)) - 49",
    "               ELSE",
    "                   COMPUTE ACC = FUNCTION ORD(TOK(DIGIT-IX:1)) - 88",
    "               END-IF",
    "               IF DIGIT-IX <= 8",
    "                   COMPUTE HEX-HI = HEX-HI * 16 + ACC",
    "               ELSE",
    "                   COMPUTE HEX-LO = HEX-LO * 16 + ACC",
    "               END-IF",
    "           END-PERFORM",
    "           MOVE HEX-LO TO DEC-LO",
    "           MOVE HEX-HI TO DEC-HI.",
    "       ONE-CASE.",
    "           MOVE 1 TO PTR",
    "           PERFORM NEXT-TOKEN MOVE TOK TO PREC",
    "           PERFORM NEXT-TOKEN MOVE TOK TO FNAME",
    "           PERFORM NEXT-TOKEN COMPUTE COMP-IX = FUNCTION NUMVAL(TOK)",
    "           PERFORM NEXT-TOKEN COMPUTE EXP-KIND = FUNCTION NUMVAL(TOK)",
    "           PERFORM NEXT-TOKEN PERFORM DECODE-HEX MOVE DEC-D TO O-D",
    "           PERFORM NEXT-TOKEN PERFORM DECODE-HEX MOVE DEC-D TO SC-D",
    "           PERFORM NEXT-TOKEN PERFORM DECODE-HEX MOVE DEC-D TO K-D",
    "           PERFORM NEXT-TOKEN COMPUTE N = FUNCTION NUMVAL(TOK)",
    "           PERFORM NEXT-TOKEN COMPUTE NV = FUNCTION NUMVAL(TOK)",
    "           PERFORM VARYING Q FROM 1 BY 1 UNTIL Q > NV",
    "               PERFORM NEXT-TOKEN PERFORM DECODE-HEX",
    "               IF PREC = 'F64' MOVE DEC-D TO WD(Q)",
    "               ELSE MOVE DEC-F TO WF(Q) END-IF",
    "           END-PERFORM",
    "           ADD 1 TO TOTAL",
    "           MOVE 'N' TO GOOD",
    "           EVALUATE FNAME",
)


_CHECK_TAIL = (
    "           END-EVALUATE",
    "           PERFORM CHECK-RESULT.",
    "       CHECK-RESULT.",
    "           COMPUTE KIND = FUNCTION MOD(RC, 256)",
    "           IF EXP-KIND NOT = 0",
    "               IF KIND = EXP-KIND MOVE 'Y' TO GOOD END-IF",
    "           ELSE IF RC = 0",
    "               IF PREC = 'F64'",
    "                   COMPUTE DIFF = FUNCTION ABS(OUTD(COMP-IX + 1) - O-D)",
    "                   MOVE 2.220446049250313E-16 TO EPS",
    "               ELSE",
    "                   COMPUTE DIFF = FUNCTION ABS(OUTF(COMP-IX + 1) - O-D)",
    "                   MOVE 1.1920928955078125E-07 TO EPS",
    "               END-IF",
    "               COMPUTE LIM = K-D * EPS * SC-D",
    "               IF DIFF <= LIM MOVE 'Y' TO GOOD END-IF",
    "               END-IF",
    "           END-IF",
    "           IF GOOD NOT = 'Y'",
    "               ADD 1 TO FAILS",
    "               IF FAILS <= 10",
    "                   DISPLAY 'FAIL ' PREC ' ' FNAME ' status ' RC",
    "               END-IF",
    "           END-IF.",
)


_STATUS_CHECKS = (
    "       STATUS-CHECKS.",
    "           MOVE 1.0 TO SD(1) MOVE 1.5 TO SD(2)",
    "           CALL 'rm_thinfilm_brewster_angle' USING BY VALUE SD(1)",
    "               BY VALUE SD(2) BY VALUE NP BY REFERENCE DETAIL",
    "               RETURNING RC",
    "           COMPUTE KIND = FUNCTION MOD(RC, 256)",
    "           IF KIND NOT = RM-NULL-POINTER",
    "               DISPLAY 'FAIL null output gives status ' RC",
    "               ADD 1 TO FAILS",
    "           END-IF",
    "           MOVE 2.0 TO SD(1) MOVE 1.0 TO SD(2)",
    "           CALL 'rm_thinfilm_critical_angle' USING BY VALUE SD(1)",
    "               BY VALUE SD(2) BY REFERENCE OUTD(1) BY REFERENCE DETAIL",
    "               RETURNING RC",
    "           CALL 'rm_thinfilm_error_kind' USING BY VALUE RC",
    "               RETURNING KIND",
    "           IF RC = 0 OR KIND = 0",
    "               DISPLAY 'FAIL rejected input gives status ' RC",
    "               ADD 1 TO FAILS",
    "           END-IF",
    "           CALL 'rm_thinfilm_version' RETURNING NP",
    "           IF NP = NULL",
    "               DISPLAY 'FAIL version is null'",
    "               ADD 1 TO FAILS",
    "           END-IF.",
)


def _storage(longest: int) -> list[str]:
    """Return the working-storage lines that depend on the longest case row."""
    lines: list[str] = []
    for s, t in (("D", "COMP-2"), ("F", "COMP-1")):
        lines += [
            f"       01 W{s}TAB.",
            f"           05 W{s} {t} OCCURS {longest + 1}.",
            f"       01 AI{s} BINARY-LONG OCCURS 4.",
            f"       01 AU{s} BINARY-LONG UNSIGNED OCCURS 4.",
            f"       01 AZ{s} BINARY-DOUBLE UNSIGNED OCCURS 4.",
            f"       01 S{s} {t} OCCURS 12.",
            f"       01 CX{s} OCCURS 4.",
            f"           05 CX{s}-RE {t}.",
            f"           05 CX{s}-IM {t}.",
            f"       01 LY{s} OCCURS 64.",
            f"           05 LY{s}-RE {t}.",
            f"           05 LY{s}-IM {t}.",
            f"           05 LY{s}-TH {t}.",
            f"       01 V3{s} OCCURS 4.",
            f"           05 V3{s}-E {t} OCCURS 3.",
            f"       01 SP{s} {t} OCCURS {longest + 1}.",
            f"       01 XW{s} {t} OCCURS {longest + 1}.",
            f"       01 YW{s} {t} OCCURS {longest + 1}.",
            f"       01 ZW{s} {t} OCCURS {longest + 1}.",
            f"       01 OUT{s} {t} OCCURS 4.",
        ]
    return lines


def program(funcs: list, longest: int, line_len: int) -> str:
    """Return the text of the COBOL replay program."""
    lines = [*_HEAD, f"       01 CASE-LINE PIC X({line_len}).", *_STORAGE_FIXED]
    lines += _storage(longest)
    lines += _MAIN_PARAS
    lines += [f"               WHEN '{name}' PERFORM {para(name)}" for name, _f32, _params in funcs]
    lines += _CHECK_TAIL
    for name, f32, params in funcs:
        emit_function(lines.append, name, params, f32=f32)
    lines += _STATUS_CHECKS
    return "\n".join(lines) + "\n"


def para(name: str) -> str:
    """Return the COBOL paragraph name of the function."""
    return "F-" + name[len("rm_thinfilm_"):].upper().replace("_", "-")


def _emit_layers(w: Callable, p: Param, s: str, call: list) -> None:
    """Write the lines that load a layer parameter."""
    count = "1" if p.name in ("film", "layer", "slab") else "N"
    w(f"           PERFORM VARYING Q FROM 1 BY 1 UNTIL Q > {count}")
    for part in ("RE", "IM", "TH"):
        w(f"               MOVE W{s}(P) TO LY{s}-{part}(Q) ADD 1 TO P")
    w("           END-PERFORM")
    call.append(f"BY REFERENCE LY{s}(1)")


def _emit_param(w: Callable, p: Param, s: str, counters: dict, call: list) -> None:
    """Write the lines that load one parameter and add its call argument."""
    if p.kind == "i":
        key = {"int32_t": "AI", "uint32_t": "AU"}.get(p.ctype, "AZ")
        counters[key] += 1
        v = f"{key}{s}({counters[key]})"
        w(f"           COMPUTE {v} = W{s}(P) ADD 1 TO P")
        call.append(f"BY VALUE {v}")
    elif p.kind == "s":
        counters["S"] += 1
        v = f"S{s}({counters['S']})"
        w(f"           MOVE W{s}(P) TO {v} ADD 1 TO P")
        call.append(f"BY VALUE {v}")
    elif p.kind == "c":
        counters["CX"] += 1
        v = f"CX{s}({counters['CX']})"
        w(f"           MOVE W{s}(P) TO CX{s}-RE({counters['CX']}) ADD 1 TO P")
        w(f"           MOVE W{s}(P) TO CX{s}-IM({counters['CX']}) ADD 1 TO P")
        call.append(f"BY REFERENCE {v}")
    elif p.kind == "l":
        _emit_layers(w, p, s, call)
    elif p.kind == "len":
        w(f"           COMPUTE AZ{s}(4) = N")
        call.append(f"BY VALUE AZ{s}(4)")
    elif p.kind == "v":
        counters["V3"] += 1
        for e in range(1, p.count + 1):
            w(f"           MOVE W{s}(P) TO V3{s}-E({counters['V3']}, {e}) ADD 1 TO P")
        call.append(f"BY REFERENCE V3{s}({counters['V3']})")
    elif p.kind == "out":
        call.append(f"BY REFERENCE OUT{s}(1)")
    elif p.kind == "detail":
        call.append("BY REFERENCE DETAIL")


def _emit_spectrum(w: Callable, s: str) -> list:
    """Write the lines that load the four spectrum arrays and return the call arguments."""
    for t in ("SP", "XW", "YW", "ZW"):
        w("           PERFORM VARYING Q FROM 1 BY 1 UNTIL Q > N")
        w(f"               MOVE W{s}(P) TO {t}{s}(Q) ADD 1 TO P")
        w("           END-PERFORM")
    w(f"           COMPUTE AZ{s}(4) = N")
    return [f"BY REFERENCE {t}{s}(1)" for t in ("SP", "XW", "YW", "ZW")] + [
        f"BY VALUE AZ{s}(4)", f"BY REFERENCE OUT{s}(1)", "BY REFERENCE DETAIL"]


def emit_function(w: Callable, name: str, params: list, *, f32: bool) -> None:
    """Write the COBOL paragraph that loads the wire values and calls one function."""
    s = "F" if f32 else "D"
    w(f"       {para(name)}.")
    w("           MOVE 1 TO P")
    counters = {"AI": 0, "AZ": 0, "AU": 0, "S": 0, "CX": 0, "V3": 0}
    call: list = []
    for p in params:
        _emit_param(w, p, s, counters, call)
    if any(p.kind == "S" for p in params):
        call = _emit_spectrum(w, s)
    w(f"           CALL '{name}' USING")
    for c in call:
        w(f"               {c}")
    w("               RETURNING RC.")


def main() -> None:
    """Write the case file and the program."""
    lib_path, cases_out, program_out = sys.argv[1:4]
    header = (ROOT / "capi/include/ricemath_thinfilm.h").read_text()
    funcs = parse(header)
    lib = ctypes.CDLL(lib_path)
    rows = case_rows(funcs, lib)
    longest = write_cases(rows, cases_out)
    Path(program_out).write_text(program(funcs, longest, 17 * (longest + 8) + 200))
    print(f"{len(rows)} rows, {len(funcs)} functions")


if __name__ == "__main__":
    main()
