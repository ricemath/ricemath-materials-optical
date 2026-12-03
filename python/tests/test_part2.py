#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given a C build, when called, then part 2 functions keep the Rust core bits and errors."""

import os
import struct
from pathlib import Path

import pytest
import ricemath_materials_optical as api
from ricemath_materials_optical import _functions

ROOT = Path(__file__).resolve().parents[2]
RESULTS = ROOT / "target/python/fixture_results.tsv"
# The expected bits are not typed here: the gate runs the Rust core once over the generated
# fixtures (the fixture_results example) and writes one hex bit pattern per value; f32 values are
# compared through struct.pack("<f", v).
MODULES = {
    "optical": range(19, 29),
    "oscillator": range(29, 33),
    "polynomial": (33, 34, 38, 39),
    "sellmeier": (35, 36, 37),
    "formula": (40,),
    "materials": (41, 42, 43),
    "tabulated": (44, 45),
}
COMPLEX = (19, 20, 29, 30, 31, 32, 44)
LOOKUP = (41, 42)
SHAPES = {31: (2, 3), 32: (4, 3), 33: (2, 2), 34: (2, 2), 35: (2, 2), 36: (2, 2), 37: (2, 2)}
SHAPES |= {44: (1, 3), 45: (2, 2)}
MINIMUM = 2
NAMES = [name for name, _parameters, _codes in _functions.PROTOTYPES]


def rows(index: int, precision: str) -> list[list[str]]:
    """Return the Rust core rows of one function number and precision."""
    path = Path(os.environ.get("RICEMATH_MATERIALS_OPTICAL_RESULTS", RESULTS))
    kind = "f64" if index in LOOKUP else precision
    lines = (line.split("\t") for line in path.read_text().splitlines()[:-1])
    return [r for r in lines if r[1] == kind and int(r[2]) == index]


def arguments(index: int, bits: str, suffix: str) -> tuple | None:
    """Decode the hex inputs of the Rust core run; None when the call has no Python form."""
    raw = [struct.unpack(">d", bytes.fromhex(b))[0] for b in bits.split(",")] if bits != "-" else []
    if index == 19:
        return (api.Complex(*raw),)
    if index in SHAPES:
        head, width = SHAPES[index]
        return (*raw[:head], [raw[i : i + width] for i in range(head, len(raw), width)])
    if index in (38, 39):
        return (raw[0], raw[1:])
    if index == 40:
        return (int(raw[0]), raw[2:], raw[1])
    if index == 41:
        return (int(raw[0]),)
    if index == 42:
        return (bytes(int(v) for v in raw).decode(),)
    if index == 43:
        record = getattr(api, "material" + suffix)(int(raw[0]))
        return None if record is None else (record, raw[1])
    return tuple(raw)


def flatten(index: int, result: object) -> tuple:
    """Return the values of a result in the order of the Rust core run."""
    if index in COMPLEX:
        return (result.re, result.im)
    if index in LOOKUP:
        if result is None:
            return (0.0,)
        name, refs = result.name.encode(), result.references.encode()
        head = (1.0, float(result.formula), *result.range_um, float(len(result.coefficients)))
        return (*head, *result.coefficients, float(len(name)), *name, *refs)
    return result if isinstance(result, tuple) else (result,)


def replay(index: int, precision: str) -> tuple[int, int]:
    """Call one function on every Rust core row; return the success and error counts."""
    suffix = "_f32" if precision == "f32" else ""
    name = NAMES[index] + suffix
    fmt = "<f" if precision == "f32" and index not in LOOKUP else "<d"
    successes = failures = 0
    for row in rows(index, precision):
        args, status = arguments(index, row[4], suffix), int(row[6])
        if args is None:  # an unknown material number has no record to pass from Python
            continue
        if status:
            with pytest.raises(api.MaterialsOpticalError) as caught:
                getattr(api, name)(*args)
            e = caught.value
            position = (status >> 8) - 1 if status >> 8 else None
            kind = api.InvalidInputError if status & 255 == 1 else api.NoValueError
            expected = (status, "" if row[7] == "-" else row[7], position, kind, True)
            assert (e.status, e.name, e.position, type(e), bool(e.reason)) == expected
            assert e.kind_name in str(e)
            failures += 1
            continue
        result = flatten(index, getattr(api, name)(*args))
        want = [
            struct.pack(fmt, struct.unpack(">d", bytes.fromhex(b))[0]) for b in row[5].split(",")
        ]
        assert [struct.pack(fmt, v) for v in result] == want
        successes += 1
    return successes, failures


@pytest.mark.parametrize("index", range(19, 46))
@pytest.mark.parametrize("precision", ["f64", "f32"])
def test_replay(index: int, precision: str) -> None:
    """Given Rust hex, when called, then two valid inputs return the core bits."""
    assert replay(index, precision)[0] >= MINIMUM


@pytest.mark.parametrize("module", MODULES)
@pytest.mark.parametrize("precision", ["f64", "f32"])
def test_module_error(module: str, precision: str) -> None:
    """Given an error input of a module, when called, then the C code and detail are raised."""
    assert sum(replay(index, precision)[1] for index in MODULES[module]) >= 1


def test_material_round_trip() -> None:
    """Given a found record, when passed back, then the lookups agree on every record field."""
    record = api.material(0)
    assert record is not None
    assert api.find(record.name) == record
    assert api.find_f32(record.name) == api.material_f32(0)
    assert api.find("no such material") is None
    assert all(callable(getattr(api, n)) for n in api.__all__ if n[:1].islower())
