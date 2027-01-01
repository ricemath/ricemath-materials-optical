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
from pyrmathmaterialsoptical import _errors, _functions
from pyrmathmaterialsoptical._native import PROTOTYPES

ROOT = Path(__file__).resolve().parents[2]
# Functions of the loader and materials source modules: the continuation row adds them.
PENDING = {"parse_formula", "parse_tabulated", "material", "find", "refractive_index"}
FUNCTIONS = [(n, p.split(",")) for n, p, _c in PROTOTYPES if n not in PENDING]
FORMS = [n + s for n, _p in FUNCTIONS for s in ("", "_f32")]
COEFFICIENTS = [1.0, 0.5, 0.1, 0.2, 0.01, 0.3]
TERMS = [(0.01, -2.0), (0.001, -4.0)]
# Valid values per parameter name; 0.5 for any other real parameter.
VALUES = {
    "terms": TERMS,
    "oscillators": [(0.5, 3.0, 0.1)],
    "eps": _functions.Complex(2.0, 0.1),
}
VALUES |= {"formula": 2, "coefficients": [0.0, 1.03, 0.006, 0.23, 0.02]}
VALUES |= {"table": [(0.5, 1.5, 0.0), (0.6, 1.4, 0.1)]}
# The last argument of these functions (by name prefix).
LAST = {
    "herzberger": COEFFICIENTS,
    "exotic": COEFFICIENTS,
    "retro": [1.0, 0.01, 0.1, 0.01],
}
LAST |= {"formula4": [1.0] + [0.0] * 16, "brendel_bormann": [(0.2, 2.0, 0.1, 0.3)]}
LAST |= {"kk_eps1": [(0.5, 0.1), (1.5, 0.2), (2.5, 0.1)]}


