"""Write the Fortran uncertainty files.

Inputs: capi/include/ricemath_thinfilm_uncertain.h (the _propagate exports) and
fortran/src/ricemath_thinfilm.f90 (the plain procedures). Run from the repository root:
    python3 fortran/gen/gen_uncertain.py
Output:
    fortran/src/ricemath_thinfilm_uncertain_c.f90   bind(C) interfaces of the _propagate exports
    fortran/src/ricemath_thinfilm_uncertain.f90     type measured and one generic name per function
    fortran/test/uncertain_dispatch.f90             a name table for the reference-table test
The plain module is not changed. Arrays of samples and colour triples are outside the scope.
"""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
HDR = (ROOT / "capi/include/ricemath_thinfilm_uncertain.h").read_text()
PLAIN = (ROOT / "fortran/src/ricemath_thinfilm.f90").read_text()
BANNER = "! Written by fortran/gen/gen_uncertain.py. Do not edit by hand.\n"

# C side: name -> (lead declaration or None, n_in, n_out)
cfuncs = {}
for m in re.finditer(
    r"/\*[^*]*n_in=(\d+), n_out=(\d+)\. \*/\s*int32_t rm_thinfilm_(\w+?)_propagate\((.*?)\);", HDR
):
    n_in, n_out, name, args = int(m.group(1)), int(m.group(2)), m.group(3), m.group(4)
    first = args.split(",")[0].strip()
    lead = None if first.startswith("const double") else first
    cfuncs[name] = (lead, n_in, n_out)

# Fortran side: name -> list of (name, declaration type, dimension text)
plain = {}
for m in re.finditer(
    r"  function thinfilm_(\w+)\(([^)]*)\) result\(status\)\n(.*?)end function", PLAIN, re.DOTALL
):
    decls = []
    for raw_line in m.group(3).split("\n"):
        line = raw_line.strip()
        if "intent" in line and "::" in line:
            t, n = [p.strip() for p in line.split("::")]
            decls.append((n, t))
    plain[m.group(1)] = decls


def wrap(items: list[str], first: str, rest: str, sep: str = ", ", width: int = 88) -> str:
    """Join items with a continuation mark so that no line is longer than width."""
    out, cur = [], first
    for i, it in enumerate(items):
        tok = it + (sep.rstrip() if i < len(items) - 1 else "")
        if len(cur) + len(tok) + 1 > width and cur.strip():
            out.append(cur.rstrip() + " &")
            cur = rest + tok + " "
        else:
            cur += tok + " "
    out.append(cur.rstrip())
    return "\n".join(out)


funcs = []
for name, (lead, n_in, n_out) in cfuncs.items():
    if name not in plain:
        msg = f"no plain Fortran procedure for {name}"
        raise SystemExit(msg)
    inputs = []  # (arg, kind)
    out_kind = None
    # decl keys carry the dimension, e.g. out(2)
    for key, t in plain[name]:
        base = key.split("(")[0]
        if base == "detail":
            continue
        if base == "out":
            if "(" in key:
                dim = re.search(r"\((\d+)\)", key)
                assert dim
                out_kind = ("array", int(dim.group(1)))
            elif t.startswith("complex"):
                out_kind = ("complex", 2)
            else:
                out_kind = ("real", 1)
            continue
        if "(" in key:
            msg = f"{name}: array input {key} is outside the scope"
            raise SystemExit(msg)
        if base in ("polarization", "pairs"):
            kind = "exact_int"
        elif base == "order":
            kind = "exact_real"
        elif t.startswith("complex"):
            kind = "complex"
        elif t.startswith("type(rm_layer)"):
            kind = "layer"
        else:
            kind = "real"
        inputs.append((base, kind))
    flat = []
    for base, kind in inputs:
        if kind == "real":
            flat.append((base, base))
        elif kind == "complex":
            flat += [(base, f"{base}%re"), (base, f"{base}%im")]
        elif kind == "layer":
            flat += [
                (base, f"{base}%index%re"),
                (base, f"{base}%index%im"),
                (base, f"{base}%thickness"),
            ]
    assert len(flat) == n_in, (name, len(flat), n_in)
    assert out_kind is not None, (name, out_kind, n_out)
    assert out_kind[1] == n_out, (name, out_kind, n_out)
    funcs.append(
        {
            "name": name,
            "lead": lead,
            "n_in": n_in,
            "n_out": n_out,
            "inputs": inputs,
            "out": out_kind,
            "flat": flat,
        }
    )

