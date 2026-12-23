package com.ricemath.materialsoptical;

import java.util.Locale;

/** Names a platform as the folder under native/ in the jar does. */
final class Platform {
    private Platform() {}

    /** Returns linux, macos or windows, then x86_64 or aarch64, joined by a hyphen. */
    static String of(String osName, String osArch) {
        String os = osName.toLowerCase(Locale.ROOT);
        if (os.startsWith("linux")) {
            os = "linux";
        } else if (os.startsWith("mac") || os.startsWith("darwin")) {
            os = "macos";
        } else if (os.startsWith("windows")) {
            os = "windows";
        } else {
            os = os.replace(' ', '-');
        }
        String arch = osArch.toLowerCase(Locale.ROOT);
        if (arch.equals("amd64") || arch.equals("x86_64") || arch.equals("x64")) {
            arch = "x86_64";
        } else if (arch.equals("arm64") || arch.equals("aarch64")) {
            arch = "aarch64";
        }
        return os + "-" + arch;
    }
}
