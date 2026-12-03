#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the C build, when Python calls it, then native bits and details survive."""

import ast
import inspect
import os
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_materials_optical as optical
from ricemath_materials_optical import _errors, _functions, _native

ROOT = Path(__file__).resolve().parents[2]
FORMULA, TABULATED, COLUMNS, MIN_INPUTS = 17, 18, 8, 2
RESULTS = Path(
    os.environ.get(
        "RICEMATH_MATERIALS_OPTICAL_RESULTS",
        ROOT / "target/python/fixture_results.tsv",
    ),
)


def same(actual: object, expected: object) -> None:
    """Require exact equality without a lint-suppressed assertion."""
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")


def values(bits: str) -> list[float]:
    """Decode the Rust run's hexadecimal f64 bit patterns."""
    return (
        [] if bits == "-" else [struct.unpack(">d", bytes.fromhex(b))[0] for b in bits.split(",")]
    )


def arguments(index: int, raw: list[float]) -> tuple:
    """Restore slices and text from the Rust replay's flat argument layout."""
    if index in (17, 18):
        start = int(index == TABULATED)
        text = bytes(int(v) for v in raw[start:]).decode()
        return (text,) if index == FORMULA else (text, [()] * int(raw[0]))
    width = 4 if index == 0 else 2
    head = 4 if index == 0 else 2
    if index in (0, 1, 4, 11, 14):
        return (*raw[:head], [raw[i : i + width] for i in range(head, len(raw), width)])
    return (raw[0], raw[1:]) if index in (3, 6, 12, 13, 15, 16) else tuple(raw)


@pytest.mark.parametrize("index", range(19))
@pytest.mark.parametrize("precision", ["f64", "f32"])
def test_native_bits(index: int, precision: str) -> None:
    """Given Rust hex results, when wrappers run, then bits and error fields match."""
    name = _functions.FUNCTIONS[index][0] + ("_f32" if precision == "f32" else "")
    successes = 0
    for line in RESULTS.read_text().splitlines():
        row = line.split("\t")
        if (
            len(row) != COLUMNS
            or row[1] != ("f64" if index in (FORMULA, TABULATED) else precision)
            or int(row[2]) != index
        ):
            continue
        args, status = arguments(index, values(row[4])), int(row[6])
        if status:
            with pytest.raises(optical.MaterialsOpticalError) as caught:
                getattr(optical, name)(*args)
            error = caught.value
            same(
                (error.status, error.name, error.position),
                (
                    status,
                    "" if row[7] == "-" else row[7],
                    (status >> 8) - 1 if status >> 8 else None,
                ),
            )
            same(
                type(error),
                optical.InvalidInputError if status & 255 == 1 else optical.NoValueError,
            )
            if not error.reason:
                pytest.fail("C reason was lost")
            continue
        result = getattr(optical, name)(*args)
        if index == 0:
            result = (result.re, result.im)
        elif index == FORMULA:
            result = (
                result.formula,
                *result.range_um,
                *result.coefficients,
                result.count,
                *result.references.encode(),
            )
        elif index == TABULATED:
            result = (result, *(v for r in args[1][:result] for v in r))
        elif not isinstance(result, tuple):
            result = (result,)
        # Reference hex comes from one Rust core run; compare f32 through struct.pack.
        fmt = "<f" if precision == "f32" else "<d"
        same(
            [struct.pack(fmt, v).hex() for v in result],
            [struct.pack(fmt, v).hex() for v in values(row[5])],
        )
        successes += 1
    if successes < MIN_INPUTS:
        pytest.fail(f"{name}: fewer than two successful Rust inputs")


def test_interface() -> None:
    """Given the stubs, when inspected, then names, parameters and version agree."""
    tree = ast.parse((ROOT / "python/ricemath_materials_optical/__init__.pyi").read_text())
    names = {node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)}
    imported = {
        a.asname or a.name for n in tree.body if isinstance(n, ast.ImportFrom) for a in n.names
    }
    for name in optical.__all__:
        if name in names:
            same(
                list(inspect.signature(getattr(optical, name)).parameters),
                [a.arg for a in names[name].args.args],
            )
        elif name not in imported:
            pytest.fail(f"missing stub: {name}")
    same(
        optical.__version__,
        (ROOT / "Cargo.toml").read_text().split('version = "')[1].split('"')[0],
    )


def test_missing_library() -> None:
    """Given a missing explicit library, when imported, then discovery fails clearly."""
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


def test_detail_presence() -> None:
    """Given C detail presence bits, when checked, then only marked numbers are attached."""
    detail = _native.ErrorDetail(
        code=257,
        set=31,
        expected=3,
        found=2,
        index=1,
        expected_value=1.5,
        found_value=0.5,
        field=b"text",
        reason=b"bad",
    )
    with pytest.raises(optical.InvalidInputError) as caught:
        _errors.check(257, detail)
    same(
        (
            caught.value.reason,
            caught.value.expected,
            caught.value.found,
            caught.value.index,
            caught.value.expected_value,
            caught.value.found_value,
        ),
        ("bad", 3, 2, 1, 1.5, 0.5),
    )
