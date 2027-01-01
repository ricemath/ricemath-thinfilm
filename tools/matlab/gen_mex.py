"""Generate scalar and slice MEX bindings directly from the public C header."""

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


def slice_input(field: str, offset: int, suffix: str) -> tuple[list[str], str, int]:
    """Emit storage for one slice and return its C name and component count."""
    scalar = "float" if suffix else "double"
    lines = []
    cast = "(float)" if suffix else ""
    if field == "layers":
        lines.extend(
            [
                f"    size_t length = mxGetNumberOfElements(in[{offset}]);",
                f"    rm_thinfilm_layer{suffix} layers[RM_THINFILM_MAX_LAYERS] = {{0}};",
                "    for (size_t j = 0; j < length && j < RM_THINFILM_MAX_LAYERS; ++j) {",
                f"        layers[j].index.re = {cast}read_value(in[{offset}], j);",
                f"        layers[j].index.im = {cast}read_value(in[{offset + 1}], j);",
                f"        layers[j].thickness = {cast}read_value(in[{offset + 2}], j);",
                "    }",
            ]
        )
        return lines, "layers", 3
    if offset == 0:
        lines += [
            "    size_t length = mxGetNumberOfElements(in[0]);",
            f"    const {scalar} empty = 0;",
        ]
    lines.append(
        f"    const {scalar} *{field} = length == 0 ? &empty : "
        f"(const {scalar} *)mxGetData(in[{offset}]);"
    )
    return lines, field, 1


def fixed_input(
    kind: str, field: str, extent: int, offset: int, suffix: str
) -> tuple[str, str, int]:
    """Emit one scalar or fixed-size input, preserving precision and argument order."""
    scalar = "float" if suffix else "double"
    kind = kind.replace("double", scalar)
    if kind.startswith("rm_"):
        kind += suffix
    width = 3 if "layer" in kind else 2 if "complex" in kind else extent
    cast = "(float)" if suffix else ""
    values = [f"{cast}read_value(in[{offset + j}], at)" for j in range(width)]
    if kind in {"int32_t", "uint32_t", "size_t"}:
        values = [f"({kind})read_integer(in[{offset}], at, {'1' if kind == 'int32_t' else '0'})"]
    value = ", ".join(values)
    if "layer" in kind:
        value = "{" + ", ".join(values[:2]) + "}, " + values[2]
    compound = kind.startswith("rm_") or extent > 1
    declaration = f"{kind} {field}" + (f"[{extent}]" if extent > 1 else "")
    code = f"    {declaration} = " + ("{" + value + "}" if compound else value) + ";"
    return code, ("&" if kind.startswith("rm_") else "") + field, width


def adapter(name: str, args: list[str], suffix: str) -> tuple[str, int, int]:
    """Emit a typed adapter; conversions preserve the C argument order."""
    scalar = "float" if suffix else "double"
    lines, call, offset = [], [], 0
    if name == "tristimulus":
        lines.append("    (void)at;")
    for text in args[:-2]:
        kind, field, extent = argument(text)
        if field in {"layers_len", "len"}:
            call.append("length")
            continue
        if field == "layers" or name == "tristimulus":
            code, value, width = slice_input(field, offset, suffix)
            lines.extend(code)
            call.append(value)
            offset += width
            continue
        code, value, width = fixed_input(kind, field, extent, offset, suffix)
        lines.append(code)
        call.append(value)
        offset += width
    kind, _, extent = argument(args[-2])
    kind = kind.replace("double", scalar) + (suffix if kind.startswith("rm_") else "")
    width = {"tristimulus": 3, "stack_ellipsometric_angles": 2}.get(
        name, 2 if "complex" in kind else extent
    )
    if name == "stack_layer_absorptances":
        extent = 64
        width = 0
    elif width > 1 and "complex" not in kind:
        extent = width
    lines.append(f"    {kind} result" + (f"[{extent}]" if extent > 1 else "") + " = {0};")
    call.extend(["result" if extent > 1 else "&result", "detail"])
    lines.append(f"    int32_t status = rm_thinfilm_{name}{suffix}({', '.join(call)});")
    if name == "stack_layer_absorptances":
        lines.append(
            "    for (size_t j = 0; j < length && "
            "j < RM_THINFILM_MAX_LAYERS; ++j) { out[j] = result[j]; }"
        )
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


LEADS = {"polarization": (1, "int32_t"), "pairs": (2, "uint32_t"), "order": (3, "double")}


