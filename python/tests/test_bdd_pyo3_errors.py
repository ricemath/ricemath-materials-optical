# Copyright (c) 2026 Kevin J. Rice
"""The pyo3 package python/pyo3: manifest, import and error classes equal to the ctypes layer.

Plain pytest (owner rule 2026-12-07: no pytest-bdd in this project). Each test is one
Given / When / Then criterion of the row; the test name is the scenario name.
"""

import importlib
import os
import re
import tomllib
from pathlib import Path
from types import ModuleType

import pyrmathmaterialsoptical
import pytest
from pyrmathmaterialsoptical import _errors
from pyrmathmaterialsoptical._native import ErrorDetail

ROOT = Path(__file__).resolve().parents[2]
NAMES = (
    "MaterialsOpticalError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)
DETAIL_FIELDS = ("expected", "found", "index", "expected_value", "found_value")
CTYPES_CLASSES = vars(_errors)["_CLASSES"]


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Return the built module; RICEMATH_MATERIALS_OPTICAL_PYO3 names its folder."""
    folder = os.environ.get("RICEMATH_MATERIALS_OPTICAL_PYO3")
    if not folder:
        pytest.skip("RICEMATH_MATERIALS_OPTICAL_PYO3 is not set (tools/gate.sh sets it)")
    if folder not in pyrmathmaterialsoptical.__path__:
        pyrmathmaterialsoptical.__path__.append(folder)
    return importlib.import_module("pyrmathmaterialsoptical._native_pyo3")


def read_toml(relative: str) -> dict:
    """Parse a TOML file of the repository."""
    return tomllib.loads((ROOT / relative).read_text(encoding="utf-8"))


def test_workspace_excludes_the_pyo3_package() -> None:
    """Scenario 'workspace excludes the pyo3 package'."""
    workspace = read_toml("Cargo.toml")["workspace"]
    assert workspace["exclude"] == ["python/pyo3"]
    assert workspace["members"] == ["capi", "wasm"]
    assert set(workspace) == {"members", "exclude", "lints"}


def test_pyo3_package_manifest() -> None:
    """Scenario 'pyo3 package manifest'."""
    root = read_toml("Cargo.toml")
    manifest = read_toml("python/pyo3/Cargo.toml")
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    pyo3 = manifest["dependencies"]["pyo3"]
    assert re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"])
    assert set(pyo3["features"]) == {"extension-module"}
    assert manifest["features"] == {
        "default": ["abi3"],
        "abi3": ["pyo3/abi3-py311"],
        "free-threaded": [],
    }
    assert manifest["dependencies"]["ricemath-materials-optical"] == {"path": "../.."}
    assert manifest["dependencies"]["ricemath-materials-optical-capi"] == {"path": "../../capi"}
    assert manifest["lints"] == {"workspace": True}
    assert manifest["workspace"]["lints"] == root["workspace"]["lints"]
    assert (ROOT / "python/pyo3/Cargo.lock").is_file()


def test_native_module_imports(native: ModuleType) -> None:
    """Scenario 'native module imports'."""
    assert native.__name__ == "pyrmathmaterialsoptical._native_pyo3"


def ctypes_error(cls: type, status: int) -> Exception:
    """Build an exception of the ctypes layer with every detail field set."""
    detail = ErrorDetail()
    detail.field, detail.reason, detail.set = b"lambda", b"probe", 31
    return cls(status, detail)


def test_error_classes_match_the_ctypes_layer(native: ModuleType) -> None:
    """Scenario 'error classes match the ctypes layer'."""
    native_classes = vars(native)["_CLASSES"]
    for status, name in enumerate(NAMES):
        ours, theirs = getattr(native, name), getattr(_errors, name)
        assert ours.__name__ == theirs.__name__
        assert [b.__name__ for b in ours.__mro__] == [b.__name__ for b in theirs.__mro__]
        assert native_classes.index(ours) == CTYPES_CLASSES.index(theirs) == status
        code = max(status, 1) | (3 << 8)
        mine = ours(code, "lambda", "probe", **dict.fromkeys(DETAIL_FIELDS, 0))
        other = ctypes_error(theirs, code)
        assert set(vars(mine)) == set(vars(other))
        for key in ("status", "kind_name", "name", "reason", "position"):
            assert getattr(mine, key) == getattr(other, key)
        assert int(mine.kind) == int(other.kind)
        assert str(mine) == str(other)
    assert [m.name for m in native.ErrorKind] == [m.name for m in _errors.ErrorKind]


def test_status_to_class_mapping_is_equal(native: ModuleType) -> None:
    """Scenario 'status to class mapping is equal'."""
    for status in range(1, len(CTYPES_CLASSES)):
        assert native.class_for_status(status).__name__ == CTYPES_CLASSES[status].__name__
    for kind, status in (("invalid_input", 1), ("no_value", 2)):
        with pytest.raises(native.MaterialsOpticalError) as raised:
            native.raise_core_error(kind)
        assert type(raised.value).__name__ == CTYPES_CLASSES[status].__name__
        assert raised.value.status == status
        assert raised.value.reason == "probe"
    with pytest.raises(ValueError, match="unknown kind"):
        native.raise_core_error("other")
