"""Generate the _U (value, std_dev, note) functions of the Excel add-in and of the XLL.

Reads the plain JSDoc of excel/src/functions.ts and the n_in / n_out comments of
capi/include/ricemath_thinfilm_uncertain.h; writes excel/src/uncertain.ts and the XLL headers.
Use --check to find a hand edit. Standard library only.
"""

import re
import sys
from pathlib import Path
from typing import Any

Row = dict[str, Any]

ROOT = Path(__file__).resolve().parents[2]
# Encoding letters, one for each plain argument: s scalar, c complex (re, im), l layer
# (index.re, index.im, thickness); p polarization, n pair count, o order are exact (no std_dev).
FUNCTIONS = [
    ("brewster_angle", "BREWSTER_ANGLE", "ss"),
    ("critical_angle", "CRITICAL_ANGLE", "ss"),
    ("refraction_angle", "REFRACTION_ANGLE", "sss"),
    ("tir_phase_shifts", "TIR_PHASE_SHIFTS", "sss"),
    ("tir_phase_difference", "TIR_PHASE_DIFFERENCE", "sss"),
    ("penetration_depth", "PENETRATION_DEPTH", "ssss"),
    ("normal_index", "NORMAL_INDEX", "cs"),
    ("fresnel_reflection", "FRESNEL_REFLECTION", "pccs"),
    ("fresnel_transmission", "FRESNEL_TRANSMISSION", "pccs"),
    ("interface_reflectance", "INTERFACE_REFLECTANCE", "pccs"),
    ("interface_transmittance", "INTERFACE_TRANSMITTANCE", "pccs"),
    ("rough_reflection", "ROUGH_REFLECTION", "pccsss"),
    ("debye_waller_reflection", "DEBYE_WALLER_REFLECTION", "pccsss"),
    ("rough_transmission", "ROUGH_TRANSMISSION", "pccsss"),
    ("rough_interface_reflectance", "ROUGH_INTERFACE_REFLECTANCE", "pccsss"),
    ("film_reflection", "FILM_REFLECTION", "pslcss"),
    ("film_transmission", "FILM_TRANSMISSION", "pslcss"),
    ("film_reflectance", "FILM_REFLECTANCE", "pslcss"),
    ("film_transmittance", "FILM_TRANSMITTANCE", "pslcss"),
    ("film_phase_thickness", "FILM_PHASE_THICKNESS", "slss"),
    ("film_extremum_wavelength", "FILM_EXTREMUM_WAVELENGTH", "ssssso"[:4] + "o"),
    ("film_thickness_from_fringes", "FILM_THICKNESS_FROM_FRINGES", "sssss"),
    ("internal_transmittance", "INTERNAL_TRANSMITTANCE", "lss"),
    ("cascade_reflectance", "CASCADE_REFLECTANCE", "ssssss"),
    ("cascade_transmittance", "CASCADE_TRANSMITTANCE", "sssss"),
    ("slab_reflectance", "SLAB_REFLECTANCE", "pslsss"),
    ("slab_transmittance", "SLAB_TRANSMITTANCE", "pslsss"),
    ("quarter_wave_thickness", "QUARTER_WAVE_THICKNESS", "sss"),
    ("bragg_reflectance", "BRAGG_REFLECTANCE", "ssnss"),
    ("ideal_ar_index", "IDEAL_AR_INDEX", "ss"),
    ("quarter_wave_ar_reflectance", "QUARTER_WAVE_AR_REFLECTANCE", "sss"),
    ("v_coat_thicknesses", "V_COAT_THICKNESSES", "sssss"),
    ("bragg_bandwidth", "BRAGG_BANDWIDTH", "ss"),
    ("ellipsometric_angles", "ELLIPSOMETRIC_ANGLES", "cc"),
    ("pseudo_dielectric", "PSEUDO_DIELECTRIC", "ccss"),
    ("rho_from_angles", "RHO_FROM_ANGLES", "ss"),
    ("ellipsometric_nsc", "ELLIPSOMETRIC_NSC", "ss"),
    ("pseudo_dielectric_from_angles", "PSEUDO_DIELECTRIC_FROM_ANGLES", "ssss"),
]
WIDTH = {"s": 1, "c": 2, "l": 3}
EXACT = "pno"


def camel(name: str) -> str:
    """Return the lower camel case of a snake case name."""
    head, *rest = name.split("_")
    return head + "".join(part.capitalize() for part in rest)


