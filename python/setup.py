# Copyright (c) 2026 Kevin J. Rice
"""Build the C library of capi/ with cargo and ship it in a platform wheel (py3-none-<platform>)."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

ROOT = Path(__file__).resolve().parent.parent
PACKAGE = "pyrmmaterialsoptical"
CRATE = "ricemath-materials-optical-capi"


def library_name() -> str:
    """Return the file name cargo gives the shared C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_materials_optical_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_materials_optical_capi.dylib"
    return "libricemath_materials_optical_capi.so"


class BuildWithLibrary(build_py):
    """Run cargo in the repository root, then copy the library into the build copy of _lib/."""

    def run(self) -> None:
        """Build the Python files and the C library."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is not on PATH: install Rust to build the C library"
            raise RuntimeError(message)
        # The repository root manifest: cargo writes to the workspace target/ from any folder.
        manifest = str(ROOT / "Cargo.toml")
        self.spawn(
            [cargo, "build", "--release", "--locked", "-p", CRATE, "--manifest-path", manifest]
        )
        target = os.environ.get("CARGO_BUILD_TARGET", "")
        release = ROOT / "target" / target / "release" if target else ROOT / "target/release"
        library = release / library_name()
        if not library.is_file():
            message = f"cargo did not write {library}"
            raise FileNotFoundError(message)
        destination = Path(self.build_lib) / PACKAGE / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(library, destination / library.name)


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: the library is native, the Python code is not."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag; the ctypes code works on every Python 3."""
        _python, _abi, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """A distribution with native content, so the wheel is never -any."""

    def has_ext_modules(self) -> bool:
        """Report native content."""
        return True


setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    options={"build": {"build_base": str(ROOT / "target/python-build")}},
)