# ---------------------------------------------------------------- C interfaces
c = [
    BANNER + "module ricemath_thinfilm_uncertain_c",
    "  use, intrinsic :: iso_c_binding",
    "  use ricemath_thinfilm_c, only: rm_error_detail",
    "  implicit none",
    "  private",
    "",
    "  public :: rm_thinfilm_uncertain_note_text",
    "",
]
c.append("  public :: " + ", &\n      ".join(f"rm_thinfilm_{f['name']}_propagate" for f in funcs))
c += [
    "",
    "  interface",
    "    function rm_thinfilm_uncertain_note_text(note) result(text) &",
    "        bind(C, name='rm_thinfilm_uncertain_note_text')",
    "      import :: c_int32_t, c_ptr",
    "      integer(c_int32_t), value :: note",
    "      type(c_ptr) :: text",
    "    end function rm_thinfilm_uncertain_note_text",
    "",
]
for f in funcs:
    n = f["name"]
    lead = f["lead"]
    args = ([lead.split()[-1]] if lead else []) + [
        "value",
        "std_dev",
        "correlation",
        "out_value",
        "out_std_dev",
        "out_note",
        "gradient",
        "detail",
    ]
    c.extend(
        (
            f"    function rm_thinfilm_{n}_propagate( &",
            wrap(args, "        ", "        ") + ") result(status) &",
            f"        bind(C, name='rm_thinfilm_{n}_propagate')",
        )
    )
    c.append("      import :: c_int32_t, c_double, c_ptr, rm_error_detail")
    if lead:
        ty = lead.split()[0]
        d = {
            "int32_t": "integer(c_int32_t)",
            "uint32_t": "integer(c_int32_t)",
            "double": "real(c_double)",
        }[ty]
        c.append(f"      {d}, value :: {lead.split()[-1]}")
    c += [
        "      real(c_double), intent(in) :: value(*), std_dev(*)",
        "      type(c_ptr), value :: correlation",
        "      real(c_double), intent(out) :: out_value(*), out_std_dev(*)",
        "      integer(c_int32_t), intent(out) :: out_note(*)",
        "      type(c_ptr), value :: gradient",
        "      type(rm_error_detail), intent(out) :: detail",
        "      integer(c_int32_t) :: status",
        f"    end function rm_thinfilm_{n}_propagate",
        "",
    ]
c += ["  end interface", "end module ricemath_thinfilm_uncertain_c", ""]
(ROOT / "fortran/src/ricemath_thinfilm_uncertain_c.f90").write_text("\n".join(c))

# ---------------------------------------------------------------- the module
public_plain = []
for m in re.finditer(r"public :: ((?:[^\n&]*&\n)*[^\n]*)", PLAIN):
    public_plain += [p.strip() for p in m.group(1).replace("&", " ").split(",") if p.strip()]
scoped = {f"thinfilm_{f['name']}" for f in funcs}
plain_public = [p for p in public_plain if p not in scoped]

