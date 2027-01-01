"""Write the PHP package sources from the C headers.

Run `python3 -I tools/gen_php.py` to write, or with `--check` to compare only.
Output: php/src/declarations.h, php/src/Thinfilm.php, php/src/Uncertain.php and the
function block of php/README.md between two marker comments.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / "excel"))

from gen_uncertain import camel  # pyright: ignore[reportMissingImports]

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ["capi/include/ricemath_thinfilm.h", "capi/include/ricemath_thinfilm_uncertain.h"]
PREFIX = "rm_thinfilm_"
START = "<!-- generated: functions start -->"
END = "<!-- generated: functions end -->"
PARAM = re.compile(r"^(const )?(\w+)\s*(\*)?\s*(\w+)(?:\[(\d+)\])?$")
DECL = re.compile(r"^(int32_t|const char \*)\s*(\w+)\(([^)]*)\);", re.MULTILINE)
SPECIAL_OUT = {"tristimulus": "3", "stack_ellipsometric_angles": "2"}
LENGTH_WORDS = ("wavelength", "thickness", "depth", "roughness")
ANGLE_WORDS = ("angle", "psi", "delta")


@dataclass
class Param:
    """One parsed C parameter."""

    base: str
    name: str
    const: bool
    ptr: bool
    arr: int


@dataclass
class Func:
    """One parsed C function."""

    cname: str
    ret: str
    params: list[Param]
    doc: str
    form: str = "plain"
    f32: bool = False
    base: str = ""
    extra: dict[str, int] = field(default_factory=dict)


def parse_param(text: str) -> Param:
    """Parse one C parameter text."""
    m = PARAM.match(text.strip())
    if m is None:
        message = f"gen_php: cannot parse parameter: {text}"
        raise SystemExit(message)
    const, base, star, name, arr = m.groups()
    return Param(base, name, bool(const), bool(star), int(arr or 0))


def classify(func: Func) -> None:
    """Set the form, the precision and the base name of a function."""
    name = func.cname.removeprefix(PREFIX)
    for suffix, form, f32 in (
        ("_propagate_f32", "propagate", True),
        ("_propagate", "propagate", False),
        ("_f32_u", "measured", True),
        ("_u", "measured", False),
        ("_f32", "plain", True),
    ):
        if name.endswith(suffix):
            func.form, func.f32, func.base = form, f32, name.removesuffix(suffix)
            return
    func.base = name
    if not any(p.name == "detail" for p in func.params):
        func.form = "misc"


def parse_headers(root: Path) -> list[Func]:
    """Return all functions of the two headers, in order."""
    funcs = []
    for header in HEADERS:
        text = (root / header).read_text()
        for m in DECL.finditer(text):
            ret, cname, args = m.groups()
            before = text[: m.start()].rstrip().rsplit("\n", 1)[-1]
            doc = before.strip("/* ") if "n_in=" in before else ""
            params = [] if args.strip() == "void" else [parse_param(a) for a in args.split(",")]
            func = Func(cname, ret, params, doc)
            classify(func)
            funcs.append(func)
    return funcs


def declarations(root: Path) -> str:
    """Return the text of declarations.h: no preprocessor line, each type once."""
    types, protos = [], []
    for header in HEADERS:
        text = re.sub(r"/\*.*?\*/", "", (root / header).read_text(), flags=re.DOTALL)
        for raw in text.splitlines():
            line = raw.strip()
            if line.startswith("typedef struct") and line not in types:
                types.append(line)
            elif line.startswith(("int32_t ", "const char ")):
                protos.append(line)
    return "\n".join([*types, *protos]) + "\n"


def php_name(func: Func) -> str:
    """Return the PHP method name of a function."""
    name = camel(func.base)
    if func.form == "propagate":
        name += "Propagate"
    if func.form == "measured":
        name += "Measured"
    return name + ("F32" if func.f32 else "")


def ctype(func: Func, base: str) -> str:
    """Return the C type name for the precision of the function."""
    return base if base != "double" else ("float" if func.f32 else "double")


def kinds(func: Func) -> list[tuple[str, Param]]:
    """Return the input kind letters of a plain or measured function, with their parameter."""
    out, plist = [], func.params
    for i, p in enumerate(plist):
        if p.name in {"detail", "note"} or (p.name.endswith("len") and p.base == "size_t"):
            continue
        nxt = plist[i + 1] if i + 1 < len(plist) else None
        out.append((kind_of(p, nxt), p))
    return out


def kind_of(p: Param, nxt: Param | None) -> str:
    """Return the kind letter of one parameter."""
    table = {
        ("rm_thinfilm_complex", True): "C",
        ("rm_thinfilm_measured_complex", True): "c",
        ("rm_thinfilm_measured", False): "m",
    }
    key = (p.base.removesuffix("_f32"), p.ptr)
    if p.name == "polarization":
        return "P"
    if key in table and not is_output(p):
        return table[key]
    if p.base.startswith(("rm_thinfilm_layer", "rm_thinfilm_measured_layer")):
        listed = nxt is not None and nxt.name.endswith("len")
        return ("M" if listed else "L") if "measured" not in p.base else "l"
    if p.arr:
        return "V"
    if p.ptr:
        return "A"
    return "N" if p.base in {"uint32_t", "size_t"} else "T"


def is_output(p: Param) -> bool:
    """Return True when the parameter is an output of a plain or measured call."""
    return p.name == "out" or p.name.startswith("out_")


def php_params(func: Func) -> list[tuple[str, str, Param]]:
    """Return (php type, php name, parameter) for the inputs of a plain or measured call."""
    types = {
        "P": "int",
        "T": "float",
        "N": "int",
        "C": "Complex",
        "L": "Layer",
        "M": "array",
        "A": "array",
        "V": "array",
        "m": "Measured",
        "c": "MeasuredComplex",
        "l": "MeasuredLayer",
    }
    return [(types[k], camel(p.name), p) for k, p in kinds(func) if not is_output(p)]


def prep_line(kind: str, name: str, f32: str) -> tuple[str, str]:
    """Return the preparation line and the C argument text for one input."""
    n = f"${name}"
    lines = {
        "C": (f"$c_{name} = Native::complex($ffi, {n}, {f32});", f"FFI::addr($c_{name})"),
        "L": (f"$c_{name} = Native::layer($ffi, {n}, {f32});", f"FFI::addr($c_{name})"),
        "M": (f"$c_{name} = Native::layers($ffi, {n}, {f32});", f"$c_{name}"),
        "A": (f"$c_{name} = Native::reals($ffi, {n}, {f32});", f"$c_{name}"),
        "V": (f"$c_{name} = Native::fixed($ffi, {n}, 3, {f32});", f"$c_{name}"),
        "m": (f"$c_{name} = Native::measured($ffi, {n}, {f32});", f"$c_{name}"),
        "c": (f"$c_{name} = Native::measuredComplex($ffi, {n}, {f32});", f"FFI::addr($c_{name})"),
        "l": (f"$c_{name} = Native::measuredLayer($ffi, {n}, {f32});", f"FFI::addr($c_{name})"),
    }
    return lines.get(kind, ("", n))


def call_args(func: Func) -> tuple[list[str], list[str]]:
    """Return the preparation lines and the C arguments of the inputs of a call."""
    f32 = "true" if func.f32 else "false"
    preps, args, arrays = [], [], []
    plist = func.params
    for i, p in enumerate(plist):
        if p.name in {"detail", "note"} or is_output(p):
            continue
        if p.base == "size_t" and p.name.endswith("len"):
            args.append(f"count(${arrays[-1]})")
            continue
        nxt = plist[i + 1] if i + 1 < len(plist) else None
        kind = kind_of(p, nxt)
        n = camel(p.name)
        line, arg = prep_line(kind, n, f32)
        if line:
            preps.append(line)
        if kind in {"M", "A"}:
            arrays.append(n)
        args.append(arg)
    if len(arrays) > 1:
        preps.append("Native::sameLength(" + ", ".join(f"${a}" for a in arrays) + ");")
    return preps, args


def out_spec(func: Func) -> tuple[str, str, str]:
    """Return (preparation, C argument, return expression) of the plain output."""
    p = next(q for q in func.params if is_output(q))
    t = ctype(func, p.base)
    if p.base.startswith("rm_thinfilm_complex"):
        return (
            f"$out = $ffi->new('{p.base}');",
            "FFI::addr($out)",
            "new Complex($out->re, $out->im)",
        )
    if func.cname.removeprefix(PREFIX).removesuffix("_f32") == "stack_layer_absorptances":
        return (
            f"$out = $ffi->new('{t}[' . count($layers) . ']');",
            "$out",
            "Native::items($out, count($layers))",
        )
    count = SPECIAL_OUT.get(func.base, str(p.arr))
    if p.ptr and count == "0":
        return f"$out = $ffi->new('{t}');", "FFI::addr($out)", "$out->cdata"
    return f"$out = $ffi->new('{t}[{count}]');", "$out", f"Native::items($out, {count})"


def plain_body(func: Func) -> list[str]:
    """Return the body lines of a plain method."""
    preps, args = call_args(func)
    prep_out, arg_out, ret = out_spec(func)
    all_args = [*args, arg_out, "FFI::addr($detail)"]
    return [
        "$ffi = Native::ffi();",
        *preps,
        prep_out,
        "$detail = $ffi->new('rm_thinfilm_error_detail');",
        f"$code = $ffi->{func.cname}(" + ", ".join(all_args) + ");",
        "Native::check($code, $detail);",
        f"return {ret};",
    ]


def php_return(func: Func) -> str:
    """Return the PHP return type of a plain method."""
    p = next(q for q in func.params if is_output(q))
    if p.base.startswith("rm_thinfilm_complex"):
        return "Complex"
    count = SPECIAL_OUT.get(func.base, str(p.arr))
    scalar = p.ptr and count == "0" and func.base != "stack_layer_absorptances"
    return "float" if scalar else "array"


def measured_body(func: Func) -> list[str]:
    """Return the body lines of a measured method."""
    preps, args = call_args(func)
    p = next(q for q in func.params if is_output(q))
    mt = p.base
    shape = "complex" if "complex" in mt else ("array" if p.arr else "single")
    count = {"complex": 2, "array": p.arr, "single": 1}[shape]
    prep_out = f"$out = $ffi->new('{mt}[{max(count, 1)}]');"
    all_args = [*args, "$out", "$note", "FFI::addr($detail)"]
    return [
        "$ffi = Native::ffi();",
        *preps,
        prep_out,
        "$note = $ffi->new('int32_t[3]');",
        "$detail = $ffi->new('rm_thinfilm_error_detail');",
        f"$code = $ffi->{func.cname}(" + ", ".join(all_args) + ");",
        "Native::check($code, $detail);",
        f"return Native::measuredResults($out, '{shape}', $note);",
    ]


def lead_of(func: Func) -> tuple[str, str]:
    """Return (php type, php name) of the lead parameter of a propagate call, or empty."""
    first = func.params[0]
    if first.ptr:
        return "", ""
    return ("float" if first.base in {"double", "float"} else "int"), camel(first.name)


def propagate_body(func: Func) -> list[str]:
    """Return the body lines of a propagate method."""
    n_in, n_out = func.extra["n_in"], func.extra["n_out"]
    t = "float" if func.f32 else "double"
    lead = lead_of(func)[1]
    f32 = "true" if func.f32 else "false"
    head = f"${lead}, " if lead else ""
    call = (
        f"$code = $ffi->{func.cname}({head}$v, $s, $c, $outV, $outS, $note, $grad, "
        "FFI::addr($detail));"
    )
    return [
        "$ffi = Native::ffi();",
        f"Native::lengths($values, $stdDevs, $correlation, {n_in});",
        f"$v = Native::reals($ffi, $values, {f32});",
        f"$s = Native::reals($ffi, $stdDevs, {f32});",
        f"$c = $correlation === null ? null : Native::reals($ffi, $correlation, {f32});",
        f"$outV = $ffi->new('{t}[{n_out}]');",
        f"$outS = $ffi->new('{t}[{n_out}]');",
        f"$note = $ffi->new('int32_t[{n_out}]');",
        f"$grad = $ffi->new('{t}[{n_out * n_in}]');",
        "$detail = $ffi->new('rm_thinfilm_error_detail');",
        call,
        "Native::check($code, $detail);",
        f"return Native::propagated($outV, $outS, $note, $grad, {n_in});",
    ]


def method(func: Func) -> list[str]:
    """Return the source lines of one generated method."""
    name = php_name(func)
    if func.form == "propagate":
        lt, ln = lead_of(func)
        sig = ([f"{lt} ${ln}"] if lt else []) + [
            "array $values",
            "array $stdDevs",
            "?array $correlation = null",
        ]
        body, ret = propagate_body(func), "array"
    elif func.form == "measured":
        sig = [f"{t} ${n}" for t, n, _ in php_params(func)]
        body, ret = measured_body(func), "array"
    elif func.form == "misc":
        return misc_method(func)
    else:
        sig = [f"{t} ${n}" for t, n, _ in php_params(func)]
        body, ret = plain_body(func), php_return(func)
    doc = func.doc or f"Call {func.cname}."
    lines = [f"    /** {doc.rstrip('.')}. */"]
    lines.extend((f"    public static function {name}(" + ", ".join(sig) + f"): {ret}", "    {"))
    lines += [("        " + b) for b in body]
    lines.append("    }")
    return lines


def misc_method(func: Func) -> list[str]:
    """Return the source lines of a method with no output and no detail."""
    args = [f"${camel(p.name)}" for p in func.params]
    sig = [f"int ${camel(p.name)}" for p in func.params]
    string = func.ret != "int32_t"
    ret = "string" if string else "int"
    call = f"$ffi->{func.cname}(" + ", ".join(args) + ")"
    value = f"(string) {call}" if string else call
    return [
        f"    /** Call {func.cname}. */",
        f"    public static function {php_name(func)}(" + ", ".join(sig) + f"): {ret}",
        "    {",
        "        $ffi = Native::ffi();",
        f"        return {value};",
        "    }",
    ]


def read_counts(funcs: list[Func]) -> None:
    """Read n_in and n_out of each propagate function from its comment."""
    for f in funcs:
        if f.form != "propagate":
            continue
        m = re.search(r"n_in=(\d+), n_out=(\d+)", f.doc)
        if m is None:
            message = f"gen_php: no n_in and n_out in the comment of {f.cname}"
            raise SystemExit(message)
        f.extra = {"n_in": int(m.group(1)), "n_out": int(m.group(2))}


def doc_of_propagate(funcs: list[Func]) -> None:
    """Copy the comment of the double form to the float form of a propagate function."""
    last = ""
    for f in funcs:
        if f.form == "propagate":
            if f.doc:
                last = f.doc
            else:
                f.doc = last


def php_file(klass: str, forms: set[str], funcs: list[Func]) -> str:
    """Return the text of one generated PHP class file."""
    out = [
        "<?php",
        "// DO NOT EDIT: written by tools/gen_php.py from the C headers.",
        "declare(strict_types=1);",
        "",
        "namespace RiceMath\\Thinfilm;",
        "",
        "use FFI;",
        "",
        f"/** Generated static wrappers: {klass}. */",
        f"final class {klass}",
        "{",
    ]
    for f in funcs:
        if f.form in forms:
            out += [*method(f), ""]
    out[-1:] = ["}"]
    return "\n".join(out) + "\n"


def units(func: Func) -> tuple[str, str]:
    """Return the text of the inputs and of the result of a base function, with units."""
    ins = []
    for _t, n, p in php_params(func):
        if p.name == "polarization":
            ins.append("polarization (0 or 1)")
        elif any(w in p.name for w in LENGTH_WORDS):
            ins.append(f"{n} (length unit)")
        elif any(w in p.name for w in ANGLE_WORDS):
            ins.append(f"{n} (radians)")
        else:
            ins.append(f"{n} (no unit)")
    base = func.base
    if "phase" in base or base.endswith("angle") or "angles" in base:
        res = "radians"
    elif any(w in base for w in ("thickness", "wavelength", "depth")):
        res = "length unit"
    else:
        res = "no unit"
    return ", ".join(ins), res


def crate_functions(root: Path) -> list[str]:
    """Return the function names that src/lib.rs re-exports."""
    text = (root / "src/lib.rs").read_text()
    names = []
    for m in re.finditer(r"pub use \w+::(?:\{([^}]*)\}|(\w+));", text):
        for raw in (m.group(1) or m.group(2)).replace("\n", " ").split(","):
            n = raw.strip()
            if n and n[0].islower():
                names.append(n)
    # Generated number forms share their plain function's documentation.
    generated = {
        name
        for path in (root / "src/generated").rglob("*.rs")
        for name in re.findall(r"^pub (?:const )?fn (\w+)", path.read_text(), re.MULTILINE)
    }
    return [name for name in names if name not in generated]


def plain_words(root: Path) -> dict[str, str]:
    """Map a function name to its In plain words paragraph of docs/pages/functions.md."""
    text = (root / "docs/pages/functions.md").read_text()
    out, name = {}, None
    for p in re.split(r"\n\s*\n", text):
        h = re.match(r"### `?(\w+)", p)
        if h:
            name = h.group(1)
        i = p.find("**In plain words:**")
        if name and i >= 0 and name not in out:
            out[name] = p[i:].strip()
            name = None
    return out


def forms_of(funcs: list[Func], base: str) -> list[str]:
    """Return the method names of the forms of one base function, other than the first."""
    return [f"`{php_name(f)}`" for f in funcs if f.base == base][1:]


def page_block(funcs: list[Func], root: Path) -> str:
    """Return the generated function block of the page."""
    bases, seen = [], set()
    for f in funcs:
        if f.base not in seen:
            seen.add(f.base)
            bases.append(f)
    lines = ["## Functions", ""]
    lines += ["| Function | Inputs | Result | Other forms |", "|---|---|---|---|"]
    for f in bases:
        if f.form == "misc":
            ins, res = ", ".join(camel(p.name) for p in f.params) or "none", "text or code"
        else:
            plain = next(g for g in funcs if g.base == f.base and g.form in {"plain", "measured"})
            ins, res = units(plain)
        others = ", ".join(forms_of(funcs, f.base))
        lines.append(f"| `{php_name(f)}` | {ins} | {res} | {others} |")
    return "\n".join([*lines, "", *sections(funcs, root)])


def sections(funcs: list[Func], root: Path) -> list[str]:
    """Return a section for each crate function, and the line of the missing ones."""
    plain = plain_words(root)
    have = {f.base: f for f in funcs if f.form == "plain" and not f.f32}
    out, missing = [], []
    for name in crate_functions(root):
        f = have.get(name)
        if f is None:
            missing.append(name)
            continue
        ins = ", ".join(f"{t} ${n}" for t, n, _ in php_params(f))
        out += [f"### {php_name(f)}", "", f"`Thinfilm::{php_name(f)}({ins}): {php_return(f)}`", ""]
        out += [plain[name], ""]
    if missing:
        out += ["Not in this language: " + ", ".join(missing), ""]
    return out


def write_or_check(path: Path, text: str, *, check: bool) -> bool:
    """Write the file, or return False when --check finds a difference."""
    if check:
        return path.exists() and path.read_text() == text
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)
    return True


def page_text(root: Path, block: str) -> str:
    """Return the page text with the generated block replaced."""
    page = (root / "php/README.md").read_text()
    i, j = page.find(START), page.find(END)
    if i < 0 or j < i:
        message = "gen_php: php/README.md has no pair of marker comments"
        raise SystemExit(message)
    return page[: i + len(START)] + "\n" + block + "\n" + page[j:]


def main() -> None:
    """Write or check the generated files."""
    check = "--check" in sys.argv
    all_funcs = parse_headers(ROOT)
    names = {f.cname for f in all_funcs}
    excluded = [
        f
        for f in all_funcs
        if f.cname.endswith(("_ratio", "_i64")) and f.cname.rsplit("_", 1)[0] in names
    ]
    funcs = [f for f in all_funcs if f not in excluded]
    doc_of_propagate(funcs)
    read_counts(funcs)
    files = {
        "php/src/declarations.h": declarations(ROOT),
        "php/src/Thinfilm.php": php_file("Thinfilm", {"plain", "misc"}, funcs),
        "php/src/Uncertain.php": php_file("Uncertain", {"propagate", "measured"}, funcs),
        "php/README.md": page_text(ROOT, page_block(funcs, ROOT)),
    }
    missing_path = "php/not-in-this-package.tsv"
    previous = (ROOT / missing_path).read_text().splitlines()
    previous = [
        line
        for line in previous
        if not line.endswith("the forms of this language come with its own task")
    ]
    files[missing_path] = (
        "\n".join(
            previous
            + [f"{f.cname}\tthe forms of this language come with its own task" for f in excluded]
        )
        + "\n"
    )
    bad = [p for p, t in files.items() if not write_or_check(ROOT / p, t, check=check)]
    if bad:
        message = "gen_php: out of date: " + ", ".join(bad)
        raise SystemExit(message)


if __name__ == "__main__":
    main()
