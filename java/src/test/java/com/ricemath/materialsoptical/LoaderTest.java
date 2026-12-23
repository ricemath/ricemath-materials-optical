package com.ricemath.materialsoptical;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;

/** Given loader choices, tests precedence and failure messages in separate JVMs. */
public final class LoaderTest {
    private LoaderTest() {}

    private static void run(List<String> options, String environment, boolean success) throws Exception {
        List<String> command = new ArrayList<>();
        command.add(Path.of(System.getProperty("java.home"), "bin", "java").toString());
        command.add("-XX:-UsePerfData");
        command.add("--enable-native-access=ALL-UNNAMED");
        command.addAll(options);
        command.add(LoaderTest.class.getName());
        command.add(success ? "success" : "failure");
        ProcessBuilder builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_MATERIALS_OPTICAL_LIB");
        if (environment != null) builder.environment().put("RICEMATH_MATERIALS_OPTICAL_LIB", environment);
        Process process = builder.start();
        if (!process.waitFor(10, java.util.concurrent.TimeUnit.SECONDS)) {
            process.destroyForcibly();
            throw new AssertionError("Loader test timeout");
        }
        String output = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        if (process.exitValue() != 0) throw new AssertionError(output);
    }

    private static String platform() {
        return Platform.of(System.getProperty("os.name"), System.getProperty("os.arch"));
    }

    private static void expect(String expected, String osName, String osArch) {
        String actual = Platform.of(osName, osArch);
        if (!actual.equals(expected)) throw new AssertionError(actual + " is not " + expected);
    }

    /** Runs a loader probe or all cases.
     * @param args probe mode, or empty
     * @throws Exception if loading fails unexpectedly
     */
    public static void main(String[] args) throws Exception {
        if (args.length > 0) {
            if (args[0].equals("success")) {
                if (MaterialsOptical.version().isBlank()) throw new AssertionError("Version");
            } else {
                try {
                    MaterialsOptical.version();
                    throw new AssertionError("Missing library accepted");
                } catch (UnsatisfiedLinkError error) {
                    if (!error.getMessage().contains("platform " + platform())
                            || !error.getMessage().contains("ricemath.materials-optical.lib")
                            || !error.getMessage().contains(System.mapLibraryName("ricemath_materials_optical_capi"))) {
                        throw new AssertionError(error);
                    }
                }
            }
            return;
        }
        expect("linux-x86_64", "Linux", "amd64");
        expect("linux-aarch64", "Linux", "aarch64");
        expect("macos-aarch64", "Mac OS X", "aarch64");
        expect("macos-x86_64", "Mac OS X", "x86_64");
        expect("windows-x86_64", "Windows 11", "amd64");
        expect("plan-9-riscv", "Plan 9", "riscv");
        String library = Path.of("target/release", System.mapLibraryName("ricemath_materials_optical_capi")).toAbsolutePath().toString();
        String classes = System.getProperty("java.class.path");
        String missing = Path.of("target/java/absent-library").toAbsolutePath().toString();
        run(List.of("-cp", classes, "-Dricemath.materials-optical.lib=" + library), missing, true);
        run(List.of("-cp", classes, "-Dricemath.materials-optical.lib=" + missing), library, true);
        run(List.of("-cp", classes, "-Djava.library.path=" + Path.of(library).getParent()), null, true);
        run(List.of("-cp", classes, "-Djava.library.path=" + missing, "-Dricemath.materials-optical.lib=" + missing), null, false);
        Path jar = Files.createTempFile("optical-loader-test-", ".jar");
        try {
            String resource = "native/" + platform() + "/" + Path.of(library).getFileName();
            try (JarOutputStream output = new JarOutputStream(Files.newOutputStream(jar))) {
                output.putNextEntry(new JarEntry(resource));
                Files.copy(Path.of(library), output);
                output.closeEntry();
            }
            run(List.of("-cp", classes + java.io.File.pathSeparator + jar, "-Djava.library.path=" + missing), null, true);
        } finally {
            Files.deleteIfExists(jar);
        }
        System.out.println("Java loader: property, environment, jar, system path and failure passed");
    }
}
