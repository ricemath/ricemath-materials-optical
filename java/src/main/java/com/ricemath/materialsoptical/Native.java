package com.ricemath.materialsoptical;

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
import java.util.concurrent.ConcurrentHashMap;

final class Native {
    static final ValueLayout.OfLong SIZE = sizeLayout();
    static final MemoryLayout COMPLEX = MemoryLayout.structLayout(
            ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE);
    static final MemoryLayout COMPLEX32 = MemoryLayout.structLayout(
            ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT);
    private static final Linker LINKER = Linker.nativeLinker();
    private static final SymbolLookup LIBRARY = load();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private Native() {}

    private static ValueLayout.OfLong sizeLayout() {
        if (ValueLayout.ADDRESS.byteSize() != 8) {
            throw new UnsupportedOperationException("The Java binding requires a 64-bit C ABI");
        }
        return ValueLayout.JAVA_LONG;
    }

    // Native addresses are bounded by the C ABI and copied before their arena closes.
    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        String filename = System.mapLibraryName("ricemath_materials_optical_capi");
        String property = System.getProperty("ricemath.materials-optical.lib");
        String environment = System.getenv("RICEMATH_MATERIALS_OPTICAL_LIB");
        UnsatisfiedLinkError failure = new UnsatisfiedLinkError(
                "Cannot load " + filename + "; set -Dricemath.materials-optical.lib=/path/" + filename);
        for (String path : new String[] {property, environment}) {
            if (path == null || path.isBlank()) continue;
            try {
                return SymbolLookup.libraryLookup(Path.of(path), Arena.global());
            } catch (IllegalArgumentException | UnsatisfiedLinkError error) {
                failure.addSuppressed(error);
            }
        }
        // Packaged resources are separated by OS and architecture to avoid loading a wrong ABI.
        String platform = platform(System.getProperty("os.name"), System.getProperty("os.arch"));
        String resource = "/native/" + platform + "/" + filename;
        Path folder = null;
        try (InputStream input = Native.class.getResourceAsStream(resource)) {
            if (input != null) {
                folder = Files.createTempDirectory("ricemath-materials-optical-");
                Path extracted = folder.resolve(filename);
                Files.copy(input, extracted);
                removeAtExit(folder, extracted);
                return SymbolLookup.libraryLookup(extracted, Arena.global());
            }
            failure = new UnsatisfiedLinkError(failure.getMessage() + "; the jar holds no library for platform "
                    + platform + " (resource " + resource + "); use -Dricemath.materials-optical.lib=/path/"
                    + filename + " to name a file");
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError error) {
            failure.addSuppressed(error);
        }
        for (String directory : System.getProperty("java.library.path", "").split(java.io.File.pathSeparator)) {
            try {
                return SymbolLookup.libraryLookup(Path.of(directory, filename), Arena.global());
            } catch (IllegalArgumentException | UnsatisfiedLinkError error) {
                failure.addSuppressed(error);
            }
        }
        throw failure;
    }

    /** Names a platform as the jar folder does: linux, macos or windows, then x86_64 or aarch64. */
    static String platform(String osName, String osArch) {
        String os = osName.toLowerCase(java.util.Locale.ROOT);
        if (os.startsWith("linux")) {
            os = "linux";
        } else if (os.startsWith("mac") || os.startsWith("darwin")) {
            os = "macos";
        } else if (os.startsWith("windows")) {
            os = "windows";
        } else {
            os = os.replace(' ', '-');
        }
        String arch = osArch.toLowerCase(java.util.Locale.ROOT);
        if (arch.equals("amd64") || arch.equals("x86_64") || arch.equals("x64")) {
            arch = "x86_64";
        } else if (arch.equals("arm64") || arch.equals("aarch64")) {
            arch = "aarch64";
        }
        return os + "-" + arch;
    }

    // The library stays mapped until exit, so the hook removes the private folder last.
    private static void removeAtExit(Path folder, Path file) {
        Runtime.getRuntime().addShutdownHook(new Thread(() -> {
            try {
                Files.deleteIfExists(file);
                Files.deleteIfExists(folder);
            } catch (IOException | RuntimeException error) {
                file.toFile().deleteOnExit();
                folder.toFile().deleteOnExit();
            }
        }));
    }

    // Native addresses are bounded by the C ABI and copied before their arena closes.
    @SuppressWarnings("restricted")
    static Object call(String name, MemoryLayout result, MemoryLayout[] parameters, Object... args) {
        MethodHandle handle = HANDLES.computeIfAbsent(name, key -> LINKER.downcallHandle(
                LIBRARY.find("rm_materialsoptical_" + key).orElseThrow(),
                FunctionDescriptor.of(result, parameters)));
        try {
            return handle.invokeWithArguments(args);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException("Native invocation failed: " + name, error);
        }
    }

    // Status-returning functions end with caller-owned output and error detail pointers.
    static MemorySegment result(Arena arena, long size, String name, MemoryLayout[] parameters, Object... args) {
        MemorySegment out = arena.allocate(size, 8);
        MemorySegment detail = arena.allocate(208, 8);
        MemoryLayout[] layouts = java.util.Arrays.copyOf(parameters, parameters.length + 2);
        layouts[parameters.length] = ValueLayout.ADDRESS;
        layouts[parameters.length + 1] = ValueLayout.ADDRESS;
        Object[] arguments = java.util.Arrays.copyOf(args, args.length + 2);
        arguments[args.length] = out;
        arguments[args.length + 1] = detail;
        OpticalException.check((int) call(name, ValueLayout.JAVA_INT, layouts, arguments), detail);
        return out;
    }

    static MemorySegment array(Arena arena, double[] values, int width, boolean fixed) {
        checkLength(values.length, width, fixed);
        MemorySegment data = arena.allocate(Math.max(1, values.length) * 8L, 8);
        MemorySegment.copy(values, 0, data, ValueLayout.JAVA_DOUBLE, 0, values.length);
        return data;
    }

    static MemorySegment array(Arena arena, float[] values, int width, boolean fixed) {
        checkLength(values.length, width, fixed);
        MemorySegment data = arena.allocate(Math.max(1, values.length) * 4L, 4);
        MemorySegment.copy(values, 0, data, ValueLayout.JAVA_FLOAT, 0, values.length);
        return data;
    }

    private static void checkLength(int length, int width, boolean fixed) {
        if (length % width != 0 || (fixed && length != width)) {
            throw new IllegalArgumentException("Array length must " + (fixed ? "equal " : "be a multiple of ") + width);
        }
    }

    // Native addresses are bounded by the C ABI and copied before their arena closes.
    @SuppressWarnings("restricted")
    static String text(MemorySegment pointer, long length) {
        if (length == 0) return "";
        return new String(pointer.reinterpret(length).toArray(ValueLayout.JAVA_BYTE), java.nio.charset.StandardCharsets.UTF_8);
    }

    // Native addresses are bounded by the C ABI and copied before their arena closes.
    @SuppressWarnings("restricted")
    static MaterialsOptical.Material material(MemorySegment optional) {
        if (optional.get(ValueLayout.JAVA_INT, 72) == 0) return null;
        long length = optional.get(SIZE, 32);
        return new MaterialsOptical.Material(
                text(optional.get(ValueLayout.ADDRESS, 0), optional.get(SIZE, 8)),
                Byte.toUnsignedInt(optional.get(ValueLayout.JAVA_BYTE, 16)),
                optional.get(ValueLayout.ADDRESS, 24).reinterpret(length * 8).toArray(ValueLayout.JAVA_DOUBLE),
                optional.get(ValueLayout.JAVA_DOUBLE, 40), optional.get(ValueLayout.JAVA_DOUBLE, 48),
                text(optional.get(ValueLayout.ADDRESS, 56), optional.get(SIZE, 64)));
    }

    static MemorySegment material(Arena arena, MaterialsOptical.Material material) {
        MemorySegment value = arena.allocate(80, 8);
        byte[] name = material.name().getBytes(java.nio.charset.StandardCharsets.UTF_8);
        byte[] references = material.references().getBytes(java.nio.charset.StandardCharsets.UTF_8);
        value.set(ValueLayout.ADDRESS, 0, arena.allocateFrom(ValueLayout.JAVA_BYTE, name));
        value.set(SIZE, 8, (long) name.length);
        value.set(ValueLayout.JAVA_BYTE, 16, (byte) material.formula());
        double[] coefficients = material.coefficients();
        value.set(ValueLayout.ADDRESS, 24, array(arena, coefficients, 1, false));
        value.set(SIZE, 32, (long) coefficients.length);
        value.set(ValueLayout.JAVA_DOUBLE, 40, material.minWavelengthUm());
        value.set(ValueLayout.JAVA_DOUBLE, 48, material.maxWavelengthUm());
        value.set(ValueLayout.ADDRESS, 56, arena.allocateFrom(ValueLayout.JAVA_BYTE, references));
        value.set(SIZE, 64, (long) references.length);
        return value;
    }
}
