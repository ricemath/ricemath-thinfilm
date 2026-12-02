"""Generate total-internal-reflection data with independent mpmath and numpy routes."""

import argparse
import datetime as dt
import math
from pathlib import Path

import mpmath as mp
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
COLUMNS = "function\tvariant\targs\terror\to\to_dec\tscale\tk\tx\n"


def phase_x(index: int, n1: float, n2: float, angle: float) -> float:
    """Return phase of textbook complex Fresnel coefficient using numpy."""
    qi = n1 * math.cos(angle)
    qt = 1j * math.sqrt(n1 * n1 * math.sin(angle) ** 2 - n2 * n2)
    if index == 0:
        coefficient = (qi - qt) / (qi + qt)
    else:
        coefficient = (n2 * n2 * qi - n1 * n1 * qt) / (n2 * n2 * qi + n1 * n1 * qt)
    return float(np.angle(coefficient))


def make_rows(*, single_precision: bool) -> list[str]:
    """Build valid and no-value rows for one precision."""
    precision = 2**-23 if single_precision else 2**-52
    del precision
    rows: list[str] = []
    pairs = [(1.5, 1.0), (2.4, 1.46), (4.0, 1.5)]
    for n1, n2 in pairs:
        critical = math.asin(n2 / n1)
        for step in range(12):
            angle = critical + (math.pi / 2 - 1e-6 - critical) * (step + 1) / 13
            ratio = mp.mpf(n2) / n1
            sine = mp.sin(angle)
            cosine = mp.cos(angle)
            decay = mp.sqrt(sine * sine - ratio * ratio)
            s_phase = -2 * mp.atan2(decay, cosine)
            p_phase = -2 * mp.atan2(decay, ratio * ratio * cosine)
            values = {
                "tir_phase_shifts": (s_phase, p_phase),
                "tir_phase_difference": (p_phase - s_phase,),
                "penetration_depth": (mp.mpf(550) / (2 * mp.pi * n1 * decay),),
            }
            for function, outputs in values.items():
                for variant, output in enumerate(outputs):
                    if function == "penetration_depth":
                        arguments = (n1, n2, angle, 550.0)
                    else:
                        arguments = (n1, n2, angle)
                    x_value = None
                    if function == "tir_phase_shifts":
                        x_value = phase_x(variant, n1, n2, angle)
                    if function == "penetration_depth":
                        decay_x = np.sqrt(n1 * n1 * np.sin(angle) ** 2 - n2 * n2)
                        x_value = float(550 / (2 * np.pi * n1 * decay_x))
                    numeric = float(output)
                    scale = max(abs(numeric), 1e-300)
                    k = 64
                    fields = (
                        function, "s" if variant == 0 else "p", ";".join(map(str, arguments)),
                        "-", format(numeric, ".17g"), mp.nstr(output, 35),
                        format(scale, ".17g"), str(k),
                        "-" if x_value is None else format(x_value, ".17g"),
                    )
                    rows.append("\t".join(fields) + "\n")
    rows.extend([
        "tir_phase_shifts\ts\t1.5;1.0;0.4\tNoValue\t-\t-\t-\t-\t-\n",
        "tir_phase_shifts\ts\t1.0;1.5;0.7\tNoValue\t-\t-\t-\t-\t-\n",
    ])
    return rows


def main() -> None:
    """Write paired generated datasets."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=dt.datetime.now(dt.UTC).date().isoformat())
    date = parser.parse_args().date
    mp.mp.dps = 60
    for suffix, single in (("", False), ("_f32", True)):
        epsilon = "2^-23" if single else "2^-52"
        header = (
            f"# generator: tools/oracle/gen_tir.py 1.0; python 3.14.4; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; date {date}; 60 digits\n"
            f"# eps = {epsilon}; route O bound: k * eps * scale; "
            "route X: numpy float64 Fresnel/decay\n"
            + COLUMNS
        )
        output = ROOT / "tests" / "data" / f"tir{suffix}.tsv"
        output.write_text(header + "".join(make_rows(single_precision=single)))


if __name__ == "__main__":
    main()