INTRO = "! Numbers with uncertainty. A plain call does not change. Use this module instead of"
HEAD = f"""{BANNER}{INTRO}
! ricemath_thinfilm to call each in-scope function with `measured` inputs: the generic name is the
! plain name, and the plain procedure is one specific of that generic.
module ricemath_thinfilm_uncertain
  use, intrinsic :: iso_c_binding
  use ricemath_thinfilm
  use ricemath_thinfilm_uncertain_c
  implicit none
  private

  integer, parameter, public :: RM_BAD_STD_DEV = 6
  integer, parameter, public :: RM_BAD_CORRELATION = 7
  integer, parameter, public :: RM_UNAVAILABLE = 8
  integer, parameter, public :: RM_NOTE_NONE = 0
  integer, parameter, public :: RM_NOTE_NEAR_LIMIT = 1
  integer, parameter, public :: RM_NOTE_UNAVAILABLE = 2

  !> One number with its standard deviation. The note is empty, or it holds the text
  !> "near_limit" or "unavailable" and the name of the input.
  type, public :: measured
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
    integer :: note_code = 0
    character(len=160) :: note = ' '
  end type measured

  type, public :: measured_complex
    type(measured) :: re
    type(measured) :: im
  end type measured_complex

  type, public :: measured_layer
    type(measured_complex) :: index
    type(measured) :: thickness
  end type measured_layer

  interface thinfilm_note_text
    module procedure note_text_real, note_text_complex
  end interface thinfilm_note_text

  public :: thinfilm_note_text
  public :: {", ".join(plain_public[:6])}, &
      {", ".join(plain_public[6:])}

"""
body = [HEAD, wrap([f"thinfilm_{f['name']}" for f in funcs], "  public :: ", "      ") + "\n"]
for f in funcs:
    n = f"thinfilm_{f['name']}"
    body.append(f"  interface {n}\n    module procedure {n}, {n}_measured\n  end interface {n}\n")
body.extend(
    (
        "\ncontains\n",
        """  function c_text(code) result(text)
    integer, intent(in) :: code
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: p(:)
    type(c_ptr) :: q
    integer :: i
    q = rm_thinfilm_uncertain_note_text(int(code, c_int32_t))
    call c_f_pointer(q, p, [256])
    i = 1
    do while (i < 256)
      if (p(i) == c_null_char) exit
      i = i + 1
    end do
    allocate (character(len=i - 1) :: text)
    text = transfer(p(1:i - 1), text)
  end function c_text

  subroutine fill(m, val, sd, code, names)
    type(measured), intent(inout) :: m
    real(c_double), intent(in) :: val, sd
    integer(c_int32_t), intent(in) :: code
    character(len=32), intent(in) :: names(:)
    integer :: pos
    m%value = val
    m%std_dev = sd
    m%note_code = int(code)
    m%note = ' '
    if (code == 0) return
    pos = int(code) / 256
    m%note = c_text(iand(int(code), 255))
    if (pos >= 1 .and. pos <= size(names)) then
      m%note = trim(m%note) // ' [input: ' // trim(names(pos)) // ']'
    end if
  end subroutine fill

  function note_text_real(m) result(text)
    type(measured), intent(in) :: m
    character(len=:), allocatable :: text
    text = trim(m%note)
  end function note_text_real

  function note_text_complex(m) result(text)
    type(measured_complex), intent(in) :: m
    character(len=:), allocatable :: text
    if (m%re%note_code /= 0) then
      text = trim(m%re%note)
    else
      text = trim(m%im%note)
    end if
  end function note_text_complex

""",
    )
)


def flat_expr(f: dict, field: str) -> list[str]:
    """Return the component expressions of one field of the flat inputs."""
    return [f"{e}%{field}" for _, e in f["flat"]]


