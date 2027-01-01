"""Generate typed Java declarations from this repository's C header."""
import importlib.util
import re
import sys
from collections.abc import Callable, Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "java/src/main/java/com/ricemath/thinfilm"



def _load_camel() -> Callable[[str], str]:
    """Load `camel` from tools/excel/gen_uncertain.py by path."""
    path = ROOT / "tools/excel/gen_uncertain.py"
    spec = importlib.util.spec_from_file_location("gen_uncertain", path)
    if spec is None or spec.loader is None:
        raise ImportError(str(path))
    module = importlib.util.module_from_spec(spec)
    sys.modules["gen_uncertain"] = module
    spec.loader.exec_module(module)
    return module.camel


camel = _load_camel()


def declarations() -> Iterator[tuple[str, bool, list[tuple[str, str, str | None, bool]]]]:
    """Yield (base, single, inputs) for each header function."""
    text = (ROOT / "capi/include/ricemath_thinfilm.h").read_text()
    for name, args in re.findall(r"int32_t rm_thinfilm_(\w+)\(([^;]*)\);", text):
        # The forms of this language come with its own task; other unknown types still fail.
        if name.endswith(("_ratio", "_i64")) and re.search(
                r"\brm_thinfilm_" + name.rsplit("_", 1)[0] + r"\(", text):
            continue
        if name == "error_kind":
            continue
        single = name.endswith("_f32")
        base = name.removesuffix("_f32")
        inputs = []
        for arg in args.split(", "):
            match = re.fullmatch(r"(.*?)\s+\*?(\w+)(?:\[(\d+)\])?", arg)
            if not match:
                raise ValueError(arg)
            ctype, field, length = match.groups()
            inputs.append((ctype, field, length, "*" in arg or length is not None))
        yield base, single, inputs


PREAMBLE = """package com.ricemath.thinfilm;

/** Thin-film optics over the native C library. Angles are radians; lengths share one unit.
 * Calls copy inputs into a confined arena and retain no caller memory.
 * Methods throw ThinfilmException when the native library rejects input or has no value.
 */
public final class Thinfilm {
    private Thinfilm() {}

    /** Polarization perpendicular to the incidence plane. */
    public static final int S = 0;
    /** Polarization parallel to the incidence plane. */
    public static final int P = 1;

    /** A complex value.
     * @param re real part
     * @param im imaginary part
     */
    public record Complex(double re, double im) {}
    /** A single-precision complex value.
     * @param re real part
     * @param im imaginary part
     */
    public record ComplexF32(float re, float im) {}
    /** One layer, ordered from the ambient side.
     * @param index dimensionless complex refractive index
     * @param thickness thickness in the wavelength unit
     */
    public record Layer(Complex index, double thickness) {}
    /** One single-precision layer.
     * @param index dimensionless complex refractive index
     * @param thickness thickness in the wavelength unit
     */
    public record LayerF32(ComplexF32 index, float thickness) {}

    /** Native library version.
     * @return version string
     */
    public static String version() { return Native.text("version"); }
    /** Decode a C error code.
     * @param code encoded C error code
     * @return error kind
     */
    public static ThinfilmException.Kind errorKind(int code) {
        return ThinfilmException.Kind.fromCode(Native.integer("error_kind", code));
    }
    /** Decode the name of a C error code.
     * @param code encoded C error code
     * @return C error kind name
     */
    public static String errorKindName(int code) { return Native.text("error_kind_name", code); }
"""


def parameter_type(argument: tuple, real: str, suffix: str) -> tuple[str, str]:
    """Map a header input to its Java type and native wire kind."""
    ctype, field, length, pointer = argument
    if "complex" in ctype:
        return "Complex" + suffix, "C"
    if "layer" in ctype:
        return ("Layer" + suffix + "[]", "M") if field == "layers" else ("Layer" + suffix, "L")
    if pointer:
        return real + "[]", "V" if length else "A"
    return {"uint32_t": ("long", "U"), "size_t": ("long", "I"),
            "int32_t": ("int", "P")}.get(ctype, (real, "T"))


