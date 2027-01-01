# Copyright (c) 2026 Kevin J. Rice
"""The maturin wheel: compiled pyo3 module, parity with the ctypes layer, workflow and docs.

Plain pytest (owner rule 2026-12-07: no pytest-bdd in this project). Each test is one
Given / When / Then criterion of the row; the test name is the scenario name. tools/gate.sh runs
this file in the tree and again against the wheel installed in a fresh virtual environment
(RICEMATH_MATERIALS_OPTICAL_WHEEL=1).
"""

import importlib.machinery
import inspect
import os
import re
import struct
import tomllib
from importlib import import_module
from pathlib import Path

import pyrmathmaterialsoptical as api
import pytest
from pyrmathmaterialsoptical import _errors, _functions

ROOT = Path(__file__).resolve().parents[2]
WHEEL = "RICEMATH_MATERIALS_OPTICAL_WHEEL"
PYO3_FOLDER = "RICEMATH_MATERIALS_OPTICAL_PYO3"
# The loader and materials functions: the pyo3 module does not have them yet (continuation row).
PYO3_PENDING = {
    "parse_formula",
    "parse_tabulated",
    "material",
    "find",
    "refractive_index",
}


def native() -> object:
    """Return the compiled module; skip only when neither the wheel nor a folder is given."""
    try:
        return import_module("pyrmathmaterialsoptical._native_pyo3")
    except ImportError:
        if os.environ.get(WHEEL) or os.environ.get(PYO3_FOLDER):
            raise
        pytest.skip(f"{WHEEL} and {PYO3_FOLDER} are not set (tools/gate.sh sets them)")


def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Given the package, when imported, then _native_pyo3 is a compiled extension module."""
    module = native()
    origin = Path(inspect.getfile(module))  # type: ignore[arg-type]
    assert any(origin.name.endswith(s) for s in importlib.machinery.EXTENSION_SUFFIXES), origin
    assert module.__name__ == "pyrmathmaterialsoptical._native_pyo3"  # type: ignore[attr-defined]
    if os.environ.get(WHEEL):
        package = Path(api.__file__).resolve().parent
        assert "site-packages" in package.parts, package
        assert origin.resolve().parent == package, origin
        assert (package / "_lib").is_dir()
        assert api.BACKEND == "pyo3"
        assert inspect.unwrap(api.photon_energy_ev) is module.photon_energy_ev
        assert struct.pack("d", api.photon_energy_ev(2.0)) == struct.pack(
            "d", module.photon_energy_ev(2.0)
        )


def test_installed_wheel_parity() -> None:
    """Given both layers, when public names are compared, then signatures and errors are equal."""
    module = native()
    names = [n + s for n, _p, _c in _functions.PROTOTYPES for s in ("", "_f32")]
    shared = [n for n in names if hasattr(module, n)]
    assert len(shared) >= len(names) - 2 * len(PYO3_PENDING), shared
    for name in shared:
        want = inspect.signature(getattr(api, name))
        got = inspect.signature(getattr(module, name))
        assert list(got.parameters) == list(want.parameters), name
    classes = [
        n for n in dir(_errors) if n.endswith("Error") and isinstance(getattr(_errors, n), type)
    ]
    assert classes
    for name in classes:
        assert getattr(module, name).__name__ == getattr(_errors, name).__name__, name


def test_maturin_build_configuration() -> None:
    """Given python/pyproject.toml, when parsed, then maturin builds the pyo3 module with abi3."""
    data = tomllib.loads((ROOT / "python/pyproject.toml").read_text())
    assert data["build-system"]["build-backend"] == "maturin"
    tool = data["tool"]["maturin"]
    assert tool["bindings"] == "pyo3"
    assert tool["module-name"] == "pyrmathmaterialsoptical._native_pyo3"
    cargo = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text())
    assert cargo["features"]["default"] == ["abi3"]
    assert cargo["features"]["abi3"] == ["pyo3/abi3-py311"]
    assert tool["python-source"] == "."
    package = ROOT / "python" / tool["python-source"] / "pyrmathmaterialsoptical"
    assert (package / "_native.py").is_file()
    assert {"path": "pyrmathmaterialsoptical/_lib/*", "format": "wheel"} in tool["include"]


def test_wheels_workflow_publishes_by_trusted_publishing() -> None:
    """Given wheels.yml, when read, then the platforms are built and publish uses OIDC only."""
    text = (ROOT / ".github/workflows/wheels.yml").read_text()
    assert "cibuildwheel" not in text
    oses = set(re.findall(r"\bos: (\S+?),? ", text)) | set(re.findall(r"\bos: (\S+)\n", text))
    assert {"ubuntu-24.04", "ubuntu-24.04-arm", "macos-15-intel", "macos-15"} <= oses, oses
    assert any(o.startswith("windows-") for o in oses), oses
    lowered = text.lower()
    for word in ("secrets.", "twine", "maturin upload", "command: upload", "password:"):
        assert word not in lowered, word
    assert "permissions:\n  contents: read" in text
    assert "publish:\n" in text
    assert "pypa/gh-action-pypi-publish@" in text
    assert text.count("id-token: write") == 1


def test_docs_describe_the_compiled_module() -> None:
    """Given docs/python.md, when read, then it names the compiled module and the call overhead."""
    text = (ROOT / "docs/python.md").read_text()
    assert "the wheel uses the compiled pyo3 module" in text.lower()
    assert "call overhead: ctypes and pyo3" in text.lower()
