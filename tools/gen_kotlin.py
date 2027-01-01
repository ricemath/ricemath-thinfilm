"""Write the Kotlin wrapper, the list of missing functions and the function table of the page.

Run `python3 tools/gen_kotlin.py` to write the files. Run it with `--check` to compare them
with the files on disk: a difference is an error. The input is the Java source of the
package, the C headers and docs/pages/functions.md.
"""

import argparse
import re
import sys
from itertools import starmap
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/thinfilm/Thinfilm.java"
KOTLIN_DIR = ROOT / "kotlin/src/main/kotlin/com/ricemath/thinfilm/kotlin"
OUT_KT = KOTLIN_DIR / "ThinfilmApi.kt"
OUT_TSV = ROOT / "kotlin/not-in-this-package.tsv"
PAGE = ROOT / "kotlin/README.md"
FUNCTIONS = ROOT / "docs/pages/functions.md"
HEADERS = [
    ROOT / "capi/include/ricemath_thinfilm.h",
    ROOT / "capi/include/ricemath_thinfilm_uncertain.h",
]
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
PLAIN = "**In plain words:**"
SIMPLE = {
    "double": "Double",
    "float": "Float",
    "int": "Int",
    "long": "Long",
    "String": "String",
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "UncertainResult[]": "Array<UncertainResult>",
    "ThinfilmException.Kind": "com.ricemath.thinfilm.ThinfilmException.Kind",
}
KEYWORDS = {"in", "is", "object", "val", "var", "fun", "when", "as", "typeof", "interface"}
NO_ANGLE_DEFAULT = ("tir", "penetration")
UTILITIES = {"version": "version", "error_kind": "errorKind", "error_kind_name": "errorKindName"}
NOT_IN_REASON = "The C library has no export for these Rust functions, so no Kotlin call exists."
PKG = "com.ricemath.thinfilm."
ALIASES = [
    ("Complex", PKG + "Thinfilm.Complex", "A complex value with the parts `re` and `im`."),
    ("ComplexF32", PKG + "Thinfilm.ComplexF32", "A single-precision complex value."),
    ("Layer", PKG + "Thinfilm.Layer", "One layer: `index` and `thickness`."),
    ("LayerF32", PKG + "Thinfilm.LayerF32", "One single-precision layer."),
    ("Measured", PKG + "Measured", "A value with a standard deviation."),
    ("MeasuredComplex", PKG + "MeasuredComplex", "A measured complex value."),
    ("MeasuredLayer", PKG + "MeasuredLayer", "A layer with measured parts."),
    ("UncertainResult", PKG + "UncertainResult", "A result with a deviation."),
    ("ThinfilmException", PKG + "ThinfilmException", "The error of a call."),
]
METHOD = re.compile(
    r"/\*\*((?:(?!\*/).)*)\*/\s*public static (\S+) (\w+)\(([^)]*)\)",
    re.DOTALL,
)


class Param(NamedTuple):
    """One parameter of a Java method."""

    type: str
    name: str


class Method(NamedTuple):
    """One public static method of the Java class."""

    ret: str
    name: str
    params: list[Param]
    doc: str


def camel(snake: str) -> str:
    """Return the lower camel case form of a snake case name."""
    head, *rest = snake.split("_")
    return head + "".join(word[:1].upper() + word[1:] for word in rest)


def parse_methods(text: str) -> list[Method]:
    """Return the public static methods with their documentation, in file order."""
    found = []
    for match in METHOD.finditer(text):
        params = []
        for raw in match.group(4).split(","):
            if raw.strip():
                kind, name = raw.split()
                params.append(Param(kind.removeprefix("Thinfilm."), name))
        found.append(
            Method(match.group(2).removeprefix("Thinfilm."), match.group(3), params, match.group(1))
        )
    return found


def kt_type(java: str) -> str:
    """Return the Kotlin type of a Java type."""
    if java in SIMPLE:
        return SIMPLE[java]
    if java.endswith("[]"):
        return f"Array<{java[:-2]}>"
    return java


def kdoc(doc: str, indent: str = "") -> str:
    """Turn a Javadoc body into a KDoc block."""
    lines = [re.sub(r"^\s*\*?\s?", "", line).rstrip() for line in doc.strip().splitlines()]
    text = re.sub(r"\{@(?:code|link) ([^}]*)\}", r"`\1`", "\n".join(lines)).strip()
    body = "\n".join(f"{indent} * {line}".rstrip() for line in text.splitlines())
    return f"{indent}/**\n{body}\n{indent} */"


def kt_name(name: str) -> str:
    """Return a parameter name that Kotlin accepts."""
    return f"`{name}`" if name in KEYWORDS else name


