"""Write fortran/src/ricemath_thinfilm_c.f90 and fortran/src/ricemath_thinfilm.f90.

Input: capi/include/ricemath_thinfilm.h only. Run from the repository root:
    python3 fortran/gen/gen_binding.py
The double precision functions get a Fortran wrapper. The f32 functions of the header are not bound.
"""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
hdr = (ROOT / "capi/include/ricemath_thinfilm.h").read_text().splitlines()
fns = []
for line in hdr:
    m = re.match(r"int32_t (rm_thinfilm_(\w+))\((.*)\);", line)
    # The forms of this language come with its own task; other unknown types still fail.
    if m and m.group(2).endswith(("_ratio", "_i64")) and any(
            "rm_thinfilm_" + m.group(2).rsplit("_", 1)[0] + "(" in row for row in hdr):
        continue
    if m and not m.group(2).endswith("_f32"):
        fns.append((m.group(1), m.group(2), [a.strip() for a in m.group(3).split(",")]))


def wrap(text: str, indent: str) -> str:
    """Break a Fortran line at commas with a continuation mark."""
    out, cur = [], ""
    for tok in re.split(r"(?<=, )", text):
        if len(cur) + len(tok) > 90 and cur:
            out.append(cur.rstrip() + " &")
            cur = indent + "    " + tok
        else:
            cur += tok
    out.append(cur)
    return "\n".join(out)


RAW, WR, NAMES = [], [], []
for cname, name, args in fns:
    raw, wargs, call, decl = [], [], [], []
    for i, a in enumerate(args):
        m = re.match(r"(const )?(\w+)\s*(\*?)\s*(\w+)(\[(\d)\])?$", a)
        t, ptr, n, arr = m.group(2), m.group(3), m.group(4), m.group(6)
        nxt = args[i + 1] if i + 1 < len(args) else ""
        if n == "detail":
            raw.append((n, "type(rm_error_detail), intent(out) :: detail"))
            call.append("d")
        elif t in ("int32_t", "uint32_t"):
            raw.append((n, f"integer(c_int32_t), value :: {n}"))
            decl.append(f"integer, intent(in) :: {n}")
            call.append(f"int({n}, c_int32_t)")
            wargs.append(n)
        elif t == "size_t" and n in ("layers_len", "len"):
            raw.append((n, f"integer(c_size_t), value :: {n}"))
            size_of = "layers" if n == "layers_len" else "spectrum"
            call.append(f"int(size({size_of}), c_size_t)")
        elif t == "size_t":
            raw.append((n, f"integer(c_size_t), value :: {n}"))
            decl.append(f"integer, intent(in) :: {n}")
            call.append(f"int({n}, c_size_t)")
            wargs.append(n)
        elif t == "double" and arr:
            io = "out" if n == "out" else "in"
            raw.append((n, f"real(c_double), intent({io}) :: {n}({arr})"))
            decl.append(f"real(c_double), intent({io}) :: {n}({arr})")
            call.append(n)
            wargs.append(n)
        elif t == "double" and ptr:
            if n == "out":
                raw.append((n, f"real(c_double), intent(out) :: {n}"))
                decl.append(f"real(c_double), intent(out) :: {n}")
            else:
                raw.append((n, f"real(c_double), intent(in) :: {n}(*)"))
                decl.append(f"real(c_double), intent(in) :: {n}(:)")
            call.append(n)
            wargs.append(n)
        elif t == "double":
            raw.append((n, f"real(c_double), value :: {n}"))
            decl.append(f"real(c_double), intent(in) :: {n}")
            call.append(n)
            wargs.append(n)
        elif t == "rm_thinfilm_complex":
            io = "out" if n == "out" else "in"
            raw.append((n, f"complex(c_double), intent({io}) :: {n}"))
            decl.append(f"complex(c_double), intent({io}) :: {n}")
            call.append(n)
            wargs.append(n)
        elif t == "rm_thinfilm_layer":
            many = "layers_len" in nxt
            raw.append(
                (n, f"type(rm_layer), intent(in) :: {n}" + ("(*)" if many else ""))
            )
            decl.append(f"type(rm_layer), intent(in) :: {n}" + ("(:)" if many else ""))
            call.append(n)
            wargs.append(n)
        else:
            msg = f"unknown parameter {a}"
            raise SystemExit(msg)
    names = [r[0] for r in raw]
    r = wrap(f"    function {cname}({', '.join(names)}) &", "  ")
    r = (
        f"    function {cname}({', '.join(names)}) &\n"
        f'        bind(C, name="{cname}") result(status)\n'
    )
    r = r.replace(f"({', '.join(names)}) &", f"({', '.join(names)}) &")
    r += "      import\n" + "".join(f"      {d}\n" for _, d in raw)
    r += f"      integer(c_int32_t) :: status\n    end function {cname}\n"
    RAW.append(r)
    wn = f"thinfilm_{name}"
    NAMES.append(wn)
    w = wrap(f"  function {wn}({', '.join(wargs)}, detail) result(status)", "  ") + "\n"
    w += "".join(f"    {d}\n" for d in decl)
    w += "    type(rm_error_detail), intent(out), optional :: detail\n    integer :: status\n"
    w += "    type(rm_error_detail) :: d\n"
    if name == "tristimulus":
        w += (
            "    if (size(x_weights) /= size(spectrum) .or. size(y_weights) /= size(spectrum) &\n"
            "        .or. size(z_weights) /= size(spectrum)) then\n"
            "      status = RM_INVALID_INPUT\n"
            "      if (present(detail)) then\n"
            "        detail = rm_error_detail()\n"
            "        detail%code = RM_INVALID_INPUT\n"
            "      end if\n"
            "      return\n"
            "    end if\n"
        )
    w += wrap(f"    status = int({cname}({', '.join(call)}))", "    ") + "\n"
    w += f"    if (present(detail)) detail = d\n  end function {wn}\n"
    WR.append(w)

