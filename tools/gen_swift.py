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


def parse_headers() -> tuple[list[Func], list[str]]:
    """Read the headers. Return the functions and every C function name."""
    decls: dict[str, list[Param]] = {}
    for header in HEADERS:
        for found in DECL.finditer(header.read_text()):
            args = [a for a in found.group(2).split(",") if a.strip() not in ("", "void")]
            decls[found.group(1)] = [parse_param(a) for a in args]
    funcs: dict[str, Func] = {}
    for name, params in decls.items():
        if name.endswith(("_f32", "_propagate")) or name in HAND:
            continue
        if name.endswith("_u"):
            funcs.setdefault(name[:-2], Func(name[:-2])).measured = params
        else:
            funcs.setdefault(name, Func(name)).plain = params
    for func in funcs.values():
        for suffix in ("_f32", "_f32_u" if func.measured else "_f32"):
            if func.name + suffix not in decls:
                message = "missing form " + func.name + suffix
                raise ValueError(message)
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
        table = {"complex": "Complex", "layer": "Layer", "measured": "Measured",
                 "measured_complex": "MeasuredComplex", "measured_layer": "MeasuredLayer"}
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


def piece(param: Param, kit: Kit, later: list[Param]) -> Piece:
    """Return the Swift text of one input parameter."""
    n, base = camel(param.name), param.base
    local = "c_" + param.name
    if base == "int32_t":
        return Piece(f"{n}: Polarization", [], f"{n}.rawValue")
    if base == "uint32_t":
        return Piece(f"{n}: UInt32", [], n)
    if base == "size_t":
        if param.name.endswith("len"):
            return Piece("", [], "")
        return Piece(f"{n}: Int", [], f"size_t(truncatingIfNeeded: {n})")
    if base in ("double", "float"):
        return real_piece(param, kit, later)
    if param.ptr:
        swift = kit.swift(base)
        if base.endswith("layer") and later and later[0].name.endswith("len"):
            return Piece(f"{n}: [{swift}]", [f"let {local} = {n}.map {{ $0.c }}"],
                         f"{local}, {local}.count")
        return Piece(f"{n}: {swift}", [f"var {local} = {n}.c"], "&" + local)
    return Piece(f"{n}: {kit.swift(base)}", [], n + ".c")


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
            return ("UncertainComplex" + kit.s,
                    [f"var out = {kit.ctype('measured_complex')}()", "var note = [Int32](repeating: 0, count: 2)"],
                    f"UncertainComplex{kit.s}(out, note)")
        if param.count:
            lines = [f"var out = [{ctype}](repeating: {ctype}(), count: {param.count})",
                     f"var note = [Int32](repeating: 0, count: {param.count})"]
            return (f"[UncertainResult{kit.s}]", lines,
                    f"(0..<{param.count}).map {{ UncertainResult{kit.s}(out[$0], note[$0]) }}")
        return ("UncertainResult" + kit.s, [f"var out = {ctype}()", "var note: [Int32] = [0]"],
                f"UncertainResult{kit.s}(out, note[0])")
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
        part = piece(param, kit, ins[i + 1:])
        decls += [part.decl] if part.decl else []
        setup += part.setup
        calls += [part.call] if part.call else []
    out = next(p for p in params if p.name == "out")
    rtype, out_setup, ret = output(out, kit, meas=meas)
    args = calls + ["&out"] + (["&note"] if meas else []) + ["&detail"]
    body = ["        " + line for line in setup + out_setup]
    body += ["        var detail = rm_thinfilm_error_detail()",
             f"        let code = {cname}({', '.join(args)})",
             "        if code != 0 { throw ThinfilmError(code: code, detail: detail) }",
             f"        return {ret}"]
    head = f"public func {camel(func.name)}({', '.join(decls)}) throws -> {rtype} {{"
    return "\n".join(["    " + head, *body, "    }"]).replace("\n    ", "\n", 0)


def swift_file(funcs: list[Func], kit: Kit, *, meas: bool) -> str:
    """Return one generated file of wrappers."""
    items = [f for f in funcs if (f.measured if meas else True)]
    text = [BANNER + "import CRiceMathThinfilm\n"]
    for func in items:
        text.append(build(func, kit, meas=meas))
    return "\n".join(text) + "\n"