def parameters(inputs: list, real: str, suffix: str) -> tuple[str, str, str, str]:
    """Render public parameters, native arguments, and parameter documentation."""
    params, values, kinds, docs = [], [], [], []
    for argument in inputs:
        field = argument[1]
        if field in ("out", "detail"):
            continue
        if field in ("len", "layers_len"):
            kinds.append("N")
            continue
        name = camel(field)
        java, kind = parameter_type(argument, real, suffix)
        params.append(java + " " + name)
        values.append(name)
        kinds.append(kind)
        description = field.replace("_", " ")
        if kind == "V":
            description += " (exactly three values)"
        docs.append("     * @param " + name + " " + description)
    return ", ".join(params), ", ".join(values), "".join(kinds), chr(10).join(docs)


def output_kind(base: str, inputs: list) -> str:
    """Classify the native output buffer from its declaration."""
    out = next(arg for arg in inputs if arg[1] == "out")
    if "complex" in out[0]:
        return "C"
    return out[2] or {"stack_layer_absorptances": "A",
                      "stack_ellipsometric_angles": "2", "tristimulus": "3"}.get(base, "T")


def method(base: str, single: object, inputs: list) -> str:
    """Render one overload, returning scalar and array calls directly."""
    real, suffix = ("float", "F32") if single else ("double", "")
    output = output_kind(base, inputs)
    params, values, kinds, docs = parameters(inputs, real, suffix)
    call = f'Native.call("{base}", {str(single).lower()}, "{kinds}", "{output}"'
    call += (", " + values if values else "") + ")"
    if single:
        call = "Native.toFloat(" + call + ")"
    if output == "C":
        result, description = "Complex" + suffix, "complex value"
        body = f"{real}[] result = {call};\n        return new {result}(result[0], result[1]);"
    else:
        result = real if output == "T" else real + "[]"
        description = "value" if output == "T" else "components in documented order"
        body = "return " + call + ("[0]" if output == "T" else "") + ";"
    if base == "tristimulus":
        check = "Native.equalLengths(spectrum.length, xWeights.length, "
        check += "yWeights.length, zWeights.length);"
        body = check + "\n        " + body
    title = base.replace("_", " ").capitalize()
    return f"""    /** {title}. See the user page for units and conventions.
{docs}
     * @return calculated {description}
     */
    public static {result} {camel(base)}({params}) {{
        {body}
    }}
"""


PROPAGATE = re.compile(
    r"(?s)/\*((?:(?!\*/).)*?)n_in=\d+, n_out=(\d+)\. \*/\s*"
    r"int32_t rm_thinfilm_(\w+?)_propagate\(([^;]*)\);\s*"
    r"int32_t rm_thinfilm_\w+?_propagate_f32\(([^;]*)\);")


def propagations() -> Iterator[tuple]:
    """Yield (base, single, lead, n_out) for each _propagate export of the uncertain header."""
    text = (ROOT / "capi/include/ricemath_thinfilm_uncertain.h").read_text()
    for _, n_out, base, args, args32 in PROPAGATE.findall(text):
        for single, signature in ((False, args), (True, args32)):
            first = signature.split(", ")[0]
            lead = None
            if "const" not in first:
                found = re.fullmatch(r"(\w+) (\w+)", first)
                if found is None:
                    raise ValueError("unexpected leading parameter: " + first)
                lead = found.groups()
            yield base, single, lead, int(n_out)


