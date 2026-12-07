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

import pytest

import pyrmmaterialsoptical
from pyrmmaterialsoptical import _errors
from pyrmmaterialsoptical._native import ErrorDetail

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


@pytest.fixture(scope="module")
def native():
    """The built module: RICEMATH_MATERIALS_OPTICAL_PYO3 names the folder of _native_pyo3.abi3.so."""
    folder = os.environ.get("RICEMATH_MATERIALS_OPTICAL_PYO3")
    if not folder:
        pytest.skip("RICEMATH_MATERIALS_OPTICAL_PYO3 is not set (tools/gate.sh sets it)")
    if folder not in pyrmmaterialsoptical.__path__:
        pyrmmaterialsoptical.__path__.append(folder)
    return importlib.import_module("pyrmmaterialsoptical._native_pyo3")


def test_workspace_excludes_the_pyo3_package():
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert "python/pyo3" in root["workspace"]["exclude"]
    assert root["workspace"]["exclude"] == ["python/pyo3"]
    assert root["workspace"]["members"] == ["capi", "wasm"]
    assert set(root["workspace"]) == {"members", "exclude", "lints"}


def test_pyo3_package_manifest():
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    manifest = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text(encoding="utf-8"))
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    pyo3 = manifest["dependencies"]["pyo3"]
    assert re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"])
    assert set(pyo3["features"]) == {"abi3-py311", "extension-module"}
    assert manifest["dependencies"]["ricemath-materials-optical"] == {"path": "../.."}
    assert manifest["lints"]["rust"] == root["workspace"]["lints"]["rust"]
    assert manifest["lints"]["clippy"] == root["workspace"]["lints"]["clippy"]
    assert (ROOT / "python/pyo3/Cargo.lock").is_file()


def test_native_module_imports(native):
    assert native.__name__ == "pyrmmaterialsoptical._native_pyo3"


def _ctypes_error(cls, status):
    detail = ErrorDetail()
    detail.field, detail.reason, detail.set = b"lambda", b"probe", 31
    return cls(status, detail)


def test_error_classes_match_the_ctypes_layer(native):
    for status, name in enumerate(NAMES):
        ours, theirs = getattr(native, name), getattr(_errors, name)
        assert ours.__name__ == theirs.__name__
        assert [b.__name__ for b in ours.__mro__] == [b.__name__ for b in theirs.__mro__]
        assert native._CLASSES.index(ours) == _errors._CLASSES.index(theirs) == status
        code = max(status, 1) | (3 << 8)
        fields = dict.fromkeys(DETAIL_FIELDS, 0)
        mine = ours(code, "lambda", "probe", **fields)
        theirs_obj = _ctypes_error(theirs, code)
        assert set(vars(mine)) == set(vars(theirs_obj))
        for key in ("status", "kind_name", "name", "reason", "position"):
            assert getattr(mine, key) == getattr(theirs_obj, key)
        assert int(mine.kind) == int(theirs_obj.kind)
        assert str(mine) == str(theirs_obj)
    assert [m.name for m in native.ErrorKind] == [m.name for m in _errors.ErrorKind]


def test_status_to_class_mapping_is_equal(native):
    for status in range(1, len(_errors._CLASSES)):
        ours = native._class_for_status(status)
        assert ours.__name__ == _errors._CLASSES[status].__name__
    for kind, status in (("invalid_input", 1), ("no_value", 2)):
        with pytest.raises(native.MaterialsOpticalError) as raised:
            native._raise_core_error(kind)
        assert type(raised.value).__name__ == _errors._CLASSES[status].__name__
        assert raised.value.status == status
        assert raised.value.reason == "probe"
    with pytest.raises(ValueError, match="unknown kind"):
        native._raise_core_error("other")
