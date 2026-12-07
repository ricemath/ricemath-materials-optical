# Copyright (c) 2026 Kevin J. Rice
"""Parity of the pyo3 module with the ctypes layer: names, signatures, results and errors.

Plain pytest (owner rule 2026-12-07: no pytest-bdd in this project). Each test is one
Given / When / Then criterion of the row; the test name is the scenario name.
"""

import array
import ast
import importlib
import inspect
import math
import os
import sys
import tomllib
from pathlib import Path
from types import ModuleType

import pytest
from pyrmmaterialsoptical import _errors, _functions
from pyrmmaterialsoptical._native import PROTOTYPES

ROOT = Path(__file__).resolve().parents[2]
# Functions of the loader and materials source modules: the continuation row adds them.
PENDING = {"parse_formula", "parse_tabulated", "material", "find", "refractive_index"}
FUNCTIONS = [(n, p) for n, p, _c in PROTOTYPES if n not in PENDING]
FORMS = [n + s for n, _p in FUNCTIONS for s in ("", "_f32")]
COEFFICIENTS = [1.0, 0.5, 0.1, 0.2, 0.01, 0.3]
TERMS = [(0.01, -2.0), (0.001, -4.0)]
OSCILLATORS = [(0.5, 3.0, 0.1)]
ARGUMENTS = {
    "brendel_bormann": (1.0, 9.0, 0.8, 0.05, [(0.2, 2.0, 0.1, 0.3)]),
    "cauchy": (0.5, 1.5, TERMS),
    "conrady": (0.5, 1.5, 0.01, 0.001),
    "herzberger": (0.5, COEFFICIENTS),
    "abbe_number": (1.5168, 1.5224, 1.5143),
    "evaluate": (2, [0.0, 1.03, 0.006, 0.23, 0.02], 0.5),
    "lorentz": (1.0, 1.0, OSCILLATORS),
    "drude_lorentz": (1.0, 9.0, 0.8, 0.05, OSCILLATORS),
    "interpolate_nk": (0.55, [(0.5, 1.5, 0.0), (0.6, 1.4, 0.1)]),
    "kk_eps1": (1.0, 1.0, [(0.5, 0.1), (1.5, 0.2), (2.5, 0.1)]),
}


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Return the built module; RICEMATH_MATERIALS_OPTICAL_PYO3 names its folder."""
    folder = os.environ.get("RICEMATH_MATERIALS_OPTICAL_PYO3")
    if not folder:
        pytest.skip("RICEMATH_MATERIALS_OPTICAL_PYO3 is not set (tools/gate.sh sets it)")
    package = importlib.import_module("pyrmmaterialsoptical")
    if folder not in package.__path__:
        package.__path__.append(folder)
    return importlib.import_module("pyrmmaterialsoptical._native_pyo3")


def call_both(native: ModuleType, name: str, args: tuple) -> tuple[object, object]:
    """Return the ctypes result and the pyo3 result (or raised exception) of one call."""
    results = []
    errors = (_errors.MaterialsOpticalError, native.MaterialsOpticalError, ValueError, TypeError)
    for function in (getattr(_functions, name), getattr(native, name)):
        try:
            results.append(function(*args))
        except errors as error:
            results.append(error)
    return results[0], results[1]


def same(a: object, b: object) -> bool:
    """Compare results: floats bit-close, complex and tuples by part, exceptions by fields."""
    if isinstance(a, Exception):
        keys = ("status", "kind_name", "name", "reason", "position")
        fields = all(getattr(a, k, None) == getattr(b, k, None) for k in keys)
        return type(a).__name__ == type(b).__name__ and fields
    if isinstance(a, tuple):
        return len(a) == len(b) and all(same(x, y) for x, y in zip(a, b, strict=True))
    if hasattr(a, "re"):
        return same((a.re, a.im), (b.re, b.im))
    return a == b or (math.isnan(a) and math.isnan(b))


def default_arguments(name: str, parameters: str) -> tuple:
    """Return valid arguments: a table entry, or 0.5 for each real parameter."""
    if name in ARGUMENTS:
        return ARGUMENTS[name]
    values = {"terms": TERMS, "oscillators": OSCILLATORS, "eps": _functions.Complex(2.0, 0.1)}
    values["c"] = [1.0, 0.01, 0.1, 0.01] if name.startswith("retro") else COEFFICIENTS
    if name.startswith("formula4"):
        values["c"] = [1.0] + [0.0] * 16
    return tuple(values.get(p, 0.5) for p in parameters.split(","))


def test_public_names_and_signatures_are_equal(native: ModuleType) -> None:
    """Scenario 'public names and signatures are equal'."""
    for name in FORMS:
        ours, theirs = (
            inspect.signature(getattr(native, name)),
            inspect.signature(getattr(_functions, name)),
        )
        assert list(ours.parameters) == list(theirs.parameters), name
        for a, b in zip(ours.parameters.values(), theirs.parameters.values(), strict=True):
            assert (a.kind, a.default) == (b.kind, b.default), name
    for name in ("ErrorKind", *(c.__name__ for c in vars(_errors)["_CLASSES"])):
        assert hasattr(native, name)
    missing = {n for n in _functions.exports if not hasattr(native, n)}
    assert missing == {n + s for n in PENDING for s in ("", "_f32")} | {
        "FormulaEntry",
        "MaterialRecord",
        "LibraryNotFoundError",
    }


def test_f64_and_f32_forms_exist(native: ModuleType) -> None:
    """Scenario 'f64 and f32 forms exist'."""
    for name, _parameters in FUNCTIONS:
        assert callable(getattr(native, name))
        assert callable(getattr(native, name + "_f32"))


def test_results_match_the_ctypes_layer(native: ModuleType) -> None:
    """Every form returns the ctypes result for the same valid arguments."""
    for name, parameters in FUNCTIONS:
        args = default_arguments(name, parameters)
        for form in (name, name + "_f32"):
            theirs, ours = call_both(native, form, args)
            assert same(theirs, ours), (form, theirs, ours)


def test_buffer_protocol_input(native: ModuleType) -> None:
    """Scenario 'buffer protocol input'."""
    for code, suffix in (("d", ""), ("f", "_f32")):
        c = array.array(code, COEFFICIENTS)
        for name in ("herzberger", "exotic_derivatives"):
            theirs = getattr(_functions, name + suffix)(0.5, c)
            ours = getattr(native, name + suffix)(0.5, memoryview(c))
            assert same(theirs, ours)
            assert same(theirs, getattr(native, name + suffix)(0.5, c))
        values = array.array(code, [0.0, 1.03, 0.006, 0.23, 0.02])
        assert same(
            getattr(_functions, "evaluate" + suffix)(2, values, 0.5),
            getattr(native, "evaluate" + suffix)(2, memoryview(values), 0.5),
        )
        flat = array.array(code, [v for row in TERMS for v in row])
        assert same(
            getattr(_functions, "cauchy" + suffix)(0.5, 1.5, TERMS),
            getattr(native, "cauchy" + suffix)(0.5, 1.5, flat),
        )


def test_errors_match_per_function(native: ModuleType) -> None:
    """Scenario 'errors match per function'."""
    checked = 0
    for name, parameters in FUNCTIONS:
        good = default_arguments(name, parameters)
        for index, parameter in enumerate(parameters.split(",")):
            if not isinstance(good[index], float):
                continue
            args = (*good[:index], math.nan, *good[index + 1 :])
            for form in (name, name + "_f32"):
                theirs, ours = call_both(native, form, args)
                assert isinstance(theirs, _errors.MaterialsOpticalError), (form, parameter)
                assert same(theirs, ours), (form, parameter, vars(theirs), vars(ours))
                checked += 1
    assert checked > len(FUNCTIONS)


def fresh_import(monkeypatch: pytest.MonkeyPatch, folder: str | None) -> ModuleType:
    """Import the package anew with RICEMATH_MATERIALS_OPTICAL_PYO3 set to folder or unset."""
    for name in [n for n in sys.modules if n.startswith("pyrmmaterialsoptical")]:
        monkeypatch.delitem(sys.modules, name)
    if folder is None:
        monkeypatch.delenv("RICEMATH_MATERIALS_OPTICAL_PYO3")
    else:
        monkeypatch.setenv("RICEMATH_MATERIALS_OPTICAL_PYO3", folder)
    return importlib.import_module("pyrmmaterialsoptical")


def test_import_fallback(native: ModuleType, monkeypatch: pytest.MonkeyPatch) -> None:
    """Scenario 'import fallback'."""
    folder = os.environ["RICEMATH_MATERIALS_OPTICAL_PYO3"]
    with monkeypatch.context() as patch:
        package = fresh_import(patch, folder)
        assert package.BACKEND == "pyo3"
        assert package.cauchy.__module__ == native.__name__
    with monkeypatch.context() as patch:
        package = fresh_import(patch, None)
        assert package.BACKEND == "ctypes"
        assert package.cauchy.__module__ == "pyrmmaterialsoptical._functions"


def test_no_unsafe_and_no_numpy() -> None:
    """Scenario 'no unsafe and no numpy'."""
    for source in (ROOT / "python/pyo3/src").glob("*.rs"):
        assert "unsafe" not in source.read_text(encoding="utf-8"), source
    manifest = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text(encoding="utf-8"))
    assert "numpy" not in manifest["dependencies"]


def test_stubs_match_the_module(native: ModuleType) -> None:
    """Scenario 'stubs match the module'."""
    text = (ROOT / "python/pyrmmaterialsoptical/__init__.pyi").read_text(encoding="utf-8")
    stubs = {
        node.name: [a.arg for a in node.args.args]
        for node in ast.parse(text).body
        if isinstance(node, ast.FunctionDef)
    }
    for name in FORMS:
        assert stubs[name] == list(inspect.signature(getattr(native, name)).parameters), name
    assert "BACKEND" in text
