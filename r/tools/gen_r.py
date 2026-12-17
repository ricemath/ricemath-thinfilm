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


def classify(ctype: str, cname: str, f32: bool, nxt: str) -> str:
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


def build(fn):
    """Return (c_text, r_text, c_name, rargs) for one function and precision."""
    name, f32, params = fn
    t = "float" if f32 else "double"
    cx = "rm_thinfilm_complex_f32" if f32 else "rm_thinfilm_complex"
    ly = "rm_thinfilm_layer_f32" if f32 else "rm_thinfilm_layer"
    rname = name + ("_f32" if f32 else "")
    cfun = "rm_thinfilm_" + rname
    body, args, rargs = [], [], []
    ins = params[:-2]  # the last two are out and detail
    out_t, out_n = params[-2]
    i = 0
    spectra = []
    while i < len(ins):
        ctype, cname = ins[i]
        nxt = ins[i + 1][1] if i + 1 < len(ins) else ""
        if cname == "len":
            body.append("  size_t len = spec_len(a_spectrum, a_x_weights, a_y_weights, a_z_weights);")
            args.append("len")
            i += 1
            continue
        kind = classify(ctype, cname, f32, nxt)
        a = "a_" + cname
        if kind == "spectrum":
            spectra.append(cname)
            body.append(f"  const {t} *v_{cname} = real_vec_{'f' if f32 else 'd'}({a});")
            args.append("v_" + cname)
            rargs.append(cname)
        elif kind == "layers":
            body.append(f"  {ly} *v_{cname}; size_t n_{cname} = layer_list_{'f' if f32 else 'd'}({a}, &v_{cname});")
            args += ["v_" + cname, "n_" + cname]
            rargs.append(cname)
            i += 1  # skip layers_len
        elif kind == "layer":
            body.append(f"  {ly} v_{cname}; one_layer_{'f' if f32 else 'd'}({a}, &v_{cname});")
            args.append("&v_" + cname)
            rargs.append(cname)
        elif kind == "cplx":
            body.append(f"  {cx} v_{cname}; one_complex_{'f' if f32 else 'd'}({a}, &v_{cname});")
            args.append("&v_" + cname)
            rargs.append(cname)
        elif kind == "vec3":
            body.append(f"  {t} v_{cname}[3]; vec3_{'f' if f32 else 'd'}({a}, v_{cname});")
            args.append("v_" + cname)
            rargs.append(cname)
        elif kind == "pol":
            body.append(f"  int32_t v_{cname} = (int32_t)integer_arg({a}, 2147483647.0);")
            args.append("v_" + cname)
            rargs.append(cname)
        elif kind == "uint":
            body.append(f"  uint32_t v_{cname} = (uint32_t)integer_arg({a}, 4294967295.0);")
            args.append("v_" + cname)
            rargs.append(cname)
        elif kind == "size":
            body.append(f"  size_t v_{cname} = (size_t)integer_arg({a}, 9007199254740992.0);")
            args.append("v_" + cname)
            rargs.append(cname)
        else:
            body.append(f"  {t} v_{cname} = ({t})number_arg({a});")
            args.append("v_" + cname)
            rargs.append(cname)
        i += 1
    cparams = ["SEXP a_" + r for r in rargs]
    if out_t == f"{cx} *":
        decl = f"  {cx} out = {{0, 0}};"
        ret = "mk_complex(out.re, out.im)"
        args.append("&out")
    elif out_t.endswith("*"):
        decl = f"  {t} out = 0;"
        ret = "ScalarReal((double)out)"
        args.append("&out")
    else:
        n = int(out_t[-2])
        decl = f"  {t} out[{n}] = {{0}};"
        ret = f"mk_vector_{'f' if f32 else 'd'}(out, {n})"
        args.append("out")
    args.append("&detail")
    text = [f"static SEXP w_{rname}({', '.join(cparams)}) {{", *body, decl,
            "  rm_thinfilm_error_detail detail;", "  memset(&detail, 0, sizeof detail);",
            f"  int32_t status = {cfun}({', '.join(args)});",
            f"  return finish(status, &detail, status == 0 ? {ret} : R_NilValue);", "}", ""]
    rcode = [f"{rname} <- function({', '.join(rargs)}) {{"]
    conv = [f".polarization({r})" if r == "polarization" else r for r in rargs]
    rcode.append(f"  .rm_result(.Call(C_{rname}, {', '.join(conv)}))")
    rcode.append("}")
    return "\n".join(text), "\n".join(rcode), rname, len(rargs), rargs


def main():
    fns = parse()
    c_parts, r_parts, names = [], [], []
    for fn in fns:
        c, r, rname, n, rargs = build(fn)
        c_parts.append(c)
        r_parts.append(r)
        names.append((rname, n))
    c_head = (ROOT / "r/tools/c_head.c").read_text()
    table = ",\n".join(f'  {{"{n}", (DL_FUNC)&w_{n}, {k}}}' for n, k in names)
    c_text = (c_head + "\n".join(c_parts)
              + "\nstatic const R_CallMethodDef call_methods[] = {\n" + table
              + ",\n  {\"thinfilm_version\", (DL_FUNC)&w_version, 0},\n"
              "  {\"error_kind_name\", (DL_FUNC)&w_error_kind_name, 1},\n"
              "  {NULL, NULL, 0}\n};\n\n"
              "void R_init_ricemaththinfilm(DllInfo *dll) {\n"
              "  R_registerRoutines(dll, NULL, call_methods, NULL, NULL);\n"
              "  R_useDynamicSymbols(dll, FALSE);\n}\n")
    r_head = (ROOT / "r/tools/r_head.R").read_text()
    r_text = r_head + "\n\n".join(r_parts) + "\n"
    exports = sorted([n for n, _ in names] + ["thinfilm_version", "error_kind_name"])
    ns = ("# Written by r/tools/gen_r.py\nuseDynLib(ricemaththinfilm, .registration = TRUE, .fixes = \"C_\")\n"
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
