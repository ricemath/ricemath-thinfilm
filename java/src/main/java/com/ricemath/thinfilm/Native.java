package com.ricemath.thinfilm;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.ConcurrentHashMap;
import static java.lang.foreign.ValueLayout.ADDRESS;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;
import static java.lang.foreign.ValueLayout.JAVA_FLOAT;
import static java.lang.foreign.ValueLayout.JAVA_INT;

/** Internal native-call machinery. */
final class Native {
    private static final Linker LINKER = Linker.nativeLinker();
    private static final ValueLayout SIZE = (ValueLayout) LINKER.canonicalLayouts().get("size_t");
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private Native() {}

    private static final class Library {
        private static final SymbolLookup SYMBOLS = load();
    }

    /** Name a platform as the jar folder name, for example linux-x86_64. */
    static String platform(String osName, String osArch) {
        String name = osName.toLowerCase(java.util.Locale.ROOT);
        String os = name.contains("win") ? "windows" : name.contains("mac") || name.contains("darwin") ? "macos" : "linux";
        String cpu = osArch.toLowerCase(java.util.Locale.ROOT);
        String arch = cpu.equals("aarch64") || cpu.equals("arm64") ? "aarch64"
                : cpu.equals("amd64") || cpu.equals("x86_64") ? "x86_64" : cpu;
        return os + "-" + arch;
    }

