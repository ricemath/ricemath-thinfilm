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


def generate():
    chunks = ['''package com.ricemath.thinfilm;

/** Thin-film optics over the native C library. Angles are radians; lengths share one unit.
 * Calls copy inputs into a confined arena and retain no caller memory.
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
''']
    for base, single, inputs in declarations():
        real = 'float' if single else 'double'
        suffix = 'F32' if single else ''
        out = next(a for a in inputs if a[1] == 'out')
        output = ('C' if 'complex' in out[0] else out[2] or
                  ('A' if base == 'stack_layer_absorptances' else
                   '2' if base == 'stack_ellipsometric_angles' else
                   '3' if base == 'tristimulus' else 'T'))
        result = 'Complex' + suffix if output == 'C' else real if output == 'T' else real + '[]'
        params, values, kinds, docs = [], [], [], []
        for ctype, field, length, pointer in inputs:
            if field in ('out', 'detail'):
                continue
            name = camel(field)
            if field in ('len', 'layers_len'):
                kinds.append('N')
                continue
            if 'complex' in ctype:
                java, kind = 'Complex' + suffix, 'C'
            elif 'layer' in ctype:
                java, kind = 'Layer' + suffix, 'L'
                if field == 'layers':
                    java, kind = java + '[]', 'M'
            elif pointer:
                java, kind = real + '[]', 'V' if length else 'A'
            elif ctype in ('int32_t', 'uint32_t', 'size_t'):
                java, kind = ('long', 'U') if ctype == 'uint32_t' else ('long', 'I') if ctype == 'size_t' else ('int', 'P')
            else:
                java, kind = real, 'T'
            params.append(java + ' ' + name)
            values.append(name)
            kinds.append(kind)
            docs.append('     * @param ' + name + ' ' + field.replace('_', ' ') + (' (exactly three values)' if kind == 'V' else ''))
        if base == 'tristimulus':
            validation = '\n        Native.equalLengths(spectrum.length, xWeights.length, yWeights.length, zWeights.length);'
        else:
            validation = ''
        call = f'Native.call("{base}", {str(single).lower()}, "{"".join(kinds)}", "{output}"' + (', ' + ', '.join(values) if values else '') + ')'
        if output == 'C':
            expr = f'new Complex{suffix}(result[0], result[1])'
        elif output == 'T':
            expr = 'result[0]'
        else:
            expr = 'result'
        chunks.append(f'''\n    /** {base.replace('_', ' ').capitalize()}. See the user page for units and conventions.
{chr(10).join(docs)}
     * @return calculated {('complex value' if output == 'C' else 'value' if output == 'T' else 'components in documented order')}
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static {result} {camel(base)}({', '.join(params)}) {{{validation}
        {real}[] result = {('Native.toFloat(' + call + ')' if single else call)};
        return {expr};
    }}
''')
    chunks.append('}\n')
    (DEST / 'Thinfilm.java').write_text(''.join(chunks))


if __name__ == '__main__':
    generate()