for f in funcs:
    n = f["name"]
    ni, no = f["n_in"], f["n_out"]
    argnames = [b for b, _ in f["inputs"]]
    types = {
        "real": "type(measured), intent(in)",
        "complex": "type(measured_complex), intent(in)",
        "layer": "type(measured_layer), intent(in)",
        "exact_int": "integer, intent(in)",
        "exact_real": "real(c_double), intent(in)",
    }
    s = [f"  function thinfilm_{n}_measured("]
    sig = [*argnames, "out", "detail", "correlation", "gradient"]
    s[0] += "&\n" + wrap(sig, "      ", "      ") + ") result(status)"
    for b, k in f["inputs"]:
        s.append(f"    {types[k]} :: {b}")
    ok = f["out"]
    if ok[0] == "real":
        s.append("    type(measured), intent(inout) :: out")
    elif ok[0] == "complex":
        s.append("    type(measured_complex), intent(inout) :: out")
    else:
        s.append(f"    type(measured), intent(inout) :: out({ok[1]})")
    s += [
        "    type(rm_error_detail), intent(out), optional :: detail",
        "    real(c_double), intent(in), optional :: correlation(:, :)",
        "    real(c_double), intent(out), optional :: gradient(:, :)",
        "    integer :: status",
        f"    integer, parameter :: n_in = {ni}, n_out = {no}",
    ]
    names = [e.replace("%", ".") for _, e in f["flat"]]
    s.append(
        wrap(
            [f"'{x}'" for x in names],
            "    character(len=32), parameter :: names(n_in) = [character(len=32) :: ",
            "        ",
        )
        + "]"
    )
    s += [
        (
            "    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), "
            "os(n_out), g(n_in, n_out)"
        ),
        "    integer(c_int32_t) :: nt(n_out)",
        "    type(rm_error_detail) :: d",
        "    if (present(correlation)) then",
        "      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then",
        "        status = RM_BAD_CORRELATION",
        "        return",
        "      end if",
        "    end if",
        "    if (present(gradient)) then",
        "      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then",
        "        status = RM_INVALID_INPUT",
        "        return",
        "      end if",
        "    end if",
    ]
    s.extend(
        (
            wrap(flat_expr(f, "value"), "    v = [", "        ") + "]",
            wrap(flat_expr(f, "std_dev"), "    s = [", "        ") + "]",
        )
    )
    leadarg = ""
    if f["lead"]:
        lname = f["lead"].split()[-1]
        leadarg = f"int({lname}, c_int32_t), " if f["lead"].split()[0] != "double" else f"{lname}, "
    cargs = leadarg + "v, s, {corr}, ov, os, nt, c_loc(g), d"
    corr_arg = "merge(c_loc(c), c_null_ptr, present(correlation))"
    s += [
        "    if (present(correlation)) c = transpose(correlation)",
        (f"    status = int(rm_thinfilm_{n}_propagate({cargs.format(corr=corr_arg)}))"),
        "    if (present(detail)) detail = d",
        "    if (status /= 0) return",
    ]
    if ok[0] == "real":
        s.append("    call fill(out, ov(1), os(1), nt(1), names)")
    elif ok[0] == "complex":
        s += [
            "    call fill(out%re, ov(1), os(1), nt(1), names)",
            "    call fill(out%im, ov(2), os(2), nt(2), names)",
        ]
    else:
        s += [
            f"    call fill(out({i}), ov({i}), os({i}), nt({i}), names)"
            for i in range(1, ok[1] + 1)
        ]
    s += [
        "    if (present(gradient)) gradient = transpose(g)",
        f"  end function thinfilm_{n}_measured",
        "",
    ]
    body.append("\n".join(s))
body.append("end module ricemath_thinfilm_uncertain\n")
(ROOT / "fortran/src/ricemath_thinfilm_uncertain.f90").write_text("\n".join(body))