def arguments(name: str, parameters: list[str]) -> tuple:
    """Return valid arguments of `name`."""
    values = [VALUES.get(p, 0.5) for p in parameters]
    values[-1] = next((v for k, v in LAST.items() if name.startswith(k)), values[-1])
    return tuple(values)


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Return the built module; RICEMATH_MATERIALS_OPTICAL_PYO3 names its folder."""
    folder = os.environ.get("RICEMATH_MATERIALS_OPTICAL_PYO3")
    if not folder:
        pytest.skip("RICEMATH_MATERIALS_OPTICAL_PYO3 is not set (tools/gate.sh sets it)")
    package = importlib.import_module("pyrmathmaterialsoptical")
    if folder not in package.__path__:
        package.__path__.append(folder)
    return importlib.import_module("pyrmathmaterialsoptical._native_pyo3")


def key(value: object) -> str:
    """Return a comparable text: exceptions by class and fields, complex values by parts."""
    if isinstance(value, Exception):
        fields = ("status", "kind_name", "name", "reason", "position")
        return repr((type(value).__name__, *(getattr(value, f, None) for f in fields)))
    if hasattr(value, "re"):
        return repr(tuple(getattr(value, part) for part in ("re", "im")))
    return repr(value)


def outcome(native: ModuleType, name: str, args: tuple) -> list[str]:
    """Return the keys of the ctypes and pyo3 results; a raised error stands as the result."""
    errors = (
        _errors.MaterialsOpticalError,
        native.MaterialsOpticalError,
        ValueError,
        TypeError,
    )
    results: list[str] = []
    for function in (getattr(_functions, name), getattr(native, name)):
        try:
            results.append(key(function(*args)))
        except errors as error:
            results.append(key(error))
    return results


def test_public_names_and_signatures_are_equal(native: ModuleType) -> None:
    """Scenario 'public names and signatures are equal'."""
    for name in FORMS:
        ours = inspect.signature(getattr(native, name)).parameters.values()
        theirs = inspect.signature(getattr(_functions, name)).parameters.values()
        assert [(p.name, p.kind, p.default) for p in ours] == [
            (p.name, p.kind, p.default) for p in theirs
        ], name
    for name in ("ErrorKind", *(c.__name__ for c in vars(_errors)["_CLASSES"])):
        assert hasattr(native, name)
    missing = {n for n in _functions.exports if not hasattr(native, n)}
    pending = {n + s for n in PENDING for s in ("", "_f32")}
    assert missing == pending | {
        "FormulaEntry",
        "MaterialRecord",
        "LibraryNotFoundError",
    }


def test_f64_and_f32_forms_exist(native: ModuleType) -> None:
    """Scenario 'f64 and f32 forms exist'."""
    assert all(callable(getattr(native, name)) for name in FORMS)


def test_buffer_protocol_input(native: ModuleType) -> None:
    """Scenario 'buffer protocol input'."""
    for code, suffix in (("d", ""), ("f", "_f32")):
        c = array.array(code, COEFFICIENTS)
        flat = array.array(code, [v for row in TERMS for v in row])
        calls = [("herzberger", (0.5, c)), ("exotic_derivatives", (0.5, memoryview(c)))]
        calls += [("evaluate", (2, memoryview(array.array(code, [0.0, 1.03, 0.006])), 0.5))]
        for name, args in calls:
            theirs = getattr(_functions, name + suffix)(*args)
            assert key(theirs) == key(getattr(native, name + suffix)(*args))
        theirs = getattr(_functions, "cauchy" + suffix)(0.5, 1.5, TERMS)
        assert key(theirs) == key(getattr(native, "cauchy" + suffix)(0.5, 1.5, flat))


def test_errors_match_per_function(native: ModuleType) -> None:
    """Scenario 'errors match per function'; valid arguments give equal results too."""
    checked = 0
    for name, parameters in FUNCTIONS:
        good = arguments(name, parameters)
        reals = [i for i, v in enumerate(good) if isinstance(v, float)]
        for args in [good, *((*good[:i], math.nan, *good[i + 1 :]) for i in reals)]:
            for form in (name, name + "_f32"):
                theirs, ours = outcome(native, form, args)
                assert theirs == ours, (form, args)
                checked += any(c.__name__ in theirs for c in vars(_errors)["_CLASSES"])
    assert checked > len(FUNCTIONS)


def test_import_fallback(native: ModuleType, monkeypatch: pytest.MonkeyPatch) -> None:
    """Scenario 'import fallback': present compiled functions serve calls with stable classes."""
    folder = os.environ["RICEMATH_MATERIALS_OPTICAL_PYO3"]
    expected = ("pyo3", native.__name__)
    for value, backend, module in (
        (folder, *expected),
        (None, "ctypes", _functions.__name__),
    ):
        with monkeypatch.context() as patch:
            for name in [n for n in sys.modules if n.startswith("pyrmathmaterialsoptical")]:
                patch.delitem(sys.modules, name)
            if value is None:
                patch.delenv("RICEMATH_MATERIALS_OPTICAL_PYO3")
            else:
                patch.setenv("RICEMATH_MATERIALS_OPTICAL_PYO3", value)
            package = importlib.import_module("pyrmathmaterialsoptical")
            assert (package.BACKEND, package.cauchy.__module__) == (backend, module)
            if value is not None:
                compiled = importlib.import_module("pyrmathmaterialsoptical._native_pyo3")
                assert inspect.unwrap(package.cauchy) is compiled.cauchy
                assert package.Complex is sys.modules[package.__name__ + "._functions"].Complex
                assert package.find("fused_silica").name == "fused_silica"


def test_no_unsafe_and_no_numpy() -> None:
    """Scenario 'no unsafe and no numpy'."""
    for source in (ROOT / "python/pyo3/src").glob("*.rs"):
        assert "unsafe" not in source.read_text(encoding="utf-8"), source
    manifest = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text(encoding="utf-8"))
    assert "numpy" not in manifest["dependencies"]


def test_stubs_match_the_module(native: ModuleType) -> None:
    """Scenario 'stubs match the module'."""
    text = (ROOT / "python/pyrmathmaterialsoptical/__init__.pyi").read_text(encoding="utf-8")
    tree = ast.parse(text).body
    stubs = {n.name: [a.arg for a in n.args.args] for n in tree if isinstance(n, ast.FunctionDef)}
    for name in FORMS:
        assert stubs[name] == list(inspect.signature(getattr(native, name)).parameters), name
    assert "BACKEND" in text
