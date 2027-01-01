"""Generate the Swift wrappers and the page table: python3 -I tools/gen_swift.py [--check]."""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = [
    ROOT / "capi/include/ricemath_thinfilm.h",
    ROOT / "capi/include/ricemath_thinfilm_uncertain.h",
]
SRC = ROOT / "swift/Sources/RiceMathThinfilm"
TESTS = ROOT / "swift/tests/RiceMathThinfilmTests"
PAGE = ROOT / "swift/README.md"
FUNCTIONS_PAGE = ROOT / "docs/pages/functions.md"
NOT_IN = ROOT / "swift/not-in-this-package.tsv"
BEGIN = "<!-- functions:begin (written by tools/gen_swift.py) -->"
END = "<!-- functions:end -->"
BANNER = "// DO NOT EDIT: written by tools/gen_swift.py from the C headers.\n"
HAND = {"error_kind", "error_kind_name", "version", "uncertain_note_text"}
DECL = re.compile(r"(?:int32_t|const char \*)\s*rm_thinfilm_(\w+)\(([^)]*)\)\s*;")
RESERVED = {"internal": "internalValue"}
EXACT_WORDS = ("length", "thickness", "wavelength", "depth", "roughness")
ANGLE_WORDS = ("angle", "psi", "delta", "phase")


@dataclass
class Param:
    """One C parameter."""

    base: str
    name: str
    ptr: bool
    count: int


@dataclass
class Func:
    """One function of the headers with its plain and measured forms."""

    name: str
    plain: list[Param] = field(default_factory=list)
    measured: list[Param] | None = None


def parse_param(text: str) -> Param:
    """Parse one C parameter."""
    found = re.fullmatch(r"(.*?)(\w+)(?:\[(\d+)\])?", text.strip())
    if found is None:
        message = "cannot read the parameter: " + text
        raise ValueError(message)
    ctype = found.group(1)
    base = ctype.replace("const", "").replace("*", "").replace("rm_thinfilm_", "").strip()
    base = base.removesuffix("_f32")
    return Param(base, found.group(2), "*" in ctype, int(found.group(3) or 0))


def read_decls() -> dict[str, list[Param]]:
    """Read the parameters of every C function of the headers."""
    decls: dict[str, list[Param]] = {}
    for header in HEADERS:
        for found in DECL.finditer(header.read_text()):
            args = [a for a in found.group(2).split(",") if a.strip() not in ("", "void")]
            decls[found.group(1)] = [parse_param(a) for a in args]
    return decls


def parse_headers() -> tuple[list[Func], list[str]]:
    """Read the headers. Return the functions and every C function name."""
    decls = read_decls()
    funcs: dict[str, Func] = {}
    for name, params in decls.items():
        if name.endswith(("_ratio", "_i64")) and name.rsplit("_", 1)[0] in decls:
            continue
        if name.endswith(("_f32", "_f32_u", "_propagate", "_propagate_f32")) or name in HAND:
            continue
        if name.endswith("_u"):
            funcs.setdefault(name[:-2], Func(name[:-2])).measured = params
        else:
            funcs.setdefault(name, Func(name)).plain = params
    for func in funcs.values():
        need = [func.name + "_f32"] + ([func.name + "_f32_u"] if func.measured else [])
        missing = [form for form in need if form not in decls]
        if missing:
            message = "missing form " + ", ".join(missing)
            raise ValueError(message)
    for param in funcs["tristimulus"].plain:
        param.count = 3 if param.name == "out" else param.count
    return list(funcs.values()), sorted(decls)


def camel(name: str) -> str:
    """Return the lower camel case form of a snake case name."""
    words = name.split("_")
    return RESERVED.get(name, words[0] + "".join(w.capitalize() for w in words[1:]))


@dataclass
class Kit:
    """The names of one precision."""

    real: str
    s: str
    c: str

    def swift(self, base: str) -> str:
        """Return the Swift type of a base C type."""
        table = {
            "complex": "Complex",
            "layer": "Layer",
            "measured": "Measured",
            "measured_complex": "MeasuredComplex",
            "measured_layer": "MeasuredLayer",
        }
        return table[base] + self.s

    def ctype(self, base: str) -> str:
        """Return the imported C type name."""
        return "rm_thinfilm_" + base + self.c


