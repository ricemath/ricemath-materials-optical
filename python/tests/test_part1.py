#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given a C build, when called, then Python preserves core bits and errors."""

import ast
import inspect
import os
import struct
import subprocess
import sys
import unittest
from itertools import chain
from pathlib import Path

import pytest
import ricemath_materials_optical as api
from ricemath_materials_optical import _functions, _native

ROOT = Path(__file__).resolve().parents[2]
FORMULA, TABLE, MINIMUM = 17, 18, 2
RESULTS = ROOT / "target/python/fixture_results.tsv"
same = unittest.TestCase().assertEqual


def arguments(index: int, bits: str) -> tuple:
    """Decode the Rust core run's hex inputs without embedding fixture values."""
    raw = [struct.unpack(">d", bytes.fromhex(b))[0] for b in bits.split(",")]
    if index in (FORMULA, TABLE):
        text = bytes(int(v) for v in raw[int(index == TABLE) :]).decode()
        return (text,) if index == FORMULA else (text, [()] * int(raw[0]))
    head, width = (4, 4) if index == 0 else (2, 2)
    if index in (0, 1, 4, 11, 14):
        return (*raw[:head], [raw[i : i + width] for i in range(head, len(raw), width)])
    return (raw[0], raw[1:]) if index in (3, 6, 12, 13, 15, 16) else tuple(raw)


@pytest.mark.parametrize("index", range(19))
@pytest.mark.parametrize("precision", ["f64", "f32"])
def test_replay(index: int, precision: str) -> None:
    """Given Rust hex, when called, then two valid inputs and errors match."""
    name = _functions.FUNCTIONS[index][0] + ("_f32" if precision == "f32" else "")
    successes = 0
    source = "f64" if index in (FORMULA, TABLE) else precision
    path = Path(os.environ.get("RICEMATH_MATERIALS_OPTICAL_RESULTS", RESULTS))
    for row in (line.split("\t") for line in path.read_text().splitlines()[:-1]):
        if row[1] != source or int(row[2]) != index:
            continue
        args, status = arguments(index, row[4]), int(row[6])
        if status:
            with pytest.raises(api.MaterialsOpticalError) as caught:
                getattr(api, name)(*args)
            e = caught.value
            actual = e.status, e.name, e.position, type(e), bool(e.reason)
            position = (status >> 8) - 1 if status >> 8 else None
            kind = api.InvalidInputError if status & 255 == 1 else api.NoValueError
            same(actual, (status, "" if row[7] == "-" else row[7], position, kind, True))
            continue
        result = getattr(api, name)(*args)
        if index == FORMULA:
            numbers = (result.formula, *result.range_um, *result.coefficients, result.count)
            result = (*numbers, *result.references.encode())
        elif index == TABLE:
            result = (result, *chain.from_iterable(args[1][:result]))
        elif index == 0:
            result = (result.re, result.im)
        elif not isinstance(result, tuple):
            result = (result,)
        # Loader references are exact f64 results; f32 is checked after rounding.
        fmt = "<f" if precision == "f32" else "<d"
        bits = [bytes.fromhex(b) for b in row[5].split(",")]
        expected = [struct.pack(fmt, struct.unpack(">d", b)[0]).hex() for b in bits]
        same([struct.pack(fmt, v).hex() for v in result], expected)
        successes += 1
    if successes < MINIMUM:
        pytest.fail(f"{name}: missing successful inputs")


def test_interface() -> None:
    """Given stubs, when inspected, then exported names and signatures agree."""
    tree = ast.parse((ROOT / "python/ricemath_materials_optical/__init__.pyi").read_text())
    functions = {n.name: n for n in tree.body if isinstance(n, ast.FunctionDef)}
    aliases = {
        n.targets[0].id: n.value
        for n in tree.body
        if isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Name)
    }
    expected = {n: [a.arg for a in node.args.args] for n, node in functions.items()}
    actual = {n: list(inspect.signature(getattr(api, n)).parameters) for n in functions}
    same(actual, expected)
    for name in functions:
        fn = getattr(api, name)
        same(fn.__name__, name)
        same(fn.__signature__, inspect.signature(fn))
        same(fn.__doc__, f"Call {name}; lambda_ denotes wavelength.")
    same(set(api.__all__) - functions.keys() - aliases.keys(), set())
    same(set(api.__all__), set(ast.literal_eval(aliases["__all__"])))
    for name in _native.FIXED:
        fn = getattr(_native.LIB, _native.PREFIX + name)
        same(fn.argtypes, [] if name == "version" else [_native.ct.c_int32])
        same(fn.restype, _native.ct.c_int32 if name == "error_kind" else _native.ct.c_char_p)
    same(api.__version__, (ROOT / "Cargo.toml").read_text().split('version = "')[1].split('"')[0])

    env = os.environ | {"RICEMATH_MATERIALS_OPTICAL_LIB": str(ROOT / "target/missing-library")}
    child = subprocess.run(
        [sys.executable, "-c", "import ricemath_materials_optical"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    if child.returncode == 0 or "LibraryNotFoundError" not in child.stderr:
        pytest.fail(child.stderr)
