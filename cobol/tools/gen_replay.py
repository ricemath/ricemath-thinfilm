"""Write the COBOL replay program and its case file.

Usage: python3 -I cobol/tools/gen_replay.py LIBRARY CASES_OUT PROGRAM_OUT

The program is written from capi/include/ricemath_thinfilm.h. The case file has one row per
fixture row of tests/fixtures (the oracle value is the expected result) and, for each function
that has no fixture row, one row whose expected result is the result of the C library itself
(read through ctypes). Every number is written as the bits of the C type, in hexadecimal,
so that COBOL reads exactly the value that the fixture holds.
"""
import ctypes
import re
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
SKIP = {"rm_thinfilm_error_kind", "rm_thinfilm_error_kind_name", "rm_thinfilm_version"}
COMP = {"re": 0, "im": 1, "psi": 0, "delta": 1, "x": 0, "y": 1, "z": 2, "l": 0, "a": 1, "b": 2,
        "-": 0}
DEFAULTS = {"polarization": 0, "wavelength": 550.0, "wavelength_1": 500.0, "wavelength_2": 600.0,
            "thickness": 100.0, "angle": 0.4, "psi": 0.5, "delta": 1.5, "tangential_index": 0.3,
            "pairs": 4, "layer": 0, "depth": 20.0, "order": 2.0, "roughness": 2.0,
            "ambient": 1.0, "incident": 1.5, "transmitted": 1.0, "index": 1.5, "high": 2.3,
            "low": 1.4, "substrate": 1.52, "exit": 1.0, "film": 1.38, "film_index": 1.38,
            "outer": 1.38, "inner": 2.1, "front_reflectance": 0.04, "front_transmittance": 0.9,
            "front_reflectance_back": 0.05, "front_transmittance_back": 0.9,
            "back_reflectance": 0.04, "back_transmittance": 0.9, "internal": 0.8}
VEC = {"xyz": [30.0, 40.0, 50.0], "white": [95.0, 100.0, 108.0], "lab": [50.0, 10.0, -20.0],
       "lab1": [50.0, 10.0, -20.0], "lab2": [52.0, 12.0, -18.0]}


class Param:
    def __init__(self, text, f32):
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


def parse(header):
    funcs = []
    for m in re.finditer(r"^(?:int32_t|const char \*) (rm_thinfilm_\w+)\((.*)\);$", header, re.M):
        name = m.group(1)
        if name in SKIP:
            continue
        f32 = name.endswith("_f32")
        params = [Param(p, f32) for p in m.group(2).split(", ")]
        funcs.append((name, f32, params))
    return funcs


def wire_layout(params):
    """Return the kinds of the wire values: the count first when a variable array exists."""
    variable = any(p.kind in ("S",) or (p.kind == "l" and p.name not in ("film", "layer", "slab"))
                   for p in params)
    return variable


def numbers(params):
    """Number of fixed wire values and the size of one variable element."""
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


def bits(value, f32):
    if f32:
        return "00000000%08x" % struct.unpack("<I", struct.pack("<f", value))[0]
    return "%016x" % struct.unpack("<Q", struct.pack("<d", value))[0]


def build_wire(params, values):
    """Order the plain values (polarization first, then fixture arguments) as the wire."""
    fixed, per = numbers(params)
    pols = [p for p in params if p.name == "polarization"]
    n = (len(values) - fixed) // per if per else 0
    if per and len(values) != fixed + per * n:
        raise ValueError("argument count")
    return n, values


def default_values(params, n=3):
    values = []
    for p in params:
        if p.kind in ("i", "s"):
            values.append(float(DEFAULTS[p.name]))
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