DOUBLE = Kit("Double", "", "")
SINGLE = Kit("Float", "F32", "_f32")


@dataclass
class Piece:
    """The Swift text of one argument."""

    decl: str = ""
    setup: list[str] = field(default_factory=list)
    call: str = ""


def scalar_piece(param: Param) -> Piece | None:
    """Return the Swift text of a count, code or size parameter, or None."""
    n, base = camel(param.name), param.base
    if base == "int32_t":
        return Piece(f"{n}: Polarization", [], f"{n}.rawValue")
    if base == "uint32_t":
        return Piece(f"{n}: UInt32", [], n)
    if base == "size_t" and param.name.endswith("len"):
        return Piece()
    if base == "size_t":
        return Piece(f"{n}: Int", [], f"size_t(truncatingIfNeeded: {n})")
    return None


def piece(param: Param, kit: Kit, later: list[Param]) -> Piece:
    """Return the Swift text of one input parameter."""
    n, base = camel(param.name), param.base
    local = "c_" + param.name
    simple = scalar_piece(param)
    if simple is not None:
        return simple
    if base in ("double", "float"):
        return real_piece(param, kit, later)
    if not param.ptr:
        return Piece(f"{n}: {kit.swift(base)}", [], n + ".c")
    swift = kit.swift(base)
    if base.endswith("layer") and later and later[0].name.endswith("len"):
        return Piece(
            f"{n}: [{swift}]", [f"let {local} = {n}.map {{ $0.c }}"], f"{local}, {local}.count"
        )
    return Piece(f"{n}: {swift}", [f"var {local} = {n}.c"], "&" + local)


def real_piece(param: Param, kit: Kit, later: list[Param]) -> Piece:
    """Return the Swift text of a real, array or slice parameter."""
    n = camel(param.name)
    if param.count:
        check = f'try requireCount({n}, {param.count}, "{param.name}")'
        return Piece(f"{n}: [{kit.real}]", [check], n)
    if param.ptr:
        more = later and later[0].base == "size_t"
        text = f"{n}.count" if more else ""
        return Piece(f"{n}: [{kit.real}]", [], n if not more else f"{n}, {text}")
    return Piece(f"{n}: {kit.real}", [], n)


def output(param: Param, kit: Kit, *, meas: bool) -> tuple[str, list[str], str]:
    """Return the return type, the setup lines and the return expression."""
    base, real = param.base, kit.real
    if meas:
        ctype = kit.ctype("measured")
        if base == "measured_complex":
            return (
                "UncertainComplex" + kit.s,
                [
                    f"var out = {kit.ctype('measured_complex')}()",
                    "var note = [Int32](repeating: 0, count: 2)",
                ],
                f"UncertainComplex{kit.s}(out, note)",
            )
        if param.count:
            lines = [
                f"var out = [{ctype}](repeating: {ctype}(), count: {param.count})",
                f"var note = [Int32](repeating: 0, count: {param.count})",
            ]
            return (
                f"[UncertainResult{kit.s}]",
                lines,
                f"(0..<{param.count}).map {{ UncertainResult{kit.s}(out[$0], note[$0]) }}",
            )
        return (
            "UncertainResult" + kit.s,
            [f"var out = {ctype}()", "var note: [Int32] = [0]"],
            f"UncertainResult{kit.s}(out, note[0])",
        )
    if base == "complex":
        return ("Complex" + kit.s, [f"var out = {kit.ctype('complex')}()"], f"Complex{kit.s}(out)")
    if param.count:
        return (f"[{real}]", [f"var out = [{real}](repeating: 0, count: {param.count})"], "out")
    return (real, [f"var out = {real}(0)"], "out")