    // FFM requires native access; descriptors and static C strings follow the repository header.
    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        String file = System.mapLibraryName("ricemath_thinfilm_capi");
        List<Throwable> failures = new ArrayList<>();
        String[] overrides = {System.getProperty("ricemath.thinfilm.lib"), System.getenv("RICEMATH_THINFILM_LIB")};
        for (String override : overrides) {
            if (override != null && !override.isBlank()) {
                try {
                    return SymbolLookup.libraryLookup(Path.of(override).toAbsolutePath(), Arena.global());
                } catch (IllegalArgumentException | UnsatisfiedLinkError error) {
                    failures.add(error);
                }
            }
        }
        String platform = platform(System.getProperty("os.name", ""), System.getProperty("os.arch", ""));
        try (InputStream input = Native.class.getResourceAsStream("/native/" + platform + "/" + file)) {
            if (input != null) {
                Path folder = Files.createTempDirectory("ricemath-thinfilm-");
                Path unpacked = folder.resolve(file);
                Files.copy(input, unpacked);
                Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                    try {
                        Files.deleteIfExists(unpacked);
                        Files.deleteIfExists(folder);
                    } catch (IOException ignored) {
                        // The folder is private to this process; a failed removal is not an error.
                    }
                }));
                return SymbolLookup.libraryLookup(unpacked, Arena.global());
            }
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError error) {
            failures.add(error);
        }
        for (String directory : System.getProperty("java.library.path", "").split(java.io.File.pathSeparator)) {
            try {
                return SymbolLookup.libraryLookup(Path.of(directory, file).toAbsolutePath(), Arena.global());
            } catch (IllegalArgumentException | UnsatisfiedLinkError error) {
                failures.add(error);
            }
        }
        try {
            return SymbolLookup.libraryLookup(file, Arena.global());
        } catch (IllegalArgumentException | UnsatisfiedLinkError error) {
            failures.add(error);
        }
        UnsatisfiedLinkError error = new UnsatisfiedLinkError("Cannot load " + file
                + " for platform " + platform + " (the jar holds no native/" + platform + "/" + file + "); set -Dricemath.thinfilm.lib=/absolute/path/" + file
                + " or RICEMATH_THINFILM_LIB");
        failures.forEach(error::addSuppressed);
        throw error;
    }

    // FFM requires native access; descriptors and static C strings follow the repository header.
    @SuppressWarnings("restricted")
    private static MethodHandle handle(String name, MemoryLayout result, List<MemoryLayout> arguments) {
        return HANDLES.computeIfAbsent(name, key -> LINKER.downcallHandle(
                Library.SYMBOLS.find("rm_thinfilm_" + key).orElseThrow(
                        () -> new UnsatisfiedLinkError("Missing C export rm_thinfilm_" + key)),
                FunctionDescriptor.of(result, arguments.toArray(MemoryLayout[]::new))));
    }

    private static Object invoke(MethodHandle handle, List<Object> args) {
        try {
            return handle.invokeWithArguments(args);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new AssertionError("Native call failed", error);
        }
    }

    // FFM requires native access; descriptors and static C strings follow the repository header.
    @SuppressWarnings("restricted")
    static String text(String name, Object... arguments) {
        List<MemoryLayout> layouts = arguments.length == 0 ? List.of() : List.of(JAVA_INT);
        MemorySegment string = (MemorySegment) invoke(handle(name, ADDRESS, layouts), List.of(arguments));
        return string.reinterpret(1024).getString(0);
    }

    static int integer(String name, int code) {
        return (int) invoke(handle(name, JAVA_INT, List.of(JAVA_INT)), List.of(code));
    }

    static void equalLengths(int... lengths) {
        for (int length : lengths) {
            if (length != lengths[0]) throw new IllegalArgumentException("spectrum and weights must have equal lengths");
        }
    }

    static float[] toFloat(double[] values) {
        float[] result = new float[values.length];
        for (int i = 0; i < values.length; i++) result[i] = (float) values[i];
        return result;
    }

    private static void put(MemorySegment memory, long index, double value, boolean single) {
        if (single) memory.setAtIndex(JAVA_FLOAT, index, (float) value);
        else memory.setAtIndex(JAVA_DOUBLE, index, value);
    }

    private static double get(MemorySegment memory, long index, boolean single) {
        return single ? memory.getAtIndex(JAVA_FLOAT, index) : memory.getAtIndex(JAVA_DOUBLE, index);
    }

    private static void complex(MemorySegment memory, long offset, Object value, boolean single) {
        if (single) {
            Thinfilm.ComplexF32 number = (Thinfilm.ComplexF32) value;
            put(memory, offset, number.re(), true);
            put(memory, offset + 1, number.im(), true);
        } else {
            Thinfilm.Complex number = (Thinfilm.Complex) value;
            put(memory, offset, number.re(), false);
            put(memory, offset + 1, number.im(), false);
        }
    }

    private static void layer(MemorySegment memory, long offset, Object value, boolean single) {
        if (single) {
            Thinfilm.LayerF32 layer = (Thinfilm.LayerF32) value;
            complex(memory, offset, layer.index(), true);
            put(memory, offset + 2, layer.thickness(), true);
        } else {
            Thinfilm.Layer layer = (Thinfilm.Layer) value;
            complex(memory, offset, layer.index(), false);
            put(memory, offset + 2, layer.thickness(), false);
        }
    }

    private static Object size(long value) {
        if (SIZE.byteSize() == 4) {
            if (value < 0 || value > 0xffff_ffffL) throw new IllegalArgumentException("size_t out of range");
            return Integer.valueOf((int) value);
        }
        return Long.valueOf(value);
    }

    static double[] call(String name, boolean single, String kinds, String output, Object... arguments) {
        ValueLayout real = single ? JAVA_FLOAT : JAVA_DOUBLE;
        try (Arena arena = Arena.ofConfined()) {
            List<MemoryLayout> layouts = new ArrayList<>();
            List<Object> values = new ArrayList<>();
            int next = 0;
            int count = 0;
            int layers = 0;
            for (char kind : kinds.toCharArray()) {
                if (kind == 'N') {
                    layouts.add(SIZE);
                    values.add(size(count));
                    continue;
                }
                Object argument = arguments[next++];
                switch (kind) {
                    case 'T' -> {
                        layouts.add(real);
                        values.add(argument);
                    }
                    case 'P', 'U' -> {
                        layouts.add(JAVA_INT);
                        long value = ((Number) argument).longValue();
                        if (kind == 'U' && (value < 0 || value > 0xffff_ffffL)) {
                            throw new IllegalArgumentException("unsigned count out of range");
                        }
                        values.add((int) value);
                    }
                    case 'I' -> {
                        layouts.add(SIZE);
                        long value = ((Number) argument).longValue();
                        if (value < 0) throw new IllegalArgumentException("negative layer index");
                        values.add(size(value));
                    }
                    default -> {
                        int length = switch (kind) {
                            case 'C' -> 2;
                            case 'L' -> 3;
                            case 'M' -> ((Object[]) argument).length * 3;
                            case 'A', 'V' -> single ? ((float[]) argument).length : ((double[]) argument).length;
                            default -> throw new AssertionError("Unknown argument " + kind);
                        };
                        if (kind == 'V' && length != 3) throw new IllegalArgumentException("expected exactly three values");
                        MemorySegment memory = arena.allocate(Math.max(1L, length) * real.byteSize(), real.byteAlignment());
                        if (kind == 'C') complex(memory, 0, argument, single);
                        else if (kind == 'L') layer(memory, 0, argument, single);
                        else if (kind == 'M') {
                            Object[] array = (Object[]) argument;
                            count = array.length;
                            layers = count;
                            for (int i = 0; i < count; i++) layer(memory, 3L * i, array[i], single);
                        } else {
                            count = length;
                            for (int i = 0; i < length; i++) {
                                put(memory, i, single ? ((float[]) argument)[i] : ((double[]) argument)[i], single);
                            }
                        }
                        layouts.add(ADDRESS);
                        values.add(memory);
                    }
                }
            }
            int length = switch (output) {
                case "C", "2" -> 2;
                case "3" -> 3;
                case "A" -> layers;
                case "T" -> 1;
                default -> throw new AssertionError("Unknown result " + output);
            };
            MemorySegment out = arena.allocate(Math.max(1, length) * real.byteSize(), real.byteAlignment());
            MemorySegment detail = arena.allocate(208, 8);
            layouts.add(ADDRESS);
            layouts.add(ADDRESS);
            values.add(out);
            values.add(detail);
            int status = (int) invoke(handle(name + (single ? "_f32" : ""), JAVA_INT, layouts), values);
            if (status != 0) throw new ThinfilmException(status, detail);
            double[] result = new double[length];
            for (int i = 0; i < length; i++) result[i] = get(out, i, single);
            return result;
        }
    }
}
