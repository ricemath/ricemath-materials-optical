# Copyright (c) 2026 Kevin J. Rice
"""Given a C build, when called, then part 2 functions keep the Rust core bits and errors."""

import os
import struct
import unittest
from pathlib import Path

import pyrmathmaterialsoptical as api
import pytest
from pyrmathmaterialsoptical import _functions

ROOT = Path(__file__).resolve().parents[2]
RESULTS = ROOT / "target/python/fixture_results.tsv"
# The expected bits are not typed here: the gate runs the Rust core once over the generated
# fixtures (the fixture_results example), which writes one hex bit pattern per value; f32 values
# are compared through struct.pack("<f", v), the others through struct.pack("<d", v).
MODULES = {
    "optical": range(19, 29),
    "oscillator": range(29, 33),
    "polynomial": (33, 34, 38, 39),
    "sellmeier": (35, 36, 37),
    "formula": (40,),
    "materials": (41, 42, 43),
    "tabulated": (44, 45),
}
FIRST, END = 19, 46
COMPLEX = (19, 20, 29, 30, 31, 32, 44)
LOOKUP = (41, 42)
MINIMUM = 2
NAMES = [name for name, _parameters, _codes in _functions.PROTOTYPES]
same = unittest.TestCase().assertEqual
# Function number -> (leading scalars, row width) for calls that end in a flat list of rows.
SHAPES = dict.fromkeys(range(33, 38), (2, 2)) | {
    31: (2, 3),
    32: (4, 3),
    44: (1, 3),
    45: (2, 2),
}
# Function number -> the Python arguments from the decoded values and the precision suffix.
SPECIAL = {
    19: lambda r, _s: (api.Complex(*r),),
    38: lambda r, _s: (r[0], r[1:]),
    39: lambda r, _s: (r[0], r[1:]),
    40: lambda r, _s: (int(r[0]), r[2:], r[1]),
    41: lambda r, _s: (int(r[0]),),
    42: lambda r, _s: (bytes(int(v) for v in r).decode(),),
    43: lambda r, s: (getattr(api, "material" + s)(int(r[0])), r[1]),
}


def rows(index: int, precision: str) -> list[list[str]]:
    """Return the Rust core rows of one function number and precision."""
    path = Path(os.environ.get("RICEMATH_MATERIALS_OPTICAL_RESULTS", RESULTS))
    kind = "f64" if index in LOOKUP else precision
    lines = (line.split("\t") for line in path.read_text().splitlines()[:-1])
    return [r for r in lines if r[1] == kind and int(r[2]) == index]


def arguments(index: int, bits: str, suffix: str) -> tuple | None:
    """Decode the hex inputs of the Rust core run; None when the call has no Python form."""
    raw = (
        [struct.unpack(">d", bytes.fromhex(b))[0] for b in bits.split(",")]
        if bits != "-"
        else []
    )
    if index in SHAPES:
        head, width = SHAPES[index]
        return (*raw[:head], [raw[i : i + width] for i in range(head, len(raw), width)])
    if index in SPECIAL:
        args = SPECIAL[index](raw, suffix)
        return None if args[0] is None else args
    return tuple(raw)


def flatten(index: int, result: object) -> tuple:
    """Return the values of a result in the order of the Rust core run."""
    if index in COMPLEX:
        return (result.re, result.im)
    if index in LOOKUP and result is None:
        return (0.0,)
    if index in LOOKUP:
        name, refs = result.name.encode(), result.references.encode()
        head = (
            1.0,
            float(result.formula),
            *result.range_um,
            float(len(result.coefficients)),
        )
        return (*head, *result.coefficients, float(len(name)), *name, *refs)
    return result if isinstance(result, tuple) else (result,)


def check_error(call: object, args: tuple, row: list[str]) -> None:
    """Given an error row, when called, then the exception carries the C code and detail."""
    status = int(row[6])
    with pytest.raises(api.MaterialsOpticalError) as caught:
        call(*args)
    e = caught.value
    position = (status >> 8) - 1 if status >> 8 else None
    kind = api.InvalidInputError if status & 255 == 1 else api.NoValueError
    expected = (status, "" if row[7] == "-" else row[7], position, kind, True)
    same((e.status, e.name, e.position, type(e), bool(e.reason)), expected)
    same(e.kind_name in str(e), second=True)


def replay(index: int, precision: str) -> tuple[int, int]:
    """Call one function on every Rust core row; return the success and error counts."""
    suffix = "_f32" if precision == "f32" else ""
    call = getattr(api, NAMES[index] + suffix)
    fmt = "<f" if precision == "f32" and index not in LOOKUP else "<d"
    successes = failures = 0
    for row in rows(index, precision):
        args = arguments(index, row[4], suffix)
        if args is None:  # an unknown material number has no record to pass from Python
            continue
        if int(row[6]):
            check_error(call, args, row)
            failures += 1
            continue
        bits = [bytes.fromhex(b) for b in row[5].split(",")]
        want = [struct.pack(fmt, struct.unpack(">d", b)[0]) for b in bits]
        same([struct.pack(fmt, v) for v in flatten(index, call(*args))], want)
        successes += 1
    return successes, failures


@pytest.mark.parametrize("index", range(FIRST, END))
@pytest.mark.parametrize("precision", ["f64", "f32"])
def test_replay(index: int, precision: str) -> None:
    """Given Rust hex, when called, then two valid inputs return the core bits."""
    same(replay(index, precision)[0] >= MINIMUM, second=True)


@pytest.mark.parametrize("module", MODULES)
@pytest.mark.parametrize("precision", ["f64", "f32"])
def test_module_error(module: str, precision: str) -> None:
    """Given an error input of a module, when called, then the C code and detail are raised."""
    same(
        sum(replay(index, precision)[1] for index in MODULES[module]) >= 1, second=True
    )


def test_material_round_trip() -> None:
    """Given a found record, when passed back, then the lookups agree on every record field."""
    record = api.material(0)
    same(api.find(record.name), record)
    same(api.find_f32(record.name), api.material_f32(0))
    same(api.find("no such material"), None)
    same(api.material(10**6), None)
