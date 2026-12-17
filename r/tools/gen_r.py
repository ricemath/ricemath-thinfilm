"""Write r/src/wrappers.c, r/R/functions.R and r/NAMESPACE from capi/include/ricemath_thinfilm.h.

Run from the repository root: python3 -I r/tools/gen_r.py [--check]
With --check the files are not written; the exit code says whether they are current.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
HEADER = ROOT / "capi/include/ricemath_thinfilm.h"
SKIP = {"error_kind", "error_kind_name", "version"}
DECL = re.compile(r"^int32_t (rm_thinfilm_\w+)\((.*)\);$", re.MULTILINE)


def parse() -> list[tuple[str, bool, list[tuple[str, str]]]]:
    """Return a list of (name, is_f32, [(ctype, cname)]) for each status-returning function."""
    out = []
    for m in DECL.finditer(HEADER.read_text()):
        full, params = m.group(1), m.group(2)
        name = full[len("rm_thinfilm_"):]
        if name in SKIP:
            continue
        f32 = name.endswith("_f32")
        plist = []
        for raw in params.split(", "):
            mm = re.match(r"^(.*?)\s*(\*?)(\w+)(\[\d\])?$", raw.strip())
            ctype = (mm.group(1) + (" *" if mm.group(2) else "") + (mm.group(4) or "")).strip()
            plist.append((ctype, mm.group(3)))
        out.append((name[:-4] if f32 else name, f32, plist))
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


def build(fn: tuple[str, bool, list[tuple[str, str]]]) -> tuple[str, str, str, int]:
    """Return (c_text, r_text, c_name, number of R arguments) for one function and precision."""
    name, f32, params = fn
    rname = name + ("_f32" if f32 else "")
    cfun = "rm_thinfilm_" + rname
    body, args, rargs = [], [], []
    ins = params[:-2]  # the last two are out and detail
    out_t = params[-2][0]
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
        i += 2 if kind == "layers" else 1  # skip layers_len
    cparams = ["SEXP a_" + r for r in rargs]
    decl, ret = output_arg(out_t, f32=f32)
    args.append("&out" if not out_t.endswith("]") else "out")
    args.append("&detail")
    text = [f"static SEXP w_{rname}({', '.join(cparams)}) {{", *body, decl,
            "  rm_thinfilm_error_detail detail;", "  memset(&detail, 0, sizeof detail);",
            f"  int32_t status = {cfun}({', '.join(args)});",
            f"  return finish(status, &detail, status == 0 ? {ret} : R_NilValue);", "}", ""]
    rcode = [f"{rname} <- function({', '.join(rargs)}) {{"]
    conv = [f".polarization({r})" if r == "polarization" else r for r in rargs]
    rcode.append(f"  .rm_result(.Call(C_{rname}, {', '.join(conv)}))")
    rcode.append("}")
    return "\n".join(text), "\n".join(rcode), rname, len(rargs)


def main() -> None:
    """Generate the R binding files, or check that they are current."""
    fns = parse()
    c_parts, r_parts, names = [], [], []
    for fn in fns:
        c, r, rname, n = build(fn)
        c_parts.append(c)
        r_parts.append(r)
        names.append((rname, n))
    c_head = (ROOT / "r/tools/c_head.c").read_text()
    table = ",\n".join(f'  {{"{n}", (DL_FUNC)&w_{n}, {k}}}' for n, k in names)
    c_text = (c_head + "\n".join(c_parts)
              + "\nstatic const R_CallMethodDef call_methods[] = {\n" + table
              + ',\n  {"thinfilm_version", (DL_FUNC)&w_version, 0},\n'
              '  {"error_kind_name", (DL_FUNC)&w_error_kind_name, 1},\n'
              "  {NULL, NULL, 0}\n};\n\n"
              "void R_init_ricemaththinfilm(DllInfo *dll) {\n"
              "  R_registerRoutines(dll, NULL, call_methods, NULL, NULL);\n"
              "  R_useDynamicSymbols(dll, FALSE);\n}\n")
    r_head = (ROOT / "r/tools/r_head.R").read_text()
    r_text = r_head + "\n\n".join(r_parts) + "\n"
    exports = sorted([n for n, _ in names] + ["thinfilm_version", "error_kind_name"])
    ns = ('# Written by r/tools/gen_r.py\n'
          'useDynLib(ricemaththinfilm, .registration = TRUE, .fixes = "C_")\n'
          + "".join(f"export({e})\n" for e in exports))
    files = {ROOT / "r/src/wrappers.c": c_text, ROOT / "r/R/functions.R": r_text,
             ROOT / "r/NAMESPACE": ns,
             ROOT / "r/tests/testthat/names.txt": "".join(f"{n}\n" for n, _ in names)}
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