def plain_docs() -> dict[str, tuple[str, list[tuple[str, str]]]]:
    """Read the JSDoc of the plain functions."""
    source = (ROOT / "excel/src/functions.ts").read_text()
    docs = {}
    for match in re.finditer(
        r"/\*\*(.*?)\*/\s*export (?:function|const) \w+", source, re.DOTALL
    ):
        doc = re.sub(r"^\s*\* ?", "", match.group(1), flags=re.MULTILINE).strip()
        found = re.search(r"@customfunction\s+(\w+)", doc)
        if not found:
            continue
        params = re.findall(r"@param\s+(\w+)\s+([^@]*)", doc)
        docs[found.group(1)] = (
            doc.split("@")[0].strip(),
            [(n, t.strip()) for n, t in params],
        )
    return docs


def header_counts() -> dict[str, tuple[int, int]]:
    """Read n_in and n_out of each propagate call from the C header."""
    text = (ROOT / "capi/include/ricemath_thinfilm_uncertain.h").read_text()
    counts = {}
    for match in re.finditer(
        r"/\*[^*]*?n_in=(\d+), n_out=(\d+)\. \*/\s*int32_t rm_thinfilm_(\w+)_propagate\(",
        text,
    ):
        counts[match.group(3)] = (int(match.group(1)), int(match.group(2)))
    return counts


def labels(name: str, kind: str) -> list[str]:
    """Return the names of the flat inputs of one argument."""
    if kind == "s":
        return [name]
    if kind == "c":
        return [name + ".re", name + ".im"]
    return [name + ".index.re", name + ".index.im", name + ".thickness"]


def build() -> list[Row]:
    """Build one record for each function."""
    docs, counts = plain_docs(), header_counts()
    rows = []
    for name, ident, enc in FUNCTIONS:
        description, params = docs[ident]
        assert len(params) == len(enc), (ident, params, enc)
        n_in = sum(WIDTH[k] for k in enc if k in WIDTH)
        assert counts[name][0] == n_in, (name, counts[name], n_in)
        inputs = [
            lab
            for (pn, _), k in zip(params, enc, strict=True)
            if k in WIDTH
            for lab in labels(pn, k)
        ]
        rows.append(
            {
                "name": name,
                "id": ident,
                "enc": enc,
                "description": description,
                "params": params,
                "n_in": n_in,
                "n_out": counts[name][1],
                "inputs": inputs,
            }
        )
    return rows


def std_doc(pname: str, kind: str) -> str:
    """Return the text of a standard deviation parameter."""
    if kind == "s":
        return (
            f"Standard deviation of {pname}, in the unit of {pname}; empty counts as 0."
        )
    return (
        f"Standard deviations of {pname}, one for each cell in the same order; "
        "empty counts as 0."
    )


def first_sentence(text: str) -> str:
    """Return the first sentence of a text."""
    return text.split(". ", maxsplit=1)[0].rstrip(".")


def typescript(rows: list[Row]) -> str:
    """Return the TypeScript source of the add-in functions."""
    out = [
        'import { uncertain } from "./uncertain_core.ts";',
        'import type { Range } from "./uncertain_core.ts";',
        "",
        "// Generated by tools/excel/gen_uncertain.py. Do not edit.",
        "",
    ]
    for r in rows:
        args, docs, devs = [], [], []
        for (pn, text), k in zip(r["params"], r["enc"], strict=True):
            typ = "Range" if k in "cl" else "number"
            args.append(f"{pn}: {typ}")
            docs.append(f"@param {pn} {text}")
        for (pn, _), k in zip(r["params"], r["enc"], strict=True):
            if k in WIDTH:
                typ = "Range" if k in "cl" else "number"
                args.append(f"{pn}_std_dev: {typ}")
                docs.append(f"@param {pn}_std_dev {std_doc(pn, k)}")
                devs.append(f"{pn}_std_dev")
        note = (
            "One row for each output: value, std_dev and note; the note is empty or has "
            "the near_limit "
            "warning; an unavailable output has #N/A in the first two cells and the reason "
            "in the note."
        )
        func = camel(r["name"]) + "U"
        doc = (
            f"{first_sentence(r['description'])}, with the standard deviations of the inputs. "
            f"@customfunction {r['id']}_U " + " ".join(docs) + f" @returns {note}"
        )
        out.append(f"/** {doc} */")
        one = f"export function {func}({', '.join(args)}): Range {{"
        if len(one) <= 100:
            out.append(one)
        else:
            out.append(f"export function {func}(")
            out.extend(f"  {a}," for a in args)
            out.append("): Range {")
        values = ", ".join(pn for pn, _ in r["params"])
        body = (
            f'  return uncertain("{camel(r["name"])}", "{r["enc"]}", '
            f"[{values}], [{', '.join(devs)}]);"
        )
        if len(body) <= 100:
            out.append(body)
        else:
            out.extend(("  return uncertain(", f'    "{camel(r["name"])}",'))
            out.append(f'    "{r["enc"]}",')
            for items in ([pn for pn, _ in r["params"]], devs):
                line = f"    [{', '.join(items)}],"
                if len(line) <= 100:
                    out.append(line)
                else:
                    out.append("    [")
                    out.extend(f"      {i}," for i in items)
                    out.append("    ],")
            out.append("  );")
        out.append("}")
    return "\n".join(out) + "\n"