def propagate_method(base: str, single: object, lead: tuple | None, n_out: int) -> str:
    """Render one lower-level Propagate overload."""
    real = "float" if single else "double"
    params, docs, kind, argument = [], [], "", "null"
    if lead:
        ctype, field = lead
        argument = camel(field)
        java = {"int32_t": "int", "uint32_t": "long"}.get(ctype, real)
        kind = {"int32_t": "P", "uint32_t": "U"}.get(ctype, "T")
        params.append(java + " " + argument)
        docs.append("     * @param " + argument + " exact " + field.replace("_", " "))
    params += [real + "[] values", real + "[] stdDevs", real + "[] correlation"]
    docs += ["     * @param values input values in the order of the C function",
             "     * @param stdDevs input standard deviations, same length as values",
             "     * @param correlation row-major correlation matrix, or null for the identity"]
    convert = "Native.toDouble" if single else ""
    call = (f'Native.propagate("{base}", {str(single).lower()}, "{kind}", {argument}, '
            f'{convert}(values), {convert}(stdDevs), {convert}(correlation), {n_out})')
    summary = base.replace("_", " ").capitalize()
    tail = "Calls the C function with _propagate at the end."
    return f"""    /** {summary} with propagated uncertainty. {tail}
{chr(10).join(docs)}
     * @return one result per output field
     */
    public static UncertainResult[] {camel(base)}Propagate({', '.join(params)}) {{
        return {call};
    }}
"""


def measured_method(base: str, lead: tuple | None, n_out: int, inputs: list) -> str:
    """Render the Measured overload of one function with a _propagate export."""
    params, labels, docs = [], [], []
    lead_name = camel(lead[1]) if lead else None
    kind = {"int32_t": "P", "uint32_t": "U"}.get(lead[0], "T") if lead else ""
    for argument in inputs:
        field = argument[1]
        if field in ("out", "detail", "len", "layers_len"):
            continue
        name = camel(field)
        java, _ = parameter_type(argument, "double", "")
        if name == lead_name:
            pass
        elif java == "double":
            java = "Measured"
            labels.append(name)
        elif java in ("Complex", "Layer"):
            java = "Measured" + java
            labels.append(name)
        else:
            raise ValueError(base + ": unsupported parameter " + field)
        params.append(java + " " + name)
        docs.append("     * @param " + name + " " + field.replace("_", " ")
                    + (" (exact)" if name == lead_name else " with its standard deviation"))
    result = "UncertainResult[]" if n_out > 1 else "UncertainResult"
    label_array = "new String[] {" + ", ".join('"' + label + '"' for label in labels) + "}"
    arguments = ", ".join(labels)
    lead_text = f'"{kind}", {lead_name}' if lead else '"", null'
    if n_out > 1:
        call = f'Measurements.run("{base}", {lead_text}, {n_out}, {label_array}, {arguments})'
    else:
        call = f'Measurements.one("{base}", {lead_text}, {label_array}, {arguments})'
    summary = base.replace("_", " ").capitalize()
    returns = "one result per output field" if n_out > 1 else "the result with its gradient"
    lead_doc = "Values have the bits of the plain call. A warning names an"
    seam_doc = "input whose two-standard-deviation interval leaves its range or reaches a seam;"
    throws = "an input is out of range, a standard deviation is not valid,"
    throws += " or no output is available"
    return f"""    /** {summary} with measured inputs. {lead_doc}
     * {seam_doc} one System.Logger
     * WARNING is written for it.
{chr(10).join(docs)}
     * @return {returns}
     * @throws ThinfilmException when {throws}
     */
    public static {result} {camel(base)}({', '.join(params)}) {{
        return {call};
    }}
"""


def generate() -> None:
    """Write all header overloads with the shared public declarations."""
    methods = [method(*declaration) for declaration in declarations()]
    methods += [propagate_method(*item) for item in propagations()]
    plain = {base: inputs for base, single, inputs in declarations() if not single}
    seen = set()
    for base, single, lead, n_out in propagations():
        if not single and base not in seen:
            seen.add(base)
            methods.append(measured_method(base, lead, n_out, plain[base]))
    (DEST / "Thinfilm.java").write_text(PREAMBLE + "".join(methods) + "}\n")


if __name__ == "__main__":
    generate()
