package com.ricemath.thinfilm;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.Duration;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;

/** Loader precedence and diagnostics tested in isolated Java processes. */
public final class LoaderTest {
    private LoaderTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static void run(String classpath, String property, String environment,
                            String searchPath, boolean missing) throws Exception {
        List<String> command = new ArrayList<>(List.of(
                Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                "--enable-native-access=ALL-UNNAMED", "-XX:-UsePerfData",
                "-Djava.library.path=" + searchPath));
        if (property != null) command.add("-Dricemath.thinfilm.lib=" + property);
        command.addAll(List.of("-cp", classpath, LoaderTest.class.getName(), missing ? "missing" : "probe"));
        ProcessBuilder builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_THINFILM_LIB");
        builder.environment().remove("LD_LIBRARY_PATH");
        builder.environment().remove("DYLD_LIBRARY_PATH");
        if (environment != null) builder.environment().put("RICEMATH_THINFILM_LIB", environment);
        Process process = builder.start();
        check(process.waitFor(Duration.ofSeconds(10).toMillis(), TimeUnit.MILLISECONDS), "loader probe timed out");
        String output = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        check(process.exitValue() == 0 && output.contains("loader probe passed"), "loader probe: " + output);
    }

    private static Path bundledJar(Path classes, Path nativeLibrary) throws IOException {
        Path jar = Path.of("target/java/loader-test.jar");
        try (JarOutputStream output = new JarOutputStream(Files.newOutputStream(jar));
             var files = Files.walk(classes)) {
            for (Path file : files.filter(Files::isRegularFile).toList()) {
                output.putNextEntry(new JarEntry(classes.relativize(file).toString().replace('\\', '/')));
                Files.copy(file, output);
                output.closeEntry();
            }
            output.putNextEntry(new JarEntry("native/" + Native.platform(System.getProperty("os.name"),
                    System.getProperty("os.arch")) + "/" + nativeLibrary.getFileName()));
            Files.copy(nativeLibrary, output);
            output.closeEntry();
        }
        return jar;
    }

    /** Run loader checks or a subprocess probe.
     * @param args optional probe mode
     * @throws Exception on a failed check
     */
    public static void main(String[] args) throws Exception {
        if (args.length > 0) {
            if (args[0].equals("missing")) {
                try {
                    Thinfilm.version();
                    throw new AssertionError("missing library accepted");
                } catch (UnsatisfiedLinkError expected) {
                    check(expected.getMessage().contains(Native.platform(System.getProperty("os.name"),
                            System.getProperty("os.arch"))), "loader diagnostic lacks platform");
                    check(expected.getMessage().contains("ricemath.thinfilm.lib")
                            && expected.getMessage().contains(System.mapLibraryName("ricemath_thinfilm_capi")),
                            "loader diagnostic lacks property or file");
                }
            } else {
                check(!Thinfilm.version().isBlank(), "empty version");
                check(Thinfilm.brewsterAngle(1.0, 1.5) > 0, "native call after load");
            }
            System.out.println("loader probe passed");
            return;
        }
        long started = System.nanoTime();
        String classpath = System.getProperty("java.class.path");
        Path library = Path.of(System.getProperty("ricemath.thinfilm.lib")).toAbsolutePath();
        String absent = Path.of("target/java/nonexistent-native-library").toAbsolutePath().toString();
        run(classpath, library.toString(), absent, absent, false);
        run(classpath, absent, library.toString(), absent, false);
        run(classpath, null, null, library.getParent().toString(), false);
        run(classpath, absent, absent, absent, true);
        Path jar = bundledJar(Path.of(classpath), library);
        run(jar.toString(), absent, absent, absent, false);
        check(System.nanoTime() - started < TimeUnit.MINUTES.toNanos(1), "loader tests exceeded one minute");
        check(Native.platform("Mac OS X", "aarch64").equals("macos-aarch64")
                && Native.platform("Windows 11", "amd64").equals("windows-x86_64")
                && Native.platform("Linux", "amd64").equals("linux-x86_64"), "platform names");
        System.out.println("Java loader property, environment, jar, system path and missing-file checks passed");
    }
}
