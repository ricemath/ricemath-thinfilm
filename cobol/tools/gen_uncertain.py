"""Write the COBOL uncertainty copybook entries and the case file of the reference table.

Usage:
    python3 -I cobol/tools/gen_uncertain.py                 write cobol/copy/RMTHIN-UNCERTAIN.cpy
    python3 -I cobol/tools/gen_uncertain.py CASES_OUT       also write the cases of tests/data/uncertain_reference.tsv

The entries come from the _propagate exports of capi/include/ricemath_thinfilm_uncertain.h.
COBOL passes arrays by reference, so each entry names the _propagate function. The case file has
one text line per table row, with every number in fixed notation, for cobol/tests/check_uncertain.cob.
"""

from __future__ import annotations

import re
import sys
from decimal import Decimal
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
HDR = (ROOT / "capi/include/ricemath_thinfilm_uncertain.h").read_text()
TABLE = ROOT / "tests/data/uncertain_reference.tsv"
OUT = ROOT / "cobol/copy/RMTHIN-UNCERTAIN.cpy"
BANNER = "      * Written by cobol/tools/gen_uncertain.py from the _propagate exports. Do not edit by hand.\n"
LEAD = {"int32_t polarization": 1, "uint32_t pairs": 2, "double order": 3}


def functions() -> list[tuple[str, int, int, int]]:
    """Return (name, n_in, n_out, lead kind) for each _propagate export of double precision."""
    out = []
    pattern = (
        r"/\*[^*]*n_in=(\d+), n_out=(\d+)\. \*/\s*"
        r"int32_t rm_thinfilm_(\w+?)_propagate\((.*?)\);"
    )
    for m in re.finditer(pattern, HDR):
        first = m.group(4).split(",")[0].strip()
        lead = 0 if first.startswith("const double") else LEAD[first]
        out.append((m.group(3), int(m.group(1)), int(m.group(2)), lead))
    return out


def copybook(funcs: list[tuple[str, int, int, int]]) -> str:
    """The text of cobol/copy/RMTHIN-UNCERTAIN.cpy."""
    text = [
        BANNER,
        "      * One group per function. MOVE the group to RM-U-ENTRY (RMTHIN-UCALL), then\n",
        "      * CALL 'RMUCALL'. -NAME is the C function with the ending _propagate; -LEAD is\n",
        "      * 0 none, 1 polarization, 2 exact pair count, 3 exact order (RM-U-LEAD).\n",
    ]
    for name, n_in, n_out, lead in funcs:
        label = name.upper().replace("_", "-") + "-U"
        text.append("       01 " + label + ".\n")
        pad = 42 - len(name)
        text.append("           05 " + label + "-NAME.\n")
        text.append("               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.\n")
        text.append("               10 FILLER PIC X(" + str(len(name)) + ")\n")
        text.append("                   VALUE '" + name + "'.\n")
        text.append("               10 FILLER PIC X(10) VALUE '_propagate'.\n")
        text.append("               10 FILLER PIC X(" + str(pad) + ") VALUE SPACES.\n")
        text.append("           05 " + label + "-N-IN BINARY-LONG VALUE " + str(n_in) + ".\n")
        text.append("           05 " + label + "-N-OUT BINARY-LONG VALUE " + str(n_out) + ".\n")
        text.append("           05 " + label + "-LEAD BINARY-LONG VALUE " + str(lead) + ".\n")
    return "".join(text)


def fixed(token: str) -> str:
    """A table number in fixed notation, from the double that it names."""
    return format(Decimal(repr(float(token))), "f")


def cases(funcs: list[tuple[str, int, int, int]]) -> list[str]:
    """One line per table row: name component lead-kind lead rho out_std_dev, then three lists."""
    leads = {name: lead for name, _, _, lead in funcs}
    rows = []
    for line in TABLE.read_text().splitlines():
        if not line or line.startswith("#"):
            continue
        name, comp, pol, vals, stds, rho, grad, sd = line.split("\t")
        if leads[name] == 1:
            lead = "1" if pol == "P" else "0"
        else:
            lead = "4" if leads[name] else "0"
        words = [name, comp, str(leads[name]), lead, fixed(rho), fixed(sd)]
        for field in (vals, stds, grad):
            parts = [fixed(x) for x in field.split(";")]
            words += [str(len(parts)), *parts]
        rows.append(" ".join(words))
    return rows


def main() -> None:
    """Write the copybook and, with an argument, the case file."""
    funcs = functions()
    OUT.write_text(copybook(funcs))
    if len(sys.argv) > 1:
        Path(sys.argv[1]).write_text("\n".join(cases(funcs)) + "\n")
    print(len(funcs), "entries")


if __name__ == "__main__":
    main()