def c_call(lib, name, f32, params, values):
    """Call the C library and return (status, out list)."""
    fn = getattr(lib, name)
    real = ctypes.c_float if f32 else ctypes.c_double

    class Cx(ctypes.Structure):
        _fields_ = [("re", real), ("im", real)]

    class Ly(ctypes.Structure):
        _fields_ = [("re", real), ("im", real), ("th", real)]

    class Det(ctypes.Structure):
        _fields_ = [("code", ctypes.c_int32), ("set", ctypes.c_uint32), ("e", ctypes.c_uint64),
                    ("f", ctypes.c_uint64), ("i", ctypes.c_uint64), ("ev", ctypes.c_double),
                    ("fv", ctypes.c_double), ("field", ctypes.c_char * 32),
                    ("reason", ctypes.c_char * 128)]

    fn.restype = ctypes.c_int32
    it = iter(values)
    args, types, keep = [], [], []
    n = None
    fixed, per = numbers(params)
    n = (len(values) - fixed) // per if per else 0
    out = None
    for p in params:
        if p.kind == "i":
            v = int(next(it))
            t = ctypes.c_size_t if p.ctype == "size_t" else (
                ctypes.c_uint32 if p.ctype == "uint32_t" else ctypes.c_int32)
            types.append(t)
            args.append(v)
        elif p.kind == "s":
            types.append(real)
            args.append(next(it))
        elif p.kind == "c":
            c = Cx(next(it), next(it))
            keep.append(c)
            types.append(ctypes.c_void_p)
            args.append(ctypes.addressof(c))
        elif p.kind == "l":
            count = 1 if p.name in ("film", "layer", "slab") else n
            arr = (Ly * count)()
            for q in range(count):
                arr[q] = Ly(next(it), next(it), next(it))
            keep.append(arr)
            types.append(ctypes.c_void_p)
            args.append(ctypes.addressof(arr))
        elif p.kind == "len":
            types.append(ctypes.c_size_t)
            args.append(n)
        elif p.kind == "v":
            arr = (real * p.count)(*[next(it) for _ in range(p.count)])
            keep.append(arr)
            types.append(ctypes.c_void_p)
            args.append(ctypes.addressof(arr))
        elif p.kind == "S":
            pass
        elif p.kind == "out":
            out = (real * p.size)()
            types.append(ctypes.c_void_p)
            args.append(ctypes.addressof(out))
        else:
            det = Det()
            types.append(ctypes.c_void_p)
            args.append(ctypes.addressof(det))
    if any(p.kind == "S" for p in params):
        arrays = [(real * n)(*[next(it) for _ in range(n)]) for _ in range(4)]
        keep.append(arrays)
        types = []
        args = []
        for arr in arrays:
            types.append(ctypes.c_void_p)
            args.append(ctypes.addressof(arr))
        types += [ctypes.c_size_t, ctypes.c_void_p, ctypes.c_void_p]
        out = (real * 1)()
        det = Det()
        args += [n, ctypes.addressof(out), ctypes.addressof(det)]
        types = [ctypes.c_void_p] * 4 + types[4:]
    fn.argtypes = types
    status = fn(*args)
    return status, list(out) if out is not None else []


def read_tsv(path):
    rows = []
    for line in path.read_text().splitlines():
        if line.startswith("#") or line.startswith("function\t"):
            continue
        rows.append(line.split("\t"))
    return rows


def count_of(params, values):
    fixed, per = numbers(params)
    return (len(values) - fixed) // per if per else 0


def case_rows(funcs, lib):
    by_name = {f[0]: f for f in funcs}
    rows, seen = [], set()
    for f32, tsv in ((False, "values.tsv"), (True, "values_f32.tsv")):
        eps_scale = None
        for function, variant, args, error, o, _od, scale, k, _x in read_tsv(
                ROOT / "tests/fixtures" / tsv):
            name = "rm_thinfilm_" + function + ("_f32" if f32 else "")
            _n, f, params = by_name[name]
            values = [float(v) for v in args.split(";")] if args not in ("", "-") else []
            parts = variant.split(".")
            if any(p.name == "polarization" for p in params):
                pol = {"s": 0.0, "p": 1.0}[parts[0]]
                values = [pol] + values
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
        status, out = c_call(lib, name, f32, params, values)
        kind = status % 256
        rows.append(("F32" if f32 else "F64", name, 0, kind, out[0] if out and kind == 0 else 0.0,
                     0.0, 0.0, values, count_of(params, values)))
    return rows


def write_cases(rows, path):
    longest = 0
    with open(path, "w") as out:
        for prec, name, comp, kind, o, sc, k, values, count in rows:
            f32 = prec == "F32"
            cap = ctypes.c_float
            if f32 and kind == 0:
                o_bits = bits(o, False)
            else:
                o_bits = bits(o, False)
            toks = [prec, name, str(comp), str(kind), o_bits, bits(sc, False), bits(k, False),
                    str(count), str(len(values))] + [bits(v, f32) for v in values]
            longest = max(longest, len(toks))
            out.write(" ".join(toks) + "\n")
    return longest