def register(rows: list[Row]) -> str:
    """Return the TypeScript source that lists the function ids."""
    out = [
        "// Generated by tools/excel/gen_uncertain.py. Do not edit.",
        'import * as uncertain from "./uncertain.ts";',
        "",
        "export const uncertainAssociations = {",
    ]
    out.extend(f"  {r['id']}_U: uncertain.{camel(r['name'])}U," for r in rows)
    out.append("};")
    return "\n".join(out) + "\n"


def c_text(text: str) -> str:
    """Escape a text for a C string."""
    return text.replace("\\", "\\\\").replace('"', '\\"')


def c_lead(r: Row) -> str:
    """Return the C argument text of the exact lead argument."""
    lead = next((k for k in r["enc"] if k in EXACT), None)
    return {"p": "(int32_t)lead, ", "n": "(uint32_t)lead, ", "o": "lead, ", None: ""}[
        lead
    ]


def xll_list(rows: list[Row]) -> str:
    """Return the registration rows of the XLL."""
    out = ["/* Generated by tools/excel/gen_uncertain.py. Do not edit. */"]
    for r in rows:
        names = [pn for pn, _ in r["params"]] + [
            f"{pn}_sd"
            for (pn, _), k in zip(r["params"], r["enc"], strict=True)
            if k in WIDTH
        ]
        nargs = len(names)
        assert nargs <= 14, r["id"]
        assert len(",".join(names)) <= 255, r["id"]
        help_text = (
            f"{r['name'].replace('_', ' ')} with uncertainty: value, std_dev, note for "
            f"each output; "
            "std_dev follows the plain arguments; empty std_dev counts as 0."
        )
        out.append(
            f'UDFU({r["name"]}, {r["id"]}, "{"Q" * (nargs + 1)}$", "{",".join(names)}", '
            f'"{c_text(help_text)}", '
            f'"{r["enc"]}", {nargs}, {r["n_in"]}, {r["n_out"]})'
        )
    return "\n".join(out) + "\n"


def xll_code(rows: list[Row]) -> str:
    """Return the C source of the XLL functions."""
    out = ["/* Generated by tools/excel/gen_uncertain.py. Do not edit. */"]
    for r in rows:
        name, n = r["name"], len(r["params"]) + sum(1 for k in r["enc"] if k in WIDTH)
        names = ",".join(labels_flat(r))
        out.append(
            f"static int32_t adapt_{name}(double lead, const double *v, const double *s, "
            f"double *ov, double *os, int32_t *on) {{"
        )
        if not c_lead(r):
            out.append("    (void)lead;")
        out.extend(
            (
                (
                    f"    return rm_thinfilm_{name}_propagate({c_lead(r)}v, s, NULL, ov, os, on, "
                    "NULL, NULL);"
                ),
                "}",
            )
        )
        out.append(
            f"static const struct USpec spec_{name} = "
            f'{{"{r["enc"]}", {r["n_in"]}, {r["n_out"]}, "{names}", adapt_{name}}};'
        )
        params = ", ".join(f"const XLOPER12 *a{i}" for i in range(n))
        out.extend(
            (
                f"__declspec(dllexport) XLOPER12 *WINAPI xll_{name}_u({params});",
                f"__declspec(dllexport) XLOPER12 *WINAPI xll_{name}_u({params}) {{",
            )
        )
        out.extend(
            (
                f"    const XLOPER12 *args[] = {{{', '.join(f'a{i}' for i in range(n))}}};",
                f"    return run_uncertain(&spec_{name}, args);",
            )
        )
        out.append("}")
    return "\n".join(out) + "\n"