# ---------------------------------------------------------------- the test dispatch
t = [
    BANNER + "! Test support: call the generic name of a function with inputs from flat arrays.",
    "module uncertain_dispatch",
    "  use, intrinsic :: iso_c_binding",
    "  use ricemath_thinfilm_uncertain",
    "  implicit none",
    "contains",
    "",
    "  subroutine call_by_name(name, lead, v, u, rho, ov, os, grad, status, bits, found)",
    "    character(len=*), intent(in) :: name",
    "    real(c_double), intent(in) :: lead, v(:), u(:), rho",
    "    real(c_double), intent(out) :: ov(:), os(:), grad(:, :)",
    "    integer, intent(out) :: status",
    "    logical, intent(out) :: bits",
    "    logical, intent(out) :: found",
    "    real(c_double) :: r(8, 8)",
    "    integer :: i, j",
    "    found = .true.",
    "    status = -1",
    "    bits = .false.",
    "    do i = 1, 8",
    "      do j = 1, 8",
    "        r(i, j) = merge(1.0_c_double, rho, i == j)",
    "      end do",
    "    end do",
    "    select case (name)",
]
for f in funcs:
    n = f["name"]
    ni, no = f["n_in"], f["n_out"]
    t.append(f"    case ('{n}')")
    t.append("      block")
    k = 0
    actual, pl = [], []
    for _b, kind in f["inputs"]:
        if kind == "exact_int":
            actual.append("int(lead)")
            pl.append("int(lead)")
        elif kind == "exact_real":
            actual.append("lead")
            pl.append("lead")
        elif kind == "real":
            k += 1
            actual.append(f"measured(v({k}), u({k}))")
            pl.append(f"v({k})")
        elif kind == "complex":
            pl.append(f"cmplx(v({k + 1}), v({k + 2}), c_double)")
            actual.append(
                f"measured_complex(measured(v({k + 1}), u({k + 1})), measured(v({k + 2}), "
                f"u({k + 2})))"
            )
            k += 2
        else:
            pl.append(f"rm_layer(cmplx(v({k + 1}), v({k + 2}), c_double), v({k + 3}))")
            actual.append(
                f"measured_layer(measured_complex(measured(v({k + 1}), u({k + 1})), "
                f"measured(v({k + 2}), u({k + 2}))), measured(v({k + 3}), u({k + 3})))"
            )
            k += 3
    ok = f["out"]
    if ok[0] == "real":
        t.append("        type(measured) :: o")
    elif ok[0] == "complex":
        t.append("        type(measured_complex) :: o")
    else:
        t.append(f"        type(measured) :: o({ok[1]})")
    t.append(f"        real(c_double) :: gl({no}, {ni})")
    pty = {"real": "real(c_double) :: p", "complex": "complex(c_double) :: p"}.get(
        ok[0], f"real(c_double) :: p({ok[1]})"
    )
    t.append("        " + pty)
    t.append("        integer :: ps")
    t.append(
        wrap(
            [*actual, "o", f"correlation=r(1:{ni}, 1:{ni})", "gradient=gl"],
            f"        status = thinfilm_{n}(",
            "            ",
        )
        + ")"
    )
    t.append(wrap([*pl, "p"], f"        ps = thinfilm_{n}(", "            ") + ")")
    t.append("        if (status == 0) then")
    if ok[0] == "real":
        t += ["          ov(1) = o%value", "          os(1) = o%std_dev"]
    elif ok[0] == "complex":
        t += [
            "          ov(1) = o%re%value",
            "          os(1) = o%re%std_dev",
            "          ov(2) = o%im%value",
            "          os(2) = o%im%std_dev",
        ]
    else:
        for i in range(1, ok[1] + 1):
            t += [f"          ov({i}) = o({i})%value", f"          os({i}) = o({i})%std_dev"]
    if ok[0] == "real":
        t.append(
            "          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, "
            "1_c_int64_t)"
        )
    elif ok[0] == "complex":
        t.append(
            "          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == "
            "transfer(real(p), 1_c_int64_t) &"
        )
        t.append(
            "              .and. transfer(ov(2), 1_c_int64_t) == transfer(aimag(p), 1_c_int64_t)"
        )
    else:
        t.append(
            "          bits = ps == 0 .and. all([(transfer(ov(i), 1_c_int64_t) == "
            "transfer(p(i), 1_c_int64_t), &"
        )
        t.append(f"              i = 1, {ok[1]})])")
    t += [f"          grad(1:{no}, 1:{ni}) = gl", "        end if", "      end block"]
t += [
    "    case default",
    "      found = .false.",
    "    end select",
    "  end subroutine call_by_name",
    "",
    "end module uncertain_dispatch",
    "",
]
(ROOT / "fortran/test/uncertain_dispatch.f90").write_text("\n".join(t))
print(len(funcs), "functions")
