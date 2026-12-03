#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given a C build, when called, then Python preserves core bits and errors."""

import ast
import inspect
import os
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_materials_optical as api
from ricemath_materials_optical import _functions

ROOT = Path(__file__).resolve().parents[2]
FORMULA, TABLE, MINIMUM = 17, 18, 2
RESULTS = ROOT / "target/python/fixture_results.tsv"


def same(actual: object, expected: object) -> None:
    """Require equality."""
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")


def floats(bits: str) -> list:
    """Read hexadecimal bits from one Rust core run."""
    return [struct.unpack(">d", bytes.fromhex(b))[0] for b in bits.split(",")]


def arguments(index: int, raw: list) -> tuple:
    """Decode fixture inputs, without embedding any fixture values."""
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
        args, status = arguments(index, floats(row[4])), int(row[6])
        if status:
            with pytest.raises(api.MaterialsOpticalError) as caught:
                getattr(api, name)(*args)
            e = caught.value
            same((e.status, e.name), (status, "" if row[7] == "-" else row[7]))
            same(e.position, (status >> 8) - 1 if status >> 8 else None)
            same(type(e), api.InvalidInputError if status & 255 == 1 else api.NoValueError)
            if not e.reason:
                pytest.fail("missing reason")
            continue
        result = getattr(api, name)(*args)
        if index == FORMULA:
            numbers = (result.formula, *result.range_um, *result.coefficients, result.count)
            result = (*numbers, *result.references.encode())
        elif index == TABLE:
            result = (result, *(v for r in args[1][:result] for v in r))
        elif index == 0:
            result = (result.re, result.im)
        elif not isinstance(result, tuple):
            result = (result,)
        # Loader references are exact f64 results; f32 is checked after rounding.
        fmt = "<f" if precision == "f32" else "<d"
        same(
            [struct.pack(fmt, v).hex() for v in result],
            [struct.pack(fmt, v).hex() for v in floats(row[5])],
        )
        successes += 1
    if successes < MINIMUM:
        pytest.fail(f"{name}: missing successful inputs")


def test_interface() -> None:
    """Given stubs, when inspected, then exported names and signatures agree."""
    tree = ast.parse((ROOT / "python/ricemath_materials_optical/__init__.pyi").read_text())
    functions = {n.name: n for n in tree.body if isinstance(n, ast.FunctionDef)}
    aliases = {n.targets[0].id for n in tree.body if isinstance(n, ast.Assign)}
    for name in api.__all__:
        if name in functions:
            same(
                list(inspect.signature(getattr(api, name)).parameters),
                [a.arg for a in functions[name].args.args],
            )
        elif name not in aliases:
            pytest.fail(f"missing {name}")
    same(api.__version__, (ROOT / "Cargo.toml").read_text().split('version = "')[1].split('"')[0])


def test_missing_library() -> None:
    """Given a missing environment path, when imported, then discovery fails."""
    env = dict(os.environ, RICEMATH_MATERIALS_OPTICAL_LIB=str(ROOT / "target/missing-library"))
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