def default(method: Method, param: Param) -> str:
    """Return the default argument text of a parameter, or an empty text."""
    if param.name == "polarization" and param.type == "int":
        return " = S"
    if param.name == "correlation":
        return " = null"
    if param.name == "angle" and not method.name.startswith(NO_ANGLE_DEFAULT):
        return {"double": " = 0.0", "float": " = 0.0f", "Measured": " = Measured(0.0, 0.0)"}.get(
            param.type,
            "",
        )
    return ""


def parameter(method: Method, param: Param) -> str:
    """Return the Kotlin parameter text with its default."""
    kind = kt_type(param.type) + ("?" if param.name == "correlation" else "")
    return f"{kt_name(param.name)}: {kind}{default(method, param)}"


def signature(method: Method, fields: dict[str, list[str]]) -> str:
    """Return the Kotlin function head without a body."""
    ret = result_type(method, fields)
    params = ", ".join(parameter(method, p) for p in method.params)
    return f"fun {method.name}({params}): {ret}"


def result_type(method: Method, fields: dict[str, list[str]]) -> str:
    """Return the Kotlin result type: a class with field names when the page names them."""
    if method.ret == "double[]" and method.name in fields:
        return class_name(method.name)
    return kt_type(method.ret)


def class_name(name: str) -> str:
    """Return the name of the result class of a function."""
    return name[:1].upper() + name[1:] + "Result"


def emit_method(method: Method, fields: dict[str, list[str]]) -> str:
    """Return the Kotlin text of one wrapper function."""
    args = ", ".join(kt_name(p.name) for p in method.params)
    call = f"J.{method.name}({args})"
    if method.ret == "double[]" and method.name in fields:
        parts = ", ".join(f"it[{i}]" for i in range(len(fields[method.name])))
        call = f"{call}.let {{ {class_name(method.name)}({parts}) }}"
    return f"{kdoc(method.doc)}\n{signature(method, fields)} = {call}\n"


def emit_class(name: str, names: list[str]) -> str:
    """Return the Kotlin text of one result class."""
    cls = class_name(name)
    members = ", ".join(f"val {n}: Double" for n in names)
    doc = f"/** The result of [{name}] with the fields {', '.join(names)}. */"
    values = ", ".join(names)
    return (
        f"{doc}\ndata class {cls}({members}) {{\n"
        f"    /** The fields as an array, in the order of the Java result. */\n"
        f"    fun toDoubleArray(): DoubleArray = doubleArrayOf({values})\n}}\n"
    )


def emit_kotlin(methods: list[Method], fields: dict[str, list[str]]) -> str:
    """Return the text of the generated Kotlin source file."""
    out = [
        "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.",
        "// Change the Java classes or the generator, then run the generator again.",
        '@file:JvmName("ThinfilmApi")',
        "",
        "package com.ricemath.thinfilm.kotlin",
        "",
        "import com.ricemath.thinfilm.Thinfilm as J",
        "",
    ]
    out += [f"/** {doc} */\ntypealias {name} = {target}\n" for name, target, doc in ALIASES]
    out.extend(
        (
            "/** Polarization perpendicular to the incidence plane. */\nconst val S: Int = 0\n",
            "/** Polarization parallel to the incidence plane. */\nconst val P: Int = 1\n",
        )
    )
    wanted = [(n, f) for n, f in sorted(fields.items()) if has_double_array(methods, n)]
    out.extend(starmap(emit_class, wanted))
    out += [emit_method(m, fields) for m in methods]
    return "\n".join(out)


def has_double_array(methods: list[Method], name: str) -> bool:
    """Tell whether a Java method of this name returns a double array."""
    return any(m.name == name and m.ret == "double[]" for m in methods)


def page_sections(text: str) -> dict[str, str]:
    """Map each function name of functions.md to the text of its section."""
    parts = re.split(r"(?m)^(?=#{2,3} )", text)
    out = {}
    for part in parts:
        head = re.match(r"### `?(\w+)", part)
        if head and PLAIN in part:
            out[head.group(1)] = part
    return out


def plain_words(section: str) -> str:
    """Return the In plain words paragraph of a section."""
    for para in re.split(r"\n\s*\n", section):
        if PLAIN in para:
            return para[para.find(PLAIN) :].strip()
    return ""


def inputs_text(section: str) -> str:
    """Return the inputs of a section as one line."""
    match = re.search(r"\*\*Inputs:\*\*\n((?:- .*\n?)+)", section)
    if not match:
        return "none"
    items = [line[2:].strip() for line in match.group(1).splitlines()]
    return "; ".join(items).replace("|", "/")


def result_text(section: str) -> str:
    """Return the result of a section as one line."""
    match = re.search(r"\*\*Result:\*\*\s*(.*)", section)
    return match.group(1).strip().replace("|", "/") if match else ""


def result_fields(sections: dict[str, str]) -> dict[str, list[str]]:
    """Map the camel case name of a function to the field names its result names."""
    out = {}
    for name, section in sections.items():
        match = re.search(r"\*\*Result:\*\*[^\n]*`\[([^\]`]+)\]`", section)
        if match:
            names = [re.sub(r"\W", "", n).lower() for n in match.group(1).split(",")]
            out[camel(name)] = names
    return out


