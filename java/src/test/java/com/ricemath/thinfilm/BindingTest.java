package com.ricemath.thinfilm;

import java.io.ByteArrayOutputStream;
import java.io.PrintStream;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.Callable;
import java.util.concurrent.CyclicBarrier;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;
import java.util.regex.Pattern;

/** Header coverage, bit-exact fixture replay, errors, documentation and four-thread checks. */
public final class BindingTest {
    private BindingTest() {}

    private record Declaration(String name, boolean single, String kinds, Method method) {}
    private record Row(Declaration declaration, Object[] arguments, String expected, int status, String field) {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static String camel(String name) {
        String[] parts = name.split("_");
        StringBuilder result = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) {
            result.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        }
        return result.toString();
    }

    private static Map<String, Declaration> coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_thinfilm.h"));
        var matcher = Pattern.compile("(?:int32_t|const char \\*)\\s*(rm_thinfilm_(\\w+))\\(([^;]*)\\);").matcher(header);
        Map<String, Declaration> result = new HashMap<>();
        int utilities = 0;
        while (matcher.find()) {
            String symbol = matcher.group(2);
            if (Set.of("error_kind", "error_kind_name", "version").contains(symbol)) {
                Thinfilm.class.getMethod(camel(symbol), symbol.equals("version") ? new Class<?>[0] : new Class<?>[]{int.class});
                utilities++;
                continue;
            }
            // The forms of this language come with its own task; keep checking unknown names.
            if ((symbol.endsWith("_ratio") || symbol.endsWith("_i64"))
                    && header.contains(symbol.replaceFirst("_(ratio|i64)$", "") + "(")) {
                continue;
            }
            boolean single = symbol.endsWith("_f32");
            String name = symbol.replaceFirst("_f32$", "");
            List<Class<?>> types = new ArrayList<>();
            StringBuilder kinds = new StringBuilder();
            for (String argument : matcher.group(3).split(", ")) {
                var arg = Pattern.compile("(.*?)\\s+\\*?(\\w+)(?:\\[(\\d+)\\])?").matcher(argument);
                check(arg.matches(), "bad header argument: " + argument);
                String type = arg.group(1);
                String field = arg.group(2);
                if (Set.of("out", "detail", "len", "layers_len").contains(field)) continue;
                if (type.contains("complex")) {
                    types.add(single ? Thinfilm.ComplexF32.class : Thinfilm.Complex.class);
                    kinds.append('C');
                } else if (type.contains("layer")) {
                    boolean slice = field.equals("layers");
                    types.add(single ? (slice ? Thinfilm.LayerF32[].class : Thinfilm.LayerF32.class)
                            : (slice ? Thinfilm.Layer[].class : Thinfilm.Layer.class));
                    kinds.append(slice ? 'M' : 'L');
                } else if (argument.contains("*") || arg.group(3) != null) {
                    types.add(single ? float[].class : double[].class);
                    kinds.append(arg.group(3) != null ? 'V' : 'A');
                } else if (type.equals("int32_t")) {
                    types.add(int.class);
                    kinds.append('P');
                } else if (type.equals("uint32_t") || type.equals("size_t")) {
                    types.add(long.class);
                    kinds.append('I');
                } else {
                    types.add(single ? float.class : double.class);
                    kinds.append('T');
                }
            }
            Method method = Thinfilm.class.getMethod(camel(name), types.toArray(Class<?>[]::new));
            check(result.put(symbol, new Declaration(name, single, kinds.toString(), method)) == null, "duplicate export");
        }
        check(utilities == 3 && !result.isEmpty(), "header was not fully parsed");
        System.out.println("Java header coverage: " + (result.size() + utilities) + " exports");
        return result;
    }

    private static double[] numbers(String text) {
        if (text.equals("-")) return new double[0];
        String[] words = text.split(";");
        double[] values = new double[words.length];
        for (int i = 0; i < words.length; i++) {
            check(words[i].matches("[0-9a-f]{16}"), "bad fixture hex");
            values[i] = Double.longBitsToDouble(Long.parseUnsignedLong(words[i], 16));
        }
        return values;
    }

    private static Object complex(double[] values, int offset, boolean single) {
        return single ? new Thinfilm.ComplexF32((float) values[offset], (float) values[offset + 1])
                : new Thinfilm.Complex(values[offset], values[offset + 1]);
    }

    private static Object layer(double[] values, int offset, boolean single) {
        return single ? new Thinfilm.LayerF32((Thinfilm.ComplexF32) complex(values, offset, true), (float) values[offset + 2])
                : new Thinfilm.Layer((Thinfilm.Complex) complex(values, offset, false), values[offset + 2]);
    }

    private static Object[] arguments(Declaration declaration, double[] values) {
        List<Object> result = new ArrayList<>();
        int offset = 0;
        int arrays = 0;
        for (char kind : declaration.kinds.toCharArray()) {
            switch (kind) {
                case 'P' -> result.add((int) values[offset++]);
                case 'I' -> result.add((long) values[offset++]);
                case 'T' -> {
                    // Separate branches preserve Float rather than numeric conditional promotion.
                    if (declaration.single) result.add((float) values[offset++]);
                    else result.add(values[offset++]);
                }
                case 'C' -> {
                    result.add(complex(values, offset, declaration.single));
                    offset += 2;
                }
                case 'L' -> {
                    result.add(layer(values, offset, declaration.single));
                    offset += 3;
                }
                case 'M' -> {
                    int count = (int) values[offset++];
                    Object[] layers = declaration.single ? new Thinfilm.LayerF32[count] : new Thinfilm.Layer[count];
                    for (int i = 0; i < count; i++, offset += 3) layers[i] = layer(values, offset, declaration.single);
                    result.add(layers);
                }
                case 'A', 'V' -> {
                    int count = kind == 'V' ? 3 : arrays++ < 3 ? (int) values[offset++] : values.length - offset;
                    double[] array = Arrays.copyOfRange(values, offset, offset + count);
                    result.add(declaration.single ? Native.toFloat(array) : array);
                    offset += count;
                }
                default -> throw new AssertionError("unknown wire kind");
            }
        }
        check(offset == values.length, "unused wire values for " + declaration.name);
        return result.toArray();
    }

    private static List<Row> load(Map<String, Declaration> declarations, String path) throws Exception {
        String source = Files.readString(Path.of("wasm/src/lib.rs"));
        String names = source.split("names! \\{", 2)[1].split("}", 2)[0];
        var matcher = Pattern.compile("c\"(\\w+)\"").matcher(names);
        List<String> order = new ArrayList<>();
        while (matcher.find()) order.add(matcher.group(1));
        List<Row> rows = new ArrayList<>();
        boolean ended = false;
        Set<String> seen = new HashSet<>();
        for (String line : Files.readAllLines(Path.of(path))) {
            check(!ended, "row after END");
            if (line.startsWith("END ")) {
                check(Integer.parseInt(line.substring(4)) == rows.size(), "END count differs");
                ended = true;
                continue;
            }
            String[] columns = line.split("\t", -1);
            check(columns.length == 8 && columns[0].equals("R"), "bad fixture row");
            check(columns[1].equals("f64") || columns[1].equals("f32"), "bad precision");
            String symbol = order.get(Integer.parseInt(columns[2])) + (columns[1].equals("f32") ? "_f32" : "");
            Declaration declaration = declarations.get(symbol);
            check(declaration != null, "unbound fixture function " + symbol);
            int status = Integer.parseInt(columns[6]);
            int position = status >>> 8;
            // A C layer slice adds layers_len; the core layer/depth faults are unpositioned.
            int slice = declaration.kinds.indexOf('M');
            if (Set.of("stack_layer_absorptance", "stack_flux_at", "stack_absorption_density").contains(declaration.name)
                    && position > 6) status &= 255;
            else if (slice >= 0 && position > slice + 1) status += 256;
            rows.add(new Row(declaration, arguments(declaration, numbers(columns[4])), columns[5], status, columns[7]));
            seen.add(symbol);
        }
        check(ended && seen.equals(declarations.keySet()), "incomplete fixture stream or missing function");
        return rows;
    }

    private static String encoded(Object result) {
        double[] values;
        if (result instanceof Number number) values = new double[]{number.doubleValue()};
        else if (result instanceof Thinfilm.Complex value) values = new double[]{value.re(), value.im()};
        else if (result instanceof Thinfilm.ComplexF32 value) values = new double[]{value.re(), value.im()};
        else if (result instanceof float[] array) {
            values = new double[array.length];
            for (int i = 0; i < array.length; i++) values[i] = array[i];
        } else values = (double[]) result;
        StringBuilder text = new StringBuilder();
        for (double value : values) {
            if (!text.isEmpty()) text.append(';');
            text.append(String.format(java.util.Locale.ROOT, "%016x", Double.doubleToRawLongBits(value)));
        }
        return text.isEmpty() ? "-" : text.toString();
    }

    private static void replay(Row row) throws Exception {
        try {
            Object result = row.declaration.method.invoke(null, row.arguments);
            check(row.status == 0, row.declaration.name + " expected failure " + row.status);
            check(encoded(result).equals(row.expected), row.declaration.name + " result: " + encoded(result) + " expected " + row.expected);
        } catch (InvocationTargetException wrapper) {
            Throwable cause = wrapper.getCause();
            if (!(cause instanceof ThinfilmException error)) throw new AssertionError(row.declaration.name, cause);
            check(error.code() == row.status && (error.field().isEmpty() ? "-" : error.field()).equals(row.field),
                    row.declaration.name + " error: " + error.code() + "/" + error.field() + " expected " + row.status + "/" + row.field);
            check(error.getMessage().contains(error.kind().name()) && !error.reason().isBlank(), "missing error explanation");
        }
    }

    private static void detailFields() {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            detail.set(java.lang.foreign.ValueLayout.JAVA_INT, 0, 257);
            detail.set(java.lang.foreign.ValueLayout.JAVA_INT, 4, 31);
            detail.set(java.lang.foreign.ValueLayout.JAVA_LONG, 8, -1L);
            detail.set(java.lang.foreign.ValueLayout.JAVA_LONG, 16, 23L);
            detail.set(java.lang.foreign.ValueLayout.JAVA_LONG, 24, 7L);
            detail.set(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 32, 1.25);
            detail.set(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 40, -2.5);
            detail.setString(48, "synthetic_field");
            detail.setString(80, "synthetic reason");
            ThinfilmException error = new ThinfilmException(257, detail);
            check(error.code() == 257 && error.set() == 31 && error.expected() == -1L
                    && error.found() == 23 && error.index() == 7, "integer detail fields");
            check(Double.doubleToRawLongBits(error.expectedValue()) == Double.doubleToRawLongBits(1.25)
                    && Double.doubleToRawLongBits(error.foundValue()) == Double.doubleToRawLongBits(-2.5), "real detail fields");
            detail.fill((byte) 0);
            check(error.field().equals("synthetic_field") && error.reason().equals("synthetic reason"), "detail not copied");
        }
    }

    private static void errors() {
        try {
            Thinfilm.brewsterAngle(-1.0, 1.5);
            throw new AssertionError("negative index accepted");
        } catch (ThinfilmException error) {
            check(error.kind() == ThinfilmException.Kind.INVALID_INPUT && error.field().equals("incident"), "error kind/field");
            check(errorKindMatches(error), "error utility methods");
        }
        try {
            Thinfilm.stackLayerAbsorptance(Thinfilm.S, 1.0, new Thinfilm.Layer[0],
                    new Thinfilm.Complex(1.5, 0), 550, 0, 0);
            throw new AssertionError("empty layer index accepted");
        } catch (ThinfilmException error) {
            check(error.field().equals("layer") && error.set() == 0
                    && error.expected() == 0 && error.found() == 0 && error.index() == 0
                    && Double.doubleToRawLongBits(error.expectedValue()) == 0
                    && Double.doubleToRawLongBits(error.foundValue()) == 0, "indexed error detail");
        }
        double[] xyz = {1, 2, 3};
        double[] before = xyz.clone();
        Thinfilm.chromaticity(xyz);
        check(Arrays.equals(before, xyz), "input mutated");
        expectInvalid(() -> Thinfilm.chromaticity(new double[2]));
        expectInvalid(() -> Thinfilm.cielab(new double[4], new double[3]));
        expectInvalid(() -> Thinfilm.tristimulus(new double[2], new double[1], new double[2], new double[2]));
        expectInvalid(() -> Thinfilm.braggReflectance(2.0, 1.5, -1L, 1.0, 1.5));
        expectInvalid(() -> Thinfilm.braggReflectance(2.0f, 1.5f, 0x1_0000_0000L, 1.0f, 1.5f));
        check(!Thinfilm.version().isBlank(), "empty version");
        check(Thinfilm.brewsterAngle(1.0, 1.5) > 0, "process did not recover");
        System.out.println("Java errors and input boundaries passed");
    }

    private static boolean errorKindMatches(ThinfilmException error) {
        return Thinfilm.errorKind(error.code()) == error.kind()
                && Thinfilm.errorKindName(error.code()).equals("invalid_input");
    }

    private static void expectInvalid(Runnable operation) {
        try {
            operation.run();
            throw new AssertionError("invalid array/count accepted");
        } catch (IllegalArgumentException expected) {
            check(!expected.getMessage().isBlank(), "missing boundary explanation");
        }
    }

    private static void threads(List<Row> rows) throws Exception {
        CyclicBarrier barrier = new CyclicBarrier(4);
        try (var executor = Executors.newFixedThreadPool(4)) {
            List<Callable<Void>> calls = new ArrayList<>();
            for (int worker = 0; worker < 4; worker++) {
                final int offset = worker;
                calls.add(() -> {
                    barrier.await(5, TimeUnit.SECONDS);
                    for (int i = offset; i < rows.size(); i += 4) replay(rows.get(i));
                    errors();
                    return null;
                });
            }
            for (var result : executor.invokeAll(calls, 45, TimeUnit.SECONDS)) result.get();
        }
        System.out.println("Java four-thread replay passed");
    }

    private static void page(Map<String, Declaration> declarations) throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        for (Declaration declaration : declarations.values()) {
            check(page.contains("### " + camel(declaration.name)), "undocumented " + declaration.name);
        }
        check(page.contains("### errorKind") && page.contains("### errorKindName") && page.contains("### version"), "missing utilities");
        String example = Files.readString(Path.of("java/src/test/java/com/ricemath/thinfilm/Example.java"));
        check(page.contains("```java\n" + example + "```"), "README example differs from executable source");
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        PrintStream previous = System.out;
        try (PrintStream output = new PrintStream(bytes, true, StandardCharsets.UTF_8)) {
            System.setOut(output);
            Example.main(new String[0]);
        } finally {
            System.setOut(previous);
        }
        check(page.contains("```text\n" + bytes.toString(StandardCharsets.UTF_8).replace("\r\n", "\n") + "```"), "README output differs");
        System.out.println("Java user page and executable example passed");
    }

    /** Run all tests in less than a minute.
     * @param args fixture stream path
     * @throws Exception on a failed check
     */
    public static void main(String[] args) throws Exception {
        long start = System.nanoTime();
        Map<String, Declaration> declarations = coverage();
        List<Row> rows = load(declarations, args[0]);
        for (Row row : rows) replay(row);
        System.out.println("Java bit-exact replay: " + rows.size() + " rows");
        errors();
        detailFields();
        threads(rows);
        page(declarations);
        double seconds = (System.nanoTime() - start) / 1e9;
        check(seconds < 60, "Java tests exceeded one minute");
        System.out.printf(java.util.Locale.ROOT, "Java checks passed in %.3f s%n", seconds);
    }
}
