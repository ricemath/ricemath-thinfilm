"""Write r/src/wrappers.c, r/R/functions.R and r/NAMESPACE from capi/include/ricemath_thinfilm.h.

Run from the repository root: python3 -I r/tools/gen_r.py [--check]
With --check the files are not written; the exit code says whether they are current.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
HEADER = ROOT / "capi/include/ricemath_thinfilm.h"
UHEADER = ROOT / "capi/include/ricemath_thinfilm_uncertain.h"
PROP = re.compile(
    r"(?:/\* [^\n]*n_in=(\d+), n_out=(\d+)\. \*/\n)?"
    r"int32_t rm_thinfilm_(\w+?)_propagate(_f32)?\((.*)\);$",
    re.MULTILINE,
)
SKIP = {"error_kind", "error_kind_name", "version"}
DECL = re.compile(r"^int32_t (rm_thinfilm_\w+)\((.*)\);$", re.MULTILINE)


WIDE_OUTPUT = {"tristimulus": 3, "stack_ellipsometric_angles": 2}
PER_LAYER_OUTPUT = {"stack_layer_absorptances"}  # one number for each layer


def parse() -> list[tuple[str, bool, list[tuple[str, str]]]]:
    """Return a list of (name, is_f32, [(ctype, cname)]) for each status-returning function."""
    out = []
    for m in DECL.finditer(HEADER.read_text()):
        full, params = m.group(1), m.group(2)
        name = full[len("rm_thinfilm_") :]
        if name in SKIP:
            continue
        f32 = name.endswith("_f32")
        plist = []
        for raw in params.split(", "):
            mm = re.match(r"^(.*?)\s*(\*?)(\w+)(\[\d\])?$", raw.strip())
            if mm is None:
                msg = f"cannot parse the argument {raw!r} of {name}"
                raise SystemExit(msg)
            ctype = (mm.group(1) + (" *" if mm.group(2) else "") + (mm.group(4) or "")).strip()
            plist.append((ctype, mm.group(3)))
        out.append((name[:-4] if f32 else name, f32, plist))
    return out


def parse_propagate() -> dict[tuple[str, bool], tuple[list[tuple[str, str]], int, int]]:
    """Return {(name, is_f32): (lead arguments, n_in, n_out)} for each _propagate export."""
    out: dict[tuple[str, bool], tuple[list[tuple[str, str]], int, int]] = {}
    counts: dict[str, tuple[int, int]] = {}
    for m in PROP.finditer(UHEADER.read_text()):
        name, f32 = m.group(3), bool(m.group(4))
        if m.group(1):
            counts[name] = (int(m.group(1)), int(m.group(2)))
        leads = []
        for raw in m.group(5).split(", "):
            if raw.startswith("const "):
                break
            mm = re.match(r"^(\w+)\s+(\w+)$", raw.strip())
            if mm is None:
                msg = f"cannot parse the argument {raw!r} of {name}"
                raise SystemExit(msg)
            leads.append((mm.group(1), mm.group(2)))
        out[(name, f32)] = (leads, *counts[name])
    return out


def classify(ctype: str, cname: str, nxt: str, *, f32: bool) -> str:
    """Return the kind of an input argument."""
    t = "float" if f32 else "double"
    cx = "rm_thinfilm_complex_f32" if f32 else "rm_thinfilm_complex"
    ly = "rm_thinfilm_layer_f32" if f32 else "rm_thinfilm_layer"
    if ctype == f"const {ly} *":
        kind = "layers" if nxt == "layers_len" else "layer"
    elif ctype.startswith(f"const {t}[3]"):
        kind = "vec3"
    else:
        kind = {
            f"const {cx} *": "cplx",
            t: "num",
            "uint32_t": "uint",
            "size_t": "size",
            f"const {t} *": "spectrum",
        }.get(ctype, "")
    if cname == "polarization":
        kind = "pol"
    if not kind:
        msg = f"{ctype} {cname}"
        raise ValueError(msg)
    return kind


def input_arg(kind: str, cname: str, *, f32: bool) -> tuple[str, list[str]]:
    """Return the C declaration line and the call arguments of one input argument."""
    t = "float" if f32 else "double"
    cx = "rm_thinfilm_complex_f32" if f32 else "rm_thinfilm_complex"
    ly = "rm_thinfilm_layer_f32" if f32 else "rm_thinfilm_layer"
    sfx = "f" if f32 else "d"
    a = "a_" + cname
    v = "v_" + cname
    lines = {
        "spectrum": f"  const {t} *{v} = real_vec_{sfx}({a});",
        "layers": f"  {ly} *{v}; size_t n_{cname} = layer_list_{sfx}({a}, &{v});",
        "layer": f"  {ly} {v}; one_layer_{sfx}({a}, &{v});",
        "cplx": f"  {cx} {v}; one_complex_{sfx}({a}, &{v});",
        "vec3": f"  {t} {v}[3]; vec3_{sfx}({a}, {v});",
        "pol": f"  int32_t {v} = (int32_t)integer_arg({a}, 2147483647.0);",
        "uint": f"  uint32_t {v} = (uint32_t)integer_arg({a}, 4294967295.0);",
        "size": f"  size_t {v} = (size_t)integer_arg({a}, 9007199254740992.0);",
    }
    line = lines.get(kind, f"  {t} {v} = ({t})number_arg({a});")
    call_args = {"layers": [v, "n_" + cname], "layer": ["&" + v], "cplx": ["&" + v]}
    return line, call_args.get(kind, [v])


def output_arg(out_t: str, *, f32: bool) -> tuple[str, str]:
    """Return the C declaration of the output and the R value expression."""
    t = "float" if f32 else "double"
    cx = "rm_thinfilm_complex_f32" if f32 else "rm_thinfilm_complex"
    if out_t == f"{cx} *":
        return f"  {cx} out = {{0, 0}};", "mk_complex(out.re, out.im)"
    if out_t.endswith("*"):
        return f"  {t} out = 0;", "ScalarReal((double)out)"
    n = int(out_t[-2])
    return f"  {t} out[{n}] = {{0}};", f"mk_vector_{'f' if f32 else 'd'}(out, {n})"


def build_propagate(name: str, *, f32: bool, leads: list[tuple[str, str]], n: int, m: int) -> str:
    """Return the C wrapper of one _propagate export; it gives status, field, reason and a list."""
    t = "float" if f32 else "double"
    rname = name + ("_f32" if f32 else "")
    body, args, params = [], [], []
    for ctype, cname in leads:
        kind = {"int32_t": "pol", "uint32_t": "uint", "size_t": "size"}.get(ctype, "num")
        line, call = input_arg(kind, cname, f32=f32)
        body.append(line)
        args += call
        params.append("SEXP a_" + cname)
    params += ["SEXP a_nominal", "SEXP a_std_dev", "SEXP a_correlation"]
    body += [
        f"  const double *dn = prop_vec(a_nominal, {n});",
        f"  const double *ds = prop_vec(a_std_dev, {n});",
        (
            "  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, "
            f"{n * n});"
        ),
    ]
    if f32:
        body += [
            f"  float fn[{n}], fs[{n}], fc[{n * n}];",
            f"  for (int i = 0; i < {n}; i++) {{ fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }}",
            f"  if (dc) for (int i = 0; i < {n * n}; i++) fc[i] = (float)dc[i];",
        ]
        args += ["fn", "fs", "dc ? fc : NULL"]
    else:
        args += ["dn", "ds", "dc"]
    body += [
        f"  {t} ov[{m}] = {{0}}, os[{m}] = {{0}}, gr[{m * n}] = {{0}};",
        f"  int32_t on[{m}] = {{0}};",
        "  rm_thinfilm_error_detail detail;",
        "  memset(&detail, 0, sizeof detail);",
    ]
    args += ["ov", "os", "on", "gr", "&detail"]
    body.append(
        "  int32_t status = "
        f"rm_thinfilm_{name}_propagate{'_f32' if f32 else ''}({', '.join(args)});"
    )
    if f32:
        body += [
            f"  double dov[{m}], dos[{m}], dgr[{m * n}];",
            f"  for (int i = 0; i < {m}; i++) {{ dov[i] = ov[i]; dos[i] = os[i]; }}",
            f"  for (int i = 0; i < {m * n}; i++) dgr[i] = gr[i];",
        ]
        call = f"mk_u(dov, dos, on, dgr, {m}, {n})"
    else:
        call = f"mk_u(ov, os, on, gr, {m}, {n})"
    body.append(f"  return finish(status, &detail, status == 0 ? {call} : R_NilValue);")
    return f"static SEXP u_{rname}({', '.join(params)}) {{\n" + "\n".join(body) + "\n}\n"


def rkind(kind: str, cname: str, leads: set[str]) -> str:
    """Return the one-letter kind of an R argument.

    P/U/R lead, T real, C complex, L layer, A array.
    """
    if cname in leads:
        return {"pol": "P", "uint": "U", "size": "U"}.get(kind, "R")
    return {"num": "T", "cplx": "C", "layer": "L"}.get(kind, "A")


def build(
    fn: tuple[str, bool, list[tuple[str, str]]],
    prop: dict[tuple[str, bool], tuple[list[tuple[str, str]], int, int]],
) -> tuple[str, str, str, int, str | None]:
    """Return (c_text, r_text, c_name, R argument count, propagate c_name) for one function."""
    name, f32, params = fn
    entry = prop.get((name, f32))
    lead_names = {c for _, c in entry[0]} if entry else set()
    kinds: list[str] = []
    rname = name + ("_f32" if f32 else "")
    cfun = "rm_thinfilm_" + rname
    body, args, rargs = [], [], []
    ins = params[:-2]  # the last two are out and detail
    out_t = params[-2][0]
    if (
        name in WIDE_OUTPUT
    ):  # the header declares a plain pointer; the C library writes several numbers
        out_t = f"{'float' if f32 else 'double'} out[{WIDE_OUTPUT[name]}]"
    i = 0
    while i < len(ins):
        ctype, cname = ins[i]
        nxt = ins[i + 1][1] if i + 1 < len(ins) else ""
        if cname == "len":
            body.append(
                "  size_t len = spec_len(a_spectrum, a_x_weights, a_y_weights, a_z_weights);"
            )
            args.append("len")
            i += 1
            continue
        kind = classify(ctype, cname, nxt, f32=f32)
        line, call_args = input_arg(kind, cname, f32=f32)
        body.append(line)
        args += call_args
        rargs.append(cname)
        kinds.append(rkind(kind, cname, lead_names))
        i += 2 if kind == "layers" else 1  # skip layers_len
    cparams = ["SEXP a_" + r for r in rargs]
    decl, ret = output_arg(out_t, f32=f32)
    out_arg = "&out" if not out_t.endswith("]") else "out"
    if name in PER_LAYER_OUTPUT:
        t = "float" if f32 else "double"
        decl = f"  {t} *out = ({t} *)R_alloc(n_layers ? n_layers : 1, sizeof({t}));"
        ret = f"mk_vector_{'f' if f32 else 'd'}(out, (int)n_layers)"
        out_arg = "out"
    args.extend((out_arg, "&detail"))
    text = [
        f"static SEXP w_{rname}({', '.join(cparams)}) {{",
        *body,
        decl,
        "  rm_thinfilm_error_detail detail;",
        "  memset(&detail, 0, sizeof detail);",
        f"  int32_t status = {cfun}({', '.join(args)});",
        f"  return finish(status, &detail, status == 0 ? {ret} : R_NilValue);",
        "}",
        "",
    ]
    rcode = [f"{rname} <- function({', '.join(rargs)}) {{"]
    conv = [f".polarization({r})" if r == "polarization" else r for r in rargs]
    plain = f".rm_result(.Call(C_{rname}, {', '.join(conv)}))"
    out_kind = (
        "C"
        if out_t.endswith("*") and "complex" in out_t
        else (out_t[-2] if out_t.endswith("]") else "T")
    )
    can = entry is not None and "A" not in kinds
    watch = [r for r, k in zip(rargs, kinds, strict=True) if k not in "PU"]
    pname = f"C_{rname}_propagate" if can else "NULL"
    rcode.extend(
        (
            f"  if ({' || '.join(f'.rm_may({r})' for r in watch)})",
            f'    return(.rm_object("{name}", function() {plain}, {pname},',
            f'      "{" ".join(kinds)}", c({", ".join(chr(34) + r + chr(34) for r in rargs)}),',
            f'      list({", ".join(conv)}), "{out_kind}"))',
            f"  {plain}",
            "}",
        )
    )
    ctext = "\n".join(text)
    if can and entry is not None:
        leads, n_in, n_out = entry
        ctext += "\n" + build_propagate(name, f32=f32, leads=leads, n=n_in, m=n_out)
    return ctext, "\n".join(rcode), rname, len(rargs), (rname + "_propagate") if can else None


def main() -> None:
    """Generate the R binding files, or check that they are current."""
    fns = parse()
    prop = parse_propagate()
    c_parts, r_parts, names, pnames = [], [], [], []
    for fn in fns:
        c, r, rname, n, pname = build(fn, prop)
        c_parts.append(c)
        r_parts.append(r)
        names.append((rname, n))
        if pname:
            pnames.append((pname, len(prop[(fn[0], fn[1])][0]) + 3))
    c_head = (ROOT / "r/tools/c_head.c").read_text()
    table = ",\n".join(
        [f'  {{"{n}", (DL_FUNC)&w_{n}, {k}}}' for n, k in names]
        + [f'  {{"{n}", (DL_FUNC)&u_{n[: -len("_propagate")]}, {k}}}' for n, k in pnames]
    )
    c_text = (
        c_head
        + "\n".join(c_parts)
        + "\nstatic const R_CallMethodDef call_methods[] = {\n"
        + table
        + ',\n  {"thinfilm_version", (DL_FUNC)&w_version, 0},\n'
        '  {"error_kind_name", (DL_FUNC)&w_error_kind_name, 1},\n'
        '  {"uncertain_note_text", (DL_FUNC)&w_note_text, 1},\n'
        "  {NULL, NULL, 0}\n};\n\n"
        "void R_init_ricemaththinfilm(DllInfo *dll) {\n"
        "  R_registerRoutines(dll, NULL, call_methods, NULL, NULL);\n"
        "  R_useDynamicSymbols(dll, FALSE);\n}\n"
    )
    r_head = (ROOT / "r/tools/r_head.R").read_text()
    r_text = r_head + "\n\n".join(r_parts) + "\n"
    exports = sorted([n for n, _ in names] + ["thinfilm_version", "error_kind_name"])
    ns = (
        "# Written by r/tools/gen_r.py\n"
        'useDynLib(ricemaththinfilm, .registration = TRUE, .fixes = "C_")\n'
        "S3method(print, ricemath_uncertain_result)\n" + "".join(f"export({e})\n" for e in exports)
    )
    files = {
        ROOT / "r/src/wrappers.c": c_text,
        ROOT / "r/R/functions.R": r_text,
        ROOT / "r/NAMESPACE": ns,
        ROOT / "r/tests/testthat/names.txt": "".join(f"{n}\n" for n, _ in names),
    }
    if "--check" in sys.argv:
        stale = [str(p) for p, t in files.items() if not p.exists() or p.read_text() != t]
        if stale:
            print("stale:", *stale)
            sys.exit(1)
        print("r files current")
        return
    for p, t in files.items():
        p.write_text(t)
    print(f"{len(names)} functions")


if __name__ == "__main__":
    main()