def build(func: Func, kit: Kit, *, meas: bool) -> str:
    """Return the Swift source of one wrapper."""
    params = func.measured if meas else func.plain
    assert params is not None
    ins = [p for p in params if p.name != "out"]
    cname = "rm_thinfilm_" + func.name + kit.c + ("_u" if meas else "")
    decls, setup, calls = [], [], []
    for i, param in enumerate(ins):
        if param.name in ("note", "detail"):
            continue
        part = piece(param, kit, ins[i + 1 :])
        decls += [part.decl] if part.decl else []
        setup += part.setup
        calls += [part.call] if part.call else []
    reals = [camel(p.name) for p in ins if p.ptr and p.base in ("double", "float") and not p.count]
    if len(reals) > 1:
        counts = ", ".join(r + ".count" for r in reals)
        setup.append(f'try requireSame([{counts}], "{reals[0]}")')
    out = next(p for p in params if p.name == "out")
    rtype, out_setup, ret = output(out, kit, meas=meas)
    args = calls + ["&out"] + (["&note"] if meas else []) + ["&detail"]
    body = ["        " + line for line in setup + out_setup]
    body += [
        "        var detail = rm_thinfilm_error_detail()",
        f"        let code = {cname}({', '.join(args)})",
        "        if code != 0 { throw ThinfilmError(code: code, detail: detail) }",
        f"        return {ret}",
    ]
    head = f"public func {camel(func.name)}({', '.join(decls)}) throws -> {rtype} {{"
    return "\n".join([head, *[b[4:] for b in body], "}"])


def swift_file(funcs: list[Func], kit: Kit, *, meas: bool) -> str:
    """Return one generated file of wrappers."""
    items = [f for f in funcs if (f.measured if meas else True)]
    text = [BANNER + "import CRiceMathThinfilm\n"]
    text.extend(build(func, kit, meas=meas) for func in items)
    return "\n".join(text) + "\n"


COMMON = """import CRiceMathThinfilm

/// The kind of a failed call.
public enum ErrorKind: Int32, Sendable {
    case invalidInput = 1, noValue, nullPointer, panic, unknownError
    case badStdDev, badCorrelation, unavailable
}

/// The polarization of the light: S or P.
public enum Polarization: Int32, Sendable {
    case s = 0
    case p = 1
}

/// An error of the library. It holds the kind, the argument name and the reason.
public struct ThinfilmError: Error, Sendable, CustomStringConvertible {
    public let kind: ErrorKind
    public let kindName: String
    public let code: Int32
    public let position: Int?
    public let field: String
    public let reason: String
    public let set: UInt32
    public let expected: UInt64
    public let found: UInt64
    public let index: UInt64
    public let expectedValue: Double
    public let foundValue: Double

    init(code: Int32, detail: rm_thinfilm_error_detail) {
        self.code = code
        kind = ErrorKind(rawValue: rm_thinfilm_error_kind(code)) ?? .unknownError
        kindName = String(cString: rm_thinfilm_error_kind_name(code))
        position = code >> 8 > 0 ? Int(code >> 8) - 1 : nil
        field = ThinfilmError.text(detail.field)
        reason = ThinfilmError.text(detail.reason)
        set = detail.set
        expected = detail.expected
        found = detail.found
        index = detail.index
        expectedValue = detail.expected_value
        foundValue = detail.found_value
    }

    init(invalidField: String, reason: String) {
        code = Int32(ErrorKind.invalidInput.rawValue)
        kind = .invalidInput
        kindName = "invalid_input"
        position = nil
        field = invalidField
        self.reason = reason
        set = 0
        expected = 0
        found = 0
        index = 0
        expectedValue = 0
        foundValue = 0
    }

    private static func text<T>(_ tuple: T) -> String {
        withUnsafeBytes(of: tuple) { raw in
            String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
        }
    }

    public var description: String { "\\(kind) (\\(kindName)): \\(field): \\(reason)" }
}

func requireCount<T>(_ array: [T], _ count: Int, _ field: String) throws {
    if array.count != count {
        let reason = "needs exactly \\(count) values, found \\(array.count)"
        throw ThinfilmError(invalidField: field, reason: reason)
    }
}

func requireSame(_ counts: [Int], _ field: String) throws {
    if Set(counts).count > 1 {
        throw ThinfilmError(invalidField: field, reason: "the arrays differ in length")
    }
}

/// The version text of the C library.
public func libraryVersion() -> String {
    String(cString: rm_thinfilm_version())
}

/// The kind of a note of an uncertain result.
public enum NoteKind: Int32, Sendable {
    case nearLimit = 1
    case unavailable = 2
}

/// A note of an uncertain result: the kind, the input that causes it and a text.
public struct Note: Sendable, Equatable {
    public let kind: NoteKind
    public let inputPosition: Int
    public let text: String

    init?(code: Int32) {
        guard code != 0, let kind = NoteKind(rawValue: code & 255) else { return nil }
        self.kind = kind
        inputPosition = Int(code >> 8) - 1
        text = String(cString: rm_thinfilm_uncertain_note_text(code))
    }
}
"""