def propagate_entries() -> tuple[list[str], list[str]]:
    """Adapters and table rows for the uncertain _propagate exports of the core."""
    text = (ROOT / "capi/include/ricemath_thinfilm_uncertain.h").read_text()
    code, rows = [], []
    pattern = r"n_in=(\d+), n_out=(\d+)\. \*/\s*int32_t rm_thinfilm_(\w+)_propagate\(([^;]+)\);"
    for n_in, n_out, name, params in re.findall(pattern, text):
        first = params.split(", ")[0].split()[-1]
        lead, ctype = LEADS.get(first, (0, ""))
        cast = f"({ctype})lead, " if lead else ""
        code.append(
            f"static int32_t propagate_{name}(double lead, const double *value, "
            "const double *std_dev, double *out_value, double *out_std_dev, int32_t *note, "
            "double *gradient, rm_thinfilm_error_detail *detail)\n{\n"
            + ("" if lead else "    (void)lead;\n")
            + f"    return rm_thinfilm_{name}_propagate({cast}value, std_dev, NULL, out_value, "
            "out_std_dev, note, gradient, detail);\n}\n"
        )
        rows.append(f'    {{"{name}", {n_in}, {n_out}, {lead}, propagate_{name}}}')
    return code, rows


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Build all expected output in memory, without invoking the library."""
    header = (ROOT / "capi/include/ricemath_thinfilm.h").read_text()
    files, table, entries, names, skipped = {"miss_hit.cfg": "enable: false\n"}, [], [], [], []
    for name, params in re.findall(r"int32_t rm_thinfilm_(\w+)\(([^;]+)\);", header):
        if name.endswith(("_ratio", "_i64")) and re.search(
            r"\brm_thinfilm_" + name.rsplit("_", 1)[0] + r"\(", header
        ):
            skipped.append(name + "\tthe forms of this language come with its own task")
            continue
        if name.endswith("_f32") or name == "error_kind":
            continue
        args = params.split(", ")
        slices = "layers_len" in params or name == "tristimulus"
        inputs_args = [text for text in args[:-2] if argument(text)[1] not in {"layers_len", "len"}]
        kinds = []
        for text in inputs_args:
            kind, _, extent = argument(text)
            kinds.append(
                "layers"
                if argument(text)[1] == "layers"
                else "vector"
                if name == "tristimulus"
                else "layer"
                if "layer" in kind
                else "complex"
                if "complex" in kind
                else str(extent)
            )
        for suffix in ("", "_f32"):
            code, count, width = adapter(name, args, suffix)
            table.append(code)
        vector = {"tristimulus": -1, "stack_ellipsometric_angles": 2}.get(name, 3 if slices else 0)
        entries.append(
            f'    {{"{name}", {width}, call_{name}, call_{name}_f32, {count}, {vector}}}'
        )
        names.append(name)
        inputs = [argument(text)[1] for text in inputs_args]
        help_lines = [
            f"% {name.upper()} Thin-film C library binding.",
            f"% Usage: out = ricemath.thinfilm.{name}({', '.join(inputs)}).",
            "% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.",
        ]
        help_lines.extend(
            f"%   {field}: {kind}; polarization 0=S, 1=P; struct fields as in C."
            for field, kind in zip(inputs, kinds, strict=True)
        )
        if slices:
            help_lines += [
                "% Slices: real vectors; layers has vector index.re, index.im and thickness.",
                "% Slice lengths must match; other inputs are scalars; buffers return columns.",
            ]
        help_lines += [
            "% Outputs: real array, complex struct (re, im), or fixed component array.",
            "% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.",
        ]
        descriptor = "{" + ", ".join(f"'{kind}'" for kind in kinds) + "}"
        output = "complex" if "complex" in args[-2] else "real"
        label_text = "{" + ", ".join(f"'{field}'" for field in inputs) + "}"
        if slices:
            output = "slice_" + output
        files[f"+ricemath/+thinfilm/{name}.m"] = (
            f"function [out, err] = {name}(varargin)\n"
            + "\n".join(help_lines)
            + "\n"
            + COPYRIGHT
            + f"    [out, err] = ricemath_thinfilm_call('{name}', {descriptor}, "
            f"'{output}', varargin, nargout, {label_text});\nend\n"
        )
    prop_code, prop_rows = propagate_entries()
    files["ricemath_thinfilm_mex_table.h"] = (
        "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n"
        + "".join(table)
        + "static const Entry entries[] = {\n"
        + ",\n".join(entries)
        + "\n};\n"
        + "".join(prop_code)
        + "static const Propagate propagates[] = {\n"
        + ",\n".join(prop_rows)
        + "\n};\n"
    )
    files["+ricemath/+thinfilm/version.m"] = (
        "function out = version()\n% VERSION Return the C library version.\n"
        "% Usage: out = ricemath.thinfilm.version(). No inputs or errors; string output.\n"
        + COPYRIGHT
        + "    out = ricemath_thinfilm_mex('version');\nend\n"
    )
    return files, [*names, "version"], skipped


def main() -> int:
    """Write, check, or list generated bindings."""
    parser = argparse.ArgumentParser(description=__doc__)
    for option in ("check", "list", "list-skipped"):
        parser.add_argument("--" + option, action="store_true")
    options = parser.parse_args()
    files, names, skipped = generate()
    if options.list or options.list_skipped:
        listed = skipped if options.list_skipped else names
        if listed:
            print("\n".join(listed))
        return 0
    stale = {str(p.relative_to(DEST)) for p in DEST.rglob("*") if p.is_file()} - files.keys()
    failed = False
    for name in sorted(files.keys() | stale):
        path = DEST / name
        actual, expected = path.read_text() if path.exists() else "", files.get(name, "")
        if options.check:
            if actual != expected or name in stale:
                diff = difflib.unified_diff(
                    actual.splitlines(keepends=True),
                    expected.splitlines(keepends=True),
                    fromfile=str(path),
                    tofile="generated:" + name,
                )
                print("".join(diff))
                failed = True
        elif name in stale:
            path.unlink()
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(expected)
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
