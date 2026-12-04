"""Generate scalar/fixed-size MEX bindings directly from the public C header."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"


def argument(text: str) -> tuple[str, str, int]:
    """Decode a header parameter into its type, name and fixed extent."""
    match = re.fullmatch(r"(.+?)[ *]+(\w+)(?:\[(\d+)\])?", text)
    if match is None:
        raise ValueError(text)
    kind, name, extent = match.groups()
    return kind.removeprefix("const "), name, int(extent or 1)


def adapter(name: str, args: list[str], suffix: str) -> tuple[str, int, int]:
    """Emit a typed adapter; conversions preserve the C argument order."""
    scalar = "float" if suffix else "double"
    lines, call, offset = [], [], 0
    for text in args[:-2]:
        kind, field, extent = argument(text)
        kind = kind.replace("double", scalar)
        if kind.startswith("rm_"):
            kind += suffix
        width = 3 if "layer" in kind else 2 if "complex" in kind else extent
        cast = "(float)" if suffix else ""
        values = [f"{cast}read_value(in[{offset + j}], at)" for j in range(width)]
        if kind in {"int32_t", "uint32_t"}:
            values = [
                f"({kind})read_integer(in[{offset}], at, {'1' if kind == 'int32_t' else '0'})"
            ]
        value = ", ".join(values)
        if "layer" in kind:
            value = "{" + ", ".join(values[:2]) + "}, " + values[2]
        compound = kind.startswith("rm_") or extent > 1
        declaration = f"{kind} {field}" + (f"[{extent}]" if extent > 1 else "")
        lines.append(f"    {declaration} = " + ("{" + value + "}" if compound else value) + ";")
        call.append(("&" if kind.startswith("rm_") else "") + field)
        offset += width
    kind, _, extent = argument(args[-2])
    kind = kind.replace("double", scalar) + (suffix if kind.startswith("rm_") else "")
    width = 2 if "complex" in kind else extent
    lines.append(f"    {kind} result" + (f"[{extent}]" if extent > 1 else "") + " = {0};")
    call.extend(["result" if extent > 1 else "&result", "detail"])
    lines.append(f"    int32_t status = rm_thinfilm_{name}{suffix}({', '.join(call)});")
    for j in range(width):
        value = (
            f"result.{'re' if j == 0 else 'im'}"
            if "complex" in kind
            else f"result[{j}]"
            if extent > 1
            else "result"
        )
        lines.append(f"    out[{j}] = {'(double)' if suffix else ''}{value};")
    code = (
        f"static int32_t call_{name}{suffix}(const mxArray *const *in, "
        "size_t at, double *out, rm_thinfilm_error_detail *detail)\n{\n"
    )
    return code + "\n".join(lines) + "\n    return status;\n}\n", offset, width


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Build all expected output in memory, without invoking the library."""
    header = (ROOT / "capi/include/ricemath_thinfilm.h").read_text()
    files, table, entries, names, skipped = {}, [], [], [], []
    for name, params in re.findall(r"int32_t rm_thinfilm_(\w+)\(([^;]+)\);", header):
        if name.endswith("_f32") or name == "error_kind":
            continue
        args = params.split(", ")
        if "size_t" in params or "callback" in params or "spectrum" in params:
            skipped.append(name)
            continue
        kinds = []
        for text in args[:-2]:
            kind, _, extent = argument(text)
            kinds.append(
                "layer" if "layer" in kind else "complex" if "complex" in kind else str(extent)
            )
        for suffix in ("", "_f32"):
            code, count, width = adapter(name, args, suffix)
            table.append(code)
        entries.append(f'    {{"{name}", {count}, {width}, call_{name}, call_{name}_f32}}')
        names.append(name)
        inputs = [argument(text)[1] for text in args[:-2]]
        help_lines = [
            f"% {name.upper()} Thin-film C library binding.",
            f"% Usage: out = ricemath.thinfilm.{name}({', '.join(inputs)}).",
            "% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.",
        ]
        help_lines.extend(
            f"%   {field}: {kind}; polarization 0=S, 1=P; struct fields as in C."
            for field, kind in zip(inputs, kinds, strict=True)
        )
        help_lines.extend(
            [
                "% Outputs: real array, complex struct (re, im), or fixed component array.",
                "% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.",
            ]
        )
        descriptor = "{" + ", ".join(f"'{kind}'" for kind in kinds) + "}"
        output = "complex" if "complex" in args[-2] else "real"
        files[f"+ricemath/+thinfilm/{name}.m"] = (
            f"function out = {name}(varargin)\n"
            + "\n".join(help_lines)
            + "\n"
            + COPYRIGHT
            + f"    out = ricemath_thinfilm_call('{name}', {descriptor}, "
            f"'{output}', varargin);\nend\n"
        )
    files["ricemath_thinfilm_mex_table.h"] = (
        "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n"
        + "".join(table)
        + "static const Entry entries[] = {\n"
        + ",\n".join(entries)
        + "\n};\n"
    )
    files["+ricemath/+thinfilm/version.m"] = (
        "function out = version()\n% VERSION Return the C library version.\n"
        "% Usage: out = ricemath.thinfilm.version(). No inputs or errors; string output.\n"
        + COPYRIGHT
        + "    out = ricemath_thinfilm_mex('version');\nend\n"
    )
    names.append("version")
    files["miss_hit.cfg"] = "enable: false\n"
    return files, names, skipped


def main() -> int:
    """Write, check, or list generated bindings."""
    parser = argparse.ArgumentParser(description=__doc__)
    for option in ("check", "list", "list-skipped"):
        parser.add_argument("--" + option, action="store_true")
    options = parser.parse_args()
    files, names, skipped = generate()
    if options.list or options.list_skipped:
        print("\n".join(skipped if options.list_skipped else names))
        return 0
    stale = {
        str(path.relative_to(DEST)) for path in DEST.rglob("*") if path.is_file()
    } - files.keys()
    failed = False
    for name in sorted(files.keys() | stale):
        path = DEST / name
        actual = path.read_text() if path.exists() else ""
        expected = files.get(name, "")
        if options.check:
            if actual != expected or name in stale:
                print(
                    "".join(
                        difflib.unified_diff(
                            actual.splitlines(keepends=True),
                            expected.splitlines(keepends=True),
                            fromfile=str(path),
                            tofile="generated:" + name,
                        )
                    )
                )
                failed = True
        elif name in stale:
            path.unlink()
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(expected)
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