PRECISION = """
public struct Complex@S@: Sendable, Equatable {
    public var re: @R@
    public var im: @R@
    public init(re: @R@, im: @R@) {
        self.re = re
        self.im = im
    }
    init(_ c: rm_thinfilm_complex@C@) {
        re = c.re
        im = c.im
    }
    var c: rm_thinfilm_complex@C@ { rm_thinfilm_complex@C@(re: re, im: im) }
}

public struct Layer@S@: Sendable, Equatable {
    public var index: Complex@S@
    public var thickness: @R@
    public init(index: Complex@S@, thickness: @R@) {
        self.index = index
        self.thickness = thickness
    }
    var c: rm_thinfilm_layer@C@ {
        rm_thinfilm_layer@C@(index: index.c, thickness: thickness)
    }
}

public struct Measured@S@: Sendable, Equatable {
    public var value: @R@
    public var stdDev: @R@
    public init(value: @R@, stdDev: @R@) {
        self.value = value
        self.stdDev = stdDev
    }
    public static func exact(_ value: @R@) -> Measured@S@ {
        Measured@S@(value: value, stdDev: 0)
    }
    var c: rm_thinfilm_measured@C@ { rm_thinfilm_measured@C@(value: value, std_dev: stdDev) }
}

public struct MeasuredComplex@S@: Sendable, Equatable {
    public var re: Measured@S@
    public var im: Measured@S@
    public init(re: Measured@S@, im: Measured@S@) {
        self.re = re
        self.im = im
    }
    var c: rm_thinfilm_measured_complex@C@ {
        rm_thinfilm_measured_complex@C@(re: re.c, im: im.c)
    }
}

public struct MeasuredLayer@S@: Sendable, Equatable {
    public var index: MeasuredComplex@S@
    public var thickness: Measured@S@
    public init(index: MeasuredComplex@S@, thickness: Measured@S@) {
        self.index = index
        self.thickness = thickness
    }
    var c: rm_thinfilm_measured_layer@C@ {
        rm_thinfilm_measured_layer@C@(index: index.c, thickness: thickness.c)
    }
}

public struct UncertainResult@S@: Sendable {
    public let value: @R@
    public let stdDev: @R@
    public let note: Note?
    init(_ m: rm_thinfilm_measured@C@, _ code: Int32) {
        value = m.value
        stdDev = m.std_dev
        note = Note(code: code)
    }
}

public struct UncertainComplex@S@: Sendable {
    public let re: UncertainResult@S@
    public let im: UncertainResult@S@
    init(_ m: rm_thinfilm_measured_complex@C@, _ notes: [Int32]) {
        re = UncertainResult@S@(m.re, notes[0])
        im = UncertainResult@S@(m.im, notes[1])
    }
}
"""