TYPES = """\
  integer, parameter, public :: RM_OK = 0
  integer, parameter, public :: RM_INVALID_INPUT = 1
  integer, parameter, public :: RM_NO_VALUE = 2
  integer, parameter, public :: RM_NULL_POINTER = 3
  integer, parameter, public :: RM_PANIC = 4
  integer, parameter, public :: RM_UNKNOWN_ERROR = 5
  integer, parameter, public :: RM_POLARIZATION_S = 0
  integer, parameter, public :: RM_POLARIZATION_P = 1
  integer, parameter, public :: RM_MAX_LAYERS = 64

  type, bind(C), public :: rm_error_detail
    integer(c_int32_t) :: code = 0
    integer(c_int32_t) :: set = 0
    integer(c_int64_t) :: expected = 0
    integer(c_int64_t) :: found = 0
    integer(c_int64_t) :: index = 0
    real(c_double) :: expected_value = 0
    real(c_double) :: found_value = 0
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type rm_error_detail

  type, bind(C), public :: rm_layer
    complex(c_double) :: index
    real(c_double) :: thickness
  end type rm_layer
"""
VERSION_RAW = """
    function rm_thinfilm_version() bind(C, name="rm_thinfilm_version") result(text)
      import :: c_ptr
      type(c_ptr) :: text
    end function rm_thinfilm_version
"""
GEN = (
    "! Written by fortran/gen/gen_binding.py from capi/include/ricemath_thinfilm.h. "
    "Do not edit by hand.\n"
)
(ROOT / "fortran/src/ricemath_thinfilm_c.f90").write_text(
    GEN
    + "module ricemath_thinfilm_c\n  use, intrinsic :: iso_c_binding\n"
    + "  implicit none\n  private\n\n"
    + TYPES
    + "\n  public :: "
    + ", ".join([c for c, _, _ in fns] + ["rm_thinfilm_version"]).replace(", ", ", &\n      ")
    + "\n\n  interface\n"
    + "\n".join(RAW)
    + VERSION_RAW
    + "  end interface\nend module ricemath_thinfilm_c\n"
)
(ROOT / "fortran/src/ricemath_thinfilm.f90").write_text(
    GEN
    + "module ricemath_thinfilm\n  use, intrinsic :: iso_c_binding\n  use ricemath_thinfilm_c\n"
    + "  implicit none\n  private\n\n"
    + "  public :: RM_OK, RM_INVALID_INPUT, RM_NO_VALUE, RM_NULL_POINTER, RM_PANIC, "
    + "RM_UNKNOWN_ERROR\n"
    + "  public :: RM_POLARIZATION_S, RM_POLARIZATION_P, RM_MAX_LAYERS, rm_error_detail, rm_layer\n"
    + "  public :: thinfilm_detail_text, thinfilm_version\n  public :: "
    + ", ".join(NAMES).replace(", ", ", &\n      ")
    + "\n\ncontains\n\n"
    + """\
  function thinfilm_detail_text(detail) result(text)
    type(rm_error_detail), intent(in) :: detail
    character(len=:), allocatable :: text
    integer :: i
    i = 1
    do while (i <= 128)
      if (detail%reason(i) == c_null_char) exit
      i = i + 1
    end do
    allocate (character(len=i - 1) :: text)
    text = transfer(detail%reason(1:i - 1), text)
  end function thinfilm_detail_text

  function thinfilm_version() result(text)
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: p(:)
    integer :: i
    call c_f_pointer(rm_thinfilm_version(), p, [64])
    i = 1
    do while (i < 64)
      if (p(i) == c_null_char) exit
      i = i + 1
    end do
    allocate (character(len=i - 1) :: text)
    text = transfer(p(1:i - 1), text)
  end function thinfilm_version

"""
    + "\n".join(WR)
    + "end module ricemath_thinfilm\n"
)
print(len(fns), "functions")