def labels_flat(r: Row) -> list[str]:
    """Return the names of all flat inputs of one function."""
    return [
        lab
        for (pn, _), k in zip(r["params"], r["enc"], strict=True)
        if k in WIDTH
        for lab in labels(pn, k)
    ]


def xll_calls(rows: list[Row]) -> str:
    """Return the C source that lets the test harness call the XLL functions."""
    out = ["/* Generated by tools/excel/gen_uncertain.py. Do not edit. */"]
    for r in rows:
        n = len(r["params"]) + sum(1 for k in r["enc"] if k in WIDTH)
        types = ", ".join(["const XLOPER12 *"] * n)
        picks = ", ".join(f"a[{i}]" for i in range(n))
        name = r["name"]
        out.append(
            f"static const XLOPER12 *call_{name}_u(HMODULE module, const XLOPER12 *const *a) {{"
        )
        out.extend(
            (
                f"    typedef XLOPER12 *(WINAPI *Function)({types});",
                "    Function function = NULL;",
            )
        )
        out.extend(
            (
                f'    FARPROC address = GetProcAddress(module, "xll_{name}_u");',
                "    memcpy((void *)&function, (const void *)&address, sizeof(function));",
            )
        )
        out.extend(
            (
                f'    check(function != NULL, "missing xll_{name}_u");',
                f"    return function == NULL ? NULL : function({picks});",
            )
        )
        out.append("}")
    out.extend(
        (
            (
                "static const struct UCall { const char *name; const char *enc; size_t nargs; "
                "size_t n_in; size_t n_out;"
            ),
            "    const XLOPER12 *(*function)(HMODULE, const XLOPER12 *const *); } ucalls[] = {",
        )
    )
    for r in rows:
        n = len(r["params"]) + sum(1 for k in r["enc"] if k in WIDTH)
        out.append(
            f"    "
            f'{{"{r["name"]}", "{r["enc"]}", {n}, {r["n_in"]}, {r["n_out"]}, call_{r["name"]}_u}},'
        )
    out.append("};")
    return "\n".join(out) + "\n"


BEGIN = "<!-- BEGIN _U TABLE (tools/excel/gen_uncertain.py) -->"
END = "<!-- END _U TABLE -->"


def docs_table(rows: list[Row], *, xll: bool) -> str:
    """Return the table of the _U functions."""
    out = [
        BEGIN,
        "",
        "| Excel name | Plain function | Arguments after the plain ones | Result rows |",
        "|---|---|---|---|",
    ]
    for r in rows:
        suffix = "_sd" if xll else "_std_dev"
        devs = ", ".join(
            f"{pn}{suffix}"
            for (pn, _), k in zip(r["params"], r["enc"], strict=True)
            if k in WIDTH
        )
        out.append(
            f"| `THINFILM.{r['id']}_U` | `THINFILM.{r['id']}` | {devs} | {r['n_out']} |"
        )
    out += ["", END]
    return "\n".join(out)


def splice(path: Path, block: str) -> str:
    """Return a document with its generated table replaced."""
    text = path.read_text()
    a, b = text.index(BEGIN), text.index(END) + len(END)
    return text[:a] + block + text[b:]


def outputs() -> dict[str, str]:
    """Return the text of each generated file."""
    rows = build()
    return {
        "docs/excel.md": splice(ROOT / "docs/excel.md", docs_table(rows, xll=False)),
        "docs/excel-xll.md": splice(
            ROOT / "docs/excel-xll.md", docs_table(rows, xll=True)
        ),
        "excel/src/uncertain.ts": typescript(rows),
        "excel/src/uncertain_ids.ts": register(rows),
        "excel-xll/src/udf_u_list.h": xll_list(rows),
        "excel-xll/src/udf_u_code.h": xll_code(rows),
        "excel-xll/tests/udf_u_calls.h": xll_calls(rows),
    }


def main() -> int:
    """Generate the files, or check them with --check."""
    check = "--check" in sys.argv
    bad = 0
    for path, text in outputs().items():
        target = ROOT / path
        if check:
            if not target.exists() or target.read_text() != text:
                print(f"{path}: differs from the generator output", file=sys.stderr)
                bad = 1
        else:
            target.write_text(text)
    return bad


if __name__ == "__main__":
    sys.exit(main())