CURSOR = """
struct Cursor@S@ {
    let values: [Double]
    let spread: [Double]
    var at = 0
    init(_ values: [Double], _ spread: [Double]) {
        self.values = values
        self.spread = spread
    }
    mutating func real() -> @R@ {
        defer { at += 1 }
        return @R@(values[at])
    }
    mutating func measured() -> Measured@S@ {
        defer { at += 1 }
        return Measured@S@(value: @R@(values[at]), stdDev: @R@(spread[at]))
    }
    mutating func complex() -> Complex@S@ {
        Complex@S@(re: real(), im: real())
    }
    mutating func layer() -> Layer@S@ {
        Layer@S@(index: complex(), thickness: real())
    }
    mutating func mcomplex() -> MeasuredComplex@S@ {
        MeasuredComplex@S@(re: measured(), im: measured())
    }
    mutating func mlayer() -> MeasuredLayer@S@ {
        MeasuredLayer@S@(index: mcomplex(), thickness: measured())
    }
}

func plainList(_ x: @R@) -> [Double] { [Double(x)] }
func plainList(_ x: Complex@S@) -> [Double] { [Double(x.re), Double(x.im)] }
func plainList(_ x: [@R@]) -> [Double] { x.map { Double($0) } }
func pair(_ x: UncertainResult@S@) -> [Pair] {
    [Pair(value: Double(x.value), std: Double(x.stdDev))]
}
func pair(_ x: UncertainComplex@S@) -> [Pair] { pair(x.re) + pair(x.im) }
func pair(_ x: [UncertainResult@S@]) -> [Pair] { x.flatMap { pair($0) } }
"""

REPLAY_HEAD = (
    BANNER
    + """@testable import RiceMathThinfilm

struct Pair {
    let value: Double
    let std: Double
}

struct Replayed {
    let plain: [Double]
    let measured: [Pair]
    let used: Bool
}

typealias ReplayCall = @Sendable (Polarization, [Double], [Double]) throws -> Replayed
"""
)


def fill(template: str, kit: Kit) -> str:
    """Return a template with the precision names filled in."""
    return template.replace("@R@", kit.real).replace("@S@", kit.s).replace("@C@", kit.c)


def types_file() -> str:
    """Return the text of the file of the shared types."""
    return BANNER + COMMON + fill(PRECISION, DOUBLE) + fill(PRECISION, SINGLE)


def replay_args(params: list[Param], *, meas: bool) -> str:
    """Return the argument list of a replay call."""
    out = []
    for p in params:
        if p.name in ("out", "note", "detail"):
            continue
        n, base = camel(p.name), p.base
        cursor = "m" if meas else "p"
        table = {
            "double": "real",
            "float": "real",
            "complex": "complex",
            "layer": "layer",
            "measured": "measured",
            "measured_complex": "mcomplex",
            "measured_layer": "mlayer",
        }
        if base == "int32_t":
            out.append(f"{n}: pol")
        elif base == "uint32_t" or p.name == "order":
            out.append(f"{n}: 4")
        else:
            out.append(f"{n}: {cursor}.{table[base]}()")
    return ", ".join(out)


def replay_entry(func: Func, kit: Kit) -> str:
    """Return the replay table entry of one function and precision."""
    assert func.measured is not None
    name = camel(func.name)
    cursor = "Cursor" + kit.s
    plain = replay_args(func.plain, meas=False)
    meas = replay_args(func.measured, meas=True)
    return "\n".join(
        [
            f'    table["{func.name}"] = {{ pol, v, s in',
            f"        var p = {cursor}(v, s)",
            f"        var m = {cursor}(v, s)",
            f"        let a = plainList(try {name}({plain}))",
            f"        let b = pair(try {name}({meas}))",
            (
                "        return Replayed(plain: a, measured: b, "
                "used: p.at == v.count && m.at == v.count)"
            ),
            "    }",
        ]
    )


def replay_file(funcs: list[Func]) -> str:
    """Return the text of the generated replay table."""
    parts = [REPLAY_HEAD, fill(CURSOR, DOUBLE), fill(CURSOR, SINGLE)]
    for kit, label in ((DOUBLE, "replayTable"), (SINGLE, "replayTableF32")):
        parts.extend(
            (
                f"\nfunc {label}() -> [String: ReplayCall] {{",
                "    var table: [String: ReplayCall] = [:]",
            )
        )
        parts += [replay_entry(f, kit) for f in funcs if f.measured]
        parts.append("    return table\n}")
    return "\n".join(parts) + "\n"


