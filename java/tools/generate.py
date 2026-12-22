"""Generate typed Java declarations from this repository's C header."""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / 'java/src/main/java/com/ricemath/thinfilm'


def camel(text):
    first, *rest = text.split('_')
    return first + ''.join(word.title() for word in rest)


def declarations():
    text = (ROOT / 'capi/include/ricemath_thinfilm.h').read_text()
    for name, args in re.findall(r'int32_t rm_thinfilm_(\w+)\(([^;]*)\);', text):
        if name == 'error_kind':
            continue
        single = name.endswith('_f32')
        base = name.removesuffix('_f32')
        inputs = []
        for arg in args.split(', '):
            match = re.fullmatch(r'(.*?)\s+\*?(\w+)(?:\[(\d+)\])?', arg)
            if not match:
                raise ValueError(arg)
            ctype, field, length = match.groups()
            inputs.append((ctype, field, length, '*' in arg or length is not None))
        yield base, single, inputs


PREAMBLE = '''package com.ricemath.thinfilm;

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
'''


def parameter_type(argument, real, suffix):
    """Map a header input to its Java type and native wire kind."""
    ctype, field, length, pointer = argument
    if 'complex' in ctype:
        return 'Complex' + suffix, 'C'
    if 'layer' in ctype:
        return ('Layer' + suffix + '[]', 'M') if field == 'layers' else ('Layer' + suffix, 'L')
    if pointer:
        return real + '[]', 'V' if length else 'A'
    return {'uint32_t': ('long', 'U'), 'size_t': ('long', 'I'),
            'int32_t': ('int', 'P')}.get(ctype, (real, 'T'))


def parameters(inputs, real, suffix):
    """Render public parameters, native arguments, and parameter documentation."""
    params, values, kinds, docs = [], [], [], []
    for argument in inputs:
        field = argument[1]
        if field in ('out', 'detail'):
            continue
        if field in ('len', 'layers_len'):
            kinds.append('N')
            continue
        name = camel(field)
        java, kind = parameter_type(argument, real, suffix)
        params.append(java + ' ' + name)
        values.append(name)
        kinds.append(kind)
        description = field.replace('_', ' ')
        if kind == 'V':
            description += ' (exactly three values)'
        docs.append('     * @param ' + name + ' ' + description)
    return ', '.join(params), ', '.join(values), ''.join(kinds), chr(10).join(docs)


def output_kind(base, inputs):
    """Classify the native output buffer from its declaration."""
    out = next(arg for arg in inputs if arg[1] == 'out')
    if 'complex' in out[0]:
        return 'C'
    return out[2] or {'stack_layer_absorptances': 'A',
                      'stack_ellipsometric_angles': '2', 'tristimulus': '3'}.get(base, 'T')


def method(base, single, inputs):
    """Render one overload, returning scalar and array calls directly."""
    real, suffix = ('float', 'F32') if single else ('double', '')
    output = output_kind(base, inputs)
    params, values, kinds, docs = parameters(inputs, real, suffix)
    call = f'Native.call("{base}", {str(single).lower()}, "{kinds}", "{output}"'
    call += (', ' + values if values else '') + ')'
    if single:
        call = 'Native.toFloat(' + call + ')'
    if output == 'C':
        result, description = 'Complex' + suffix, 'complex value'
        body = f'{real}[] result = {call};\n        return new {result}(result[0], result[1]);'
    else:
        result = real if output == 'T' else real + '[]'
        description = 'value' if output == 'T' else 'components in documented order'
        body = 'return ' + call + ('[0]' if output == 'T' else '') + ';'
    if base == 'tristimulus':
        body = ('Native.equalLengths(spectrum.length, xWeights.length, yWeights.length, zWeights.length);'
                + '\n        ' + body)
    return f'''    /** {base.replace('_', ' ').capitalize()}. See the user page for units and conventions.
{docs}
     * @return calculated {description}
     */
    public static {result} {camel(base)}({params}) {{
        {body}
    }}
'''


def generate():
    """Write all header overloads with the shared public declarations."""
    methods = (method(*declaration) for declaration in declarations())
    (DEST / 'Thinfilm.java').write_text(PREAMBLE + ''.join(methods) + '}\n')


if __name__ == '__main__':
    generate()