def program(funcs, longest, line_len):
    L = []
    w = L.append
    w("      * Generated by cobol/tools/gen_replay.py from capi/include/ricemath_thinfilm.h.")
    w("      * Replays the fixture rows and the C results; do not edit by hand.")
    w("       IDENTIFICATION DIVISION.")
    w("       PROGRAM-ID. REPLAY.")
    w("       ENVIRONMENT DIVISION.")
    w("       INPUT-OUTPUT SECTION.")
    w("       FILE-CONTROL.")
    w("           SELECT CASES ASSIGN TO CASES-NAME")
    w("               ORGANIZATION IS LINE SEQUENTIAL.")
    w("       DATA DIVISION.")
    w("       FILE SECTION.")
    w("       FD CASES.")
    w(f"       01 CASE-LINE PIC X({line_len}).")
    w("       WORKING-STORAGE SECTION.")
    w("       01 CASES-NAME PIC X(256).")
    w("       COPY RMTHIN-DETAIL.")
    w("       COPY RMTHIN-CONSTANTS.")
    w("       01 PTR BINARY-LONG.")
    w("       01 TOK PIC X(64).")
    w("       01 PREC PIC X(3).")
    w("       01 FNAME PIC X(64).")
    w("       01 COMP-IX BINARY-LONG.")
    w("       01 EXP-KIND BINARY-LONG.")
    w("       01 N BINARY-LONG.")
    w("       01 NV BINARY-LONG.")
    w("       01 P BINARY-LONG.")
    w("       01 Q BINARY-LONG.")
    w("       01 RC BINARY-LONG.")
    w("       01 KIND BINARY-LONG.")
    w("       01 TOTAL BINARY-LONG VALUE 0.")
    w("       01 FAILS BINARY-LONG VALUE 0.")
    w("       01 HEX-LO BINARY-LONG UNSIGNED.")
    w("       01 HEX-HI BINARY-LONG UNSIGNED.")
    w("       01 DEC-AREA.")
    w("           05 DEC-LO BINARY-LONG UNSIGNED.")
    w("           05 DEC-HI BINARY-LONG UNSIGNED.")
    w("       01 DEC-D REDEFINES DEC-AREA COMP-2.")
    w("       01 DEC-F REDEFINES DEC-AREA COMP-1.")
    w("       01 DIGIT-IX BINARY-LONG.")
    w("       01 ACC BINARY-DOUBLE UNSIGNED.")
    w("       01 O-D COMP-2.")
    w("       01 SC-D COMP-2.")
    w("       01 K-D COMP-2.")
    w("       01 DIFF COMP-2.")
    w("       01 LIM COMP-2.")
    w("       01 EPS COMP-2.")
    w("       01 GOOD PIC X.")
    w("       01 EOF-FLAG PIC X VALUE 'N'.")
    w("       01 NP USAGE POINTER VALUE NULL.")
    w("       01 NOT-A-NUMBER COMP-2.")
    for s, t in (("D", "COMP-2"), ("F", "COMP-1")):
        w(f"       01 W{s}TAB.")
        w(f"           05 W{s} {t} OCCURS {longest + 1}.")
        w(f"       01 AI{s} BINARY-LONG OCCURS 4.")
        w(f"       01 AU{s} BINARY-LONG UNSIGNED OCCURS 4.")
        w(f"       01 AZ{s} BINARY-DOUBLE UNSIGNED OCCURS 4.")
        w(f"       01 S{s} {t} OCCURS 12.")
        w(f"       01 CX{s} OCCURS 4.")
        w(f"           05 CX{s}-RE {t}.")
        w(f"           05 CX{s}-IM {t}.")
        w(f"       01 LY{s} OCCURS 64.")
        w(f"           05 LY{s}-RE {t}.")
        w(f"           05 LY{s}-IM {t}.")
        w(f"           05 LY{s}-TH {t}.")
        w(f"       01 V3{s} OCCURS 4.")
        w(f"           05 V3{s}-E {t} OCCURS 3.")
        w(f"       01 SP{s} {t} OCCURS {longest + 1}.")
        w(f"       01 XW{s} {t} OCCURS {longest + 1}.")
        w(f"       01 YW{s} {t} OCCURS {longest + 1}.")
        w(f"       01 ZW{s} {t} OCCURS {longest + 1}.")
        w(f"       01 OUT{s} {t} OCCURS 4.")
    w("       LINKAGE SECTION.")
    w("       01 TEXT-VIEW PIC X(16).")
    w("       PROCEDURE DIVISION.")
    w("       MAIN-PARA.")
    w("           ACCEPT CASES-NAME FROM COMMAND-LINE")
    w("           OPEN INPUT CASES")
    w("           PERFORM UNTIL EOF-FLAG = 'Y'")
    w("               READ CASES AT END MOVE 'Y' TO EOF-FLAG")
    w("                   NOT AT END PERFORM ONE-CASE")
    w("               END-READ")
    w("           END-PERFORM")
    w("           CLOSE CASES")
    w("           PERFORM STATUS-CHECKS")
    w("           DISPLAY 'replayed ' TOTAL ' rows, ' FAILS ' failures'")
    w("           IF FAILS > 0 MOVE 1 TO RETURN-CODE END-IF")
    w("           STOP RUN.")
    w("       NEXT-TOKEN.")
    w("           MOVE SPACES TO TOK")
    w("           UNSTRING CASE-LINE DELIMITED BY SPACE INTO TOK")
    w("               WITH POINTER PTR.")
    w("       DECODE-HEX.")
    w("           MOVE 0 TO HEX-HI HEX-LO")
    w("           PERFORM VARYING DIGIT-IX FROM 1 BY 1 UNTIL DIGIT-IX > 16")
    w("               IF TOK(DIGIT-IX:1) <= '9'")
    w("                   COMPUTE ACC = FUNCTION ORD(TOK(DIGIT-IX:1)) - 49")
    w("               ELSE")
    w("                   COMPUTE ACC = FUNCTION ORD(TOK(DIGIT-IX:1)) - 88")
    w("               END-IF")
    w("               IF DIGIT-IX <= 8")
    w("                   COMPUTE HEX-HI = HEX-HI * 16 + ACC")
    w("               ELSE")
    w("                   COMPUTE HEX-LO = HEX-LO * 16 + ACC")
    w("               END-IF")
    w("           END-PERFORM")
    w("           MOVE HEX-LO TO DEC-LO")
    w("           MOVE HEX-HI TO DEC-HI.")
    w("       ONE-CASE.")
    w("           MOVE 1 TO PTR")
    w("           PERFORM NEXT-TOKEN MOVE TOK TO PREC")
    w("           PERFORM NEXT-TOKEN MOVE TOK TO FNAME")
    w("           PERFORM NEXT-TOKEN COMPUTE COMP-IX = FUNCTION NUMVAL(TOK)")
    w("           PERFORM NEXT-TOKEN COMPUTE EXP-KIND = FUNCTION NUMVAL(TOK)")
    w("           PERFORM NEXT-TOKEN PERFORM DECODE-HEX MOVE DEC-D TO O-D")
    w("           PERFORM NEXT-TOKEN PERFORM DECODE-HEX MOVE DEC-D TO SC-D")
    w("           PERFORM NEXT-TOKEN PERFORM DECODE-HEX MOVE DEC-D TO K-D")
    w("           PERFORM NEXT-TOKEN COMPUTE N = FUNCTION NUMVAL(TOK)")
    w("           PERFORM NEXT-TOKEN COMPUTE NV = FUNCTION NUMVAL(TOK)")
    w("           PERFORM VARYING Q FROM 1 BY 1 UNTIL Q > NV")
    w("               PERFORM NEXT-TOKEN PERFORM DECODE-HEX")
    w("               IF PREC = 'F64' MOVE DEC-D TO WD(Q)")
    w("               ELSE MOVE DEC-F TO WF(Q) END-IF")
    w("           END-PERFORM")
    w("           ADD 1 TO TOTAL")
    w("           MOVE 'N' TO GOOD")
    w("           EVALUATE FNAME")
    for name, f32, params in funcs:
        w(f"               WHEN '{name}' PERFORM {para(name)}")
    w("           END-EVALUATE")
    w("           PERFORM CHECK-RESULT.")
    w("       CHECK-RESULT.")
    w("           COMPUTE KIND = FUNCTION MOD(RC, 256)")
    w("           IF EXP-KIND NOT = 0")
    w("               IF KIND = EXP-KIND MOVE 'Y' TO GOOD END-IF")
    w("           ELSE IF RC = 0")
    w("               IF PREC = 'F64'")
    w("                   COMPUTE DIFF = FUNCTION ABS(OUTD(COMP-IX + 1) - O-D)")
    w("                   MOVE 2.220446049250313E-16 TO EPS")
    w("               ELSE")
    w("                   COMPUTE DIFF = FUNCTION ABS(OUTF(COMP-IX + 1) - O-D)")
    w("                   MOVE 1.1920928955078125E-07 TO EPS")
    w("               END-IF")
    w("               COMPUTE LIM = K-D * EPS * SC-D")
    w("               IF DIFF <= LIM MOVE 'Y' TO GOOD END-IF")
    w("               END-IF")
    w("           END-IF")
    w("           IF GOOD NOT = 'Y'")
    w("               ADD 1 TO FAILS")
    w("               IF FAILS <= 10")
    w("                   DISPLAY 'FAIL ' PREC ' ' FNAME ' status ' RC")
    w("               END-IF")
    w("           END-IF.")
    for name, f32, params in funcs:
        emit_function(w, name, f32, params)
    w("       STATUS-CHECKS.")
    w("           MOVE 1.0 TO SD(1) MOVE 1.5 TO SD(2)")
    w("           CALL 'rm_thinfilm_brewster_angle' USING BY VALUE SD(1)")
    w("               BY VALUE SD(2) BY VALUE NP BY REFERENCE DETAIL")
    w("               RETURNING RC")
    w("           COMPUTE KIND = FUNCTION MOD(RC, 256)")
    w("           IF KIND NOT = RM-NULL-POINTER")
    w("               DISPLAY 'FAIL null output gives status ' RC")
    w("               ADD 1 TO FAILS")
    w("           END-IF")
    w("           MOVE 2.0 TO SD(1) MOVE 1.0 TO SD(2)")
    w("           CALL 'rm_thinfilm_critical_angle' USING BY VALUE SD(1)")
    w("               BY VALUE SD(2) BY REFERENCE OUTD(1) BY REFERENCE DETAIL")
    w("               RETURNING RC")
    w("           CALL 'rm_thinfilm_error_kind' USING BY VALUE RC")
    w("               RETURNING KIND")
    w("           IF RC = 0 OR KIND = 0")
    w("               DISPLAY 'FAIL rejected input gives status ' RC")
    w("               ADD 1 TO FAILS")
    w("           END-IF")
    w("           CALL 'rm_thinfilm_version' RETURNING NP")
    w("           IF NP = NULL")
    w("               DISPLAY 'FAIL version is null'")
    w("               ADD 1 TO FAILS")
    w("           END-IF.")
    return "\n".join(L) + "\n"


