"""Write java/src/test/java/com/ricemath/thinfilm/AmbiguityTest.java.

For every method that has a Measured overload, the test calls the plain double method and the plain
float method with no cast and checks the static result type and that the double value has the bits
of the Measured call with exact inputs. Run: python3 -I java/tools/gen_ambiguity_test.py
"""

import re
from itertools import starmap
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SOURCE = ROOT / "java/src/main/java/com/ricemath/thinfilm/Thinfilm.java"
TARGET = ROOT / "java/src/test/java/com/ricemath/thinfilm/AmbiguityTest.java"

VALUES = {
    "incident": "1.5",
    "transmitted": "1.0",
    "ambient": "1.0",
    "substrate": "1.52",
    "film": "1.38",
    "filmIndex": "1.4",
    "index": "1.5",
    "thickness": "100.0",
    "wavelength": "550.0",
    "angle": "1.0",
    "tangentialIndex": "0.2",
    "roughness": "2.0",
    "high": "2.3",
    "low": "1.45",
    "order": "4.0",
    "outer": "1.2",
    "inner": "1.4",
    "psi": "0.5",
    "delta": "1.0",
    "wavelength1": "500.0",
    "wavelength2": "600.0",
    "exit": "1.5",
    "frontReflectance": "0.1",
    "frontTransmittance": "0.8",
    "frontReflectanceBack": "0.1",
    "frontTransmittanceBack": "0.8",
    "backReflectance": "0.1",
    "backTransmittance": "0.8",
    "internal": "0.9",
}
COMPLEX = {
    "rP": ("0.3", "0.1"),
    "rS": ("0.2", "-0.1"),
    "incident": ("1.5", "0.0"),
    "transmitted": ("1.0", "0.0"),
    "substrate": ("1.5", "0.1"),
    "index": ("1.5", "0.1"),
}


CURRENT = [""]
NOCAST = "compile without a cast."
BITS = "Double.doubleToRawLongBits"
OVERRIDE = {("refractionAngle", "incident"): "1.0", ("refractionAngle", "transmitted"): "1.5"}


def value(name: str) -> str:
    """Return the plain double text for one argument name."""
    return OVERRIDE.get((CURRENT[0], name)) or VALUES[name]


def argument(kind: str, name: str, *, single: bool) -> str:
    """Return the Java text of one argument."""
    suffix = "f" if single else ""
    if kind == "int":
        return "Thinfilm.S"
    if kind == "long":
        return "4"
    if kind in ("double", "float"):
        return value(name) + suffix
    if kind in ("Complex", "ComplexF32"):
        re_, im = COMPLEX[name]
        return f"new Thinfilm.{kind}({re_}{suffix}, {im}{suffix})"
    if kind in ("Layer", "LayerF32"):
        c = "ComplexF32" if single else "Complex"
        return f"new Thinfilm.{kind}(new Thinfilm.{c}(1.4{suffix}, 0.0{suffix}), 100.0{suffix})"
    raise ValueError(kind)


def measured_argument(kind: str, name: str) -> str:
    """Return the exact Measured argument that matches a plain double argument."""
    if kind == "int":
        return "Thinfilm.S"
    if kind == "long":
        return "4"
    if kind == "double":
        return VALUES[name] if name == "order" else "Measured.exact(" + value(name) + ")"
    if kind == "Complex":
        return "MeasuredComplex.exact(" + argument(kind, name, single=False) + ")"
    return "MeasuredLayer.exact(" + argument(kind, name, single=False) + ")"


def main() -> None:
    """Write the Java ambiguity test."""
    text = SOURCE.read_text()
    measured = set(re.findall(r"public static UncertainResult(?:\[\])? (\w+)\(", text))
    lines = []
    count = 0
    for kind_out, name, params in re.findall(
        r"public static (double\[\]|double|Complex) (\w+)\(([^)]*)\) \{", text
    ):
        if name not in measured or name.endswith("Propagate"):
            continue
        CURRENT[0] = name
        pairs = [p.split() for p in params.split(",")]
        single_re = re.search(
            r"public static (?:float\[\]|float|ComplexF32) " + name + r"\(([^)]*)\) \{", text
        )
        assert single_re, name
        singles = [p.split() for p in single_re.group(1).split(",")]
        call_d = ", ".join(argument(k, n, single=False) for k, n in pairs)
        call_f = ", ".join(argument(k, n, single=True) for k, n in singles)
        call_m = ", ".join(starmap(measured_argument, pairs))
        shape = {
            "double": ("double", "float"),
            "double[]": ("double[]", "float[]"),
            "Complex": ("Thinfilm.Complex", "Thinfilm.ComplexF32"),
        }[kind_out]
        lines.extend(
            (
                f"        {{ // {name}",
                f"            {shape[0]} d = Thinfilm.{name}({call_d});",
                f"            {shape[1]} f = Thinfilm.{name}({call_f});",
                f"            Object m = Thinfilm.{name}({call_m});",
                "            Object boxed = f;",
                f'            check(sameBits(d, m) && boxed != null, "{name}");',
                "            calls += 2;",
                "        }",
            )
        )
        count += 1
    body = "\n".join(lines)
    TARGET.write_text(f"""package com.ricemath.thinfilm;

/** Checks that plain calls with double and float arguments {NOCAST} The file is made by
 * java/tools/gen_ambiguity_test.py; do not edit it by hand. */
public final class AmbiguityTest {{
    private AmbiguityTest() {{}}

    private static void check(boolean condition, String message) {{
        if (!condition) throw new AssertionError(message);
    }}

    private static boolean sameBits(Object plain, Object measured) {{
        if (plain instanceof Double d && measured instanceof UncertainResult r) {{
            return {BITS}(d) == {BITS}(r.value());
        }}
        if (plain instanceof double[] a && measured instanceof UncertainResult[] r) {{
            if (a.length != r.length) return false;
            for (int i = 0; i < a.length; i++) {{
                if ({BITS}(a[i]) != {BITS}(r[i].value())) return false;
            }}
            return true;
        }}
        if (plain instanceof Thinfilm.Complex c && measured instanceof UncertainResult[] r) {{
            return r.length == 2 && {BITS}(c.re()) == {BITS}(r[0].value())
                    && {BITS}(c.im()) == {BITS}(r[1].value());
        }}
        return false;
    }}

    public static void main(String[] args) {{
        int calls = 0;
{body}
        check(calls == {2 * count}, "calls " + calls);
        System.out.println("AmbiguityTest ok: " + {count} + " methods");
    }}
}}
""")
    print(count, "methods")


main()