def not_in_file(names: list[str]) -> str:
    """Return the text of the table of the C functions that have no Swift call."""
    reason = "the gradient form; use the call with Measured values, which gives the same result"
    rows = [f"{n}\t{reason}" for n in names if "_propagate" in n]
    rows += [
        f"{n}\tthe forms of this language come with its own task"
        for n in names
        if n.endswith(("_ratio", "_i64")) and n.rsplit("_", 1)[0] in names
    ]
    return "\n".join(rows) + "\n"


def unit_of(name: str) -> str:
    """Return the unit text of an input or result name."""
    if any(w in name for w in ANGLE_WORDS):
        return "radians"
    if any(w in name for w in EXACT_WORDS):
        return "length unit"
    return "no unit"


def result_text(func: Func) -> str:
    """Return the result type and unit of a function for the page table."""
    out = next(p for p in func.plain if p.name == "out")
    kind = "Complex" if out.base == "complex" else "Double"
    if out.count:
        kind = f"[Double] of {out.count}"
    unit = "no unit" if "ellipsometric_nsc" in func.name else unit_of(func.name)
    return f"{kind} ({unit})"


def input_text(func: Func) -> str:
    """Return the inputs of a function with units for the page table."""
    items = []
    for p in func.plain:
        if p.name in ("out", "detail") or p.name.endswith("len"):
            continue
        unit = "S or P" if p.base == "int32_t" else unit_of(p.name)
        items.append(f"{camel(p.name)} ({unit})")
    return ", ".join(items)


def labels(func: Func) -> str:
    """Return the call text with its argument labels."""
    names = [
        camel(p.name) + ":"
        for p in func.plain
        if p.name not in ("out", "detail") and not p.name.endswith("len")
    ]
    return f"{camel(func.name)}({''.join(names)})"


def plain_words(text: str) -> dict[str, str]:
    """Return the In plain words paragraph of each function of functions.md."""
    out: dict[str, str] = {}
    name = None
    for para in re.split(r"\n\s*\n", text):
        head = re.match(r"### `?(\w+)", para)
        if head:
            name = head.group(1)
        at = para.find("**In plain words:**")
        if name and at >= 0 and name not in out:
            out[name] = para[at:].strip()
            name = None
    return out


def page_block(funcs: list[Func]) -> str:
    """Return the table and the sections of the page."""
    words = plain_words(FUNCTIONS_PAGE.read_text())
    rows = ["| Call | Inputs | Result | Forms |", "| --- | --- | --- | --- |"]
    sections = []
    for f in funcs:
        forms = "Double, Float" + (", Measured, MeasuredF32" if f.measured else "")
        rows.append(f"| `{labels(f)}` | {input_text(f)} | {result_text(f)} | {forms} |")
        if f.name in words:
            sections.append(f"### {camel(f.name)}\n\n`{labels(f)}`\n\n{words[f.name]}\n")
    return "\n".join([*rows, "", *sections])


def page_text(funcs: list[Func]) -> str:
    """Return the page with the generated block in place."""
    text = PAGE.read_text()
    start, stop = text.find(BEGIN), text.find(END)
    if start < 0 or stop < start:
        message = "the page has no marker lines"
        raise ValueError(message)
    return text[: start + len(BEGIN)] + "\n\n" + page_block(funcs) + "\n" + text[stop:]


def outputs() -> dict[Path, str]:
    """Return every generated file with its text."""
    funcs, names = parse_headers()
    return {
        SRC / "Types.swift": types_file(),
        SRC / "Plain.swift": swift_file(funcs, DOUBLE, meas=False),
        SRC / "PlainF32.swift": swift_file(funcs, SINGLE, meas=False),
        SRC / "Uncertain.swift": swift_file(funcs, DOUBLE, meas=True),
        SRC / "UncertainF32.swift": swift_file(funcs, SINGLE, meas=True),
        TESTS / "ReplayTable.swift": replay_file(funcs),
        NOT_IN: not_in_file(names),
        PAGE: page_text(funcs),
    }


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them."""
    bad = 0
    for path, text in outputs().items():
        if "--check" in argv:
            if not path.is_file() or path.read_text() != text:
                sys.stderr.write(f"gen_swift: {path.relative_to(ROOT)} differs\n")
                bad = 1
        else:
            path.write_text(text)
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