def forms(methods: list[Method], name: str) -> str:
    """Return the forms of one function that the package has."""
    if name in UTILITIES.values():
        return "none"
    kinds = ["Double", "Float"]
    if any(m.name == name and m.ret.startswith("UncertainResult") for m in methods):
        kinds.append("Measured")
    if any(m.name == name + "Propagate" for m in methods):
        kinds.append("Propagate")
    return ", ".join(kinds)


def page_block(
    methods: list[Method],
    sections: dict[str, str],
    fields: dict[str, list[str]],
) -> str:
    """Return the generated text between the markers of the page."""
    have = {m.name for m in methods}
    table = [
        "| Function | Inputs, with units | Result, with unit | Forms |",
        "| --- | --- | --- | --- |",
    ]
    body = []
    missing = []
    for snake, section in sections.items():
        name = camel(snake)
        if name not in have:
            missing.append(snake)
            continue
        first = next(m for m in methods if m.name == name)
        table.append(
            f"| `{name}` | {inputs_text(section)} | {result_text(section)} | "
            f"{forms(methods, name)} |",
        )
        body.append(f"### {name}\n\n`{signature(first, fields)}`\n\n{plain_words(section)}\n")
    table += extra_rows(methods, {camel(s) for s in sections})
    note = (
        f"Not in this language: {', '.join(missing)}. {NOT_IN_REASON} "
        "Use a Kotlin loop over the calls above."
    )
    parts = ["\n".join(table), "\n".join(body)]
    if missing:
        parts.append(note + "\n")
    return "\n\n".join(parts)


def extra_rows(methods: list[Method], documented: set[str]) -> list[str]:
    """Return table rows for the calls that the function page does not describe."""
    rows = []
    seen = documented.copy()
    for method in methods:
        if method.name in seen or method.name.endswith("Propagate"):
            continue
        seen.add(method.name)
        match = re.search(r"@return (.*)", method.doc)
        result = match.group(1).strip() if match else ""
        params = ", ".join(p.name for p in method.params) or "none"
        rows.append(
            f"| `{method.name}` | {params} | {result} | {forms(methods, method.name)} |",
        )
    return rows


def header_functions() -> list[str]:
    """Return the names of the C functions in the headers, without the prefix."""
    names = []
    pattern = re.compile(r"(?:int32_t|const char \*)\s*rm_thinfilm_(\w+)\(")
    for header in HEADERS:
        names += pattern.findall(header.read_text())
    return sorted(set(names))


def java_name(symbol: str) -> str:
    """Return the Java method name that wraps a C function."""
    if symbol in UTILITIES:
        return UTILITIES[symbol]
    propagate = symbol.endswith(("_propagate", "_propagate_f32"))
    base = re.sub(r"(_f32)?(_u|_propagate(_f32)?)?$", "", symbol)
    return camel(base) + ("Propagate" if propagate else "")


def missing_tsv(methods: list[Method]) -> str:
    """Return the text of the list of C functions that this package does not call."""
    have = {m.name for m in methods}
    lines = ["# function\treason (generated by tools/gen_kotlin.py)"]
    lines += [
        (
            f"{symbol}\tthe forms of this language come with its own task"
            if symbol.endswith(("_ratio", "_i64"))
            and symbol.rsplit("_", 1)[0] in header_functions()
            else f"{symbol}\tThe Java package has no method {java_name(symbol)}."
        )
        for symbol in header_functions()
        if java_name(symbol) not in have
    ]
    return "\n".join(lines) + "\n"


def page_text(block: str) -> str:
    """Return the page with the generated block between its markers."""
    text = PAGE.read_text()
    start = text.find(BEGIN)
    stop = text.find(END)
    if start < 0 or stop < start:
        message = f"{PAGE}: the markers {BEGIN} and {END} are missing"
        raise SystemExit(message)
    return text[: start + len(BEGIN)] + "\n\n" + block + "\n" + text[stop:]


def outputs() -> dict[Path, str]:
    """Return each generated file with its text."""
    methods = parse_methods(JAVA.read_text())
    sections = page_sections(FUNCTIONS.read_text())
    fields = result_fields(sections)
    return {
        OUT_KT: emit_kotlin(methods, fields),
        OUT_TSV: missing_tsv(methods),
        PAGE: page_text(page_block(methods, sections, fields)),
    }


def main() -> int:
    """Write the files, or with --check compare them. Return the exit code."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail when a file differs")
    check = parser.parse_args().check
    status = 0
    for path, text in outputs().items():
        if check:
            if not path.is_file() or path.read_text() != text:
                sys.stderr.write(f"gen_kotlin: {path.relative_to(ROOT)} differs\n")
                status = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return status


if __name__ == "__main__":
    sys.exit(main())