def para(name):
    return "F-" + name[len("rm_thinfilm_"):].upper().replace("_", "-")


def emit_function(w, name, f32, params):
    s = "F" if f32 else "D"
    w(f"       {para(name)}.")
    w("           MOVE 1 TO P")
    counters = {"AI": 0, "AZ": 0, "AU": 0, "S": 0, "CX": 0, "V3": 0}
    call = []
    pending = []
    has_s = any(p.kind == "S" for p in params)
    for p in params:
        if p.kind == "i":
            if p.ctype == "int32_t":
                key = "AI"
            elif p.ctype == "uint32_t":
                key = "AU"
            else:
                key = "AZ"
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
            if p.name in ("film", "layer", "slab"):
                count = "1"
            else:
                count = "N"
            w(f"           PERFORM VARYING Q FROM 1 BY 1 UNTIL Q > {count}")
            for part in ("RE", "IM", "TH"):
                w(f"               MOVE W{s}(P) TO LY{s}-{part}(Q) ADD 1 TO P")
            w("           END-PERFORM")
            call.append(f"BY REFERENCE LY{s}(1)")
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
    if has_s:
        for t in ("SP", "XW", "YW", "ZW"):
            w("           PERFORM VARYING Q FROM 1 BY 1 UNTIL Q > N")
            w(f"               MOVE W{s}(P) TO {t}{s}(Q) ADD 1 TO P")
            w("           END-PERFORM")
        call = [f"BY REFERENCE {t}{s}(1)" for t in ("SP", "XW", "YW", "ZW")] + [
            f"BY VALUE AZ{s}(4)", f"BY REFERENCE OUT{s}(1)", "BY REFERENCE DETAIL"]
        w(f"           COMPUTE AZ{s}(4) = N")
    w(f"           CALL '{name}' USING")
    for c in call:
        w(f"               {c}")
    w("               RETURNING RC.")


def main():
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
