# Copyright (c) 2026 Kevin J. Rice
"""Given the Rust core results, when every line is replayed, then the package keeps all bits."""

import os
import struct
import unittest
from importlib import import_module
from pathlib import Path
from types import ModuleType
from typing import Protocol, runtime_checkable

import pyrmathmaterialsoptical as api
import pytest
from pyrmathmaterialsoptical import _functions

VARIABLE = "RICEMATH_MATERIALS_OPTICAL_RESULTS"
PYO3_FOLDER = "RICEMATH_MATERIALS_OPTICAL_PYO3"
WHEEL = "RICEMATH_MATERIALS_OPTICAL_WHEEL"
# The loader and materials functions: the pyo3 module does not have them yet (continuation row).
PYO3_PENDING = {
    "parse_formula",
    "parse_tabulated",
    "material",
    "find",
    "refractive_index",
}
REPORTED = 10
same = unittest.TestCase().assertEqual
# The expected bits are not typed here: they come from the fixture_results example, which runs
# the Rust core once over the generated fixtures and writes one hex bit pattern per value.
NAMES = [name for name, _parameters, _codes in _functions.PROTOTYPES]
# Function name -> (argument shape, positions of the integer arguments among the decoded values).
# Shapes: "scalars" (all values), "list" (first value, then the rest as a list), "text" (bytes of
# a string), "table" (capacity, then text), "complex", "evaluate", "material", "refractive",
# or (head, width): head scalars, then rows of width values.
TABLE = {
    "brendel_bormann": ((4, 4), ()),
    "cauchy": ((2, 2), ()),
    "conrady": ("scalars", ()),
    "herzberger": ("list", ()),
    "cauchy_derivatives": ((2, 2), ()),
    "conrady_derivatives": ("scalars", ()),
    "herzberger_derivatives": ("list", ()),
    "group_index": ("scalars", ()),
    "group_velocity_dispersion": ("scalars", ()),
    "dispersion_parameter": ("scalars", ()),
    "abbe_number": ("scalars", ()),
    "gas": ((2, 2), ()),
    "retro": ("list", ()),
    "exotic": ("list", ()),
    "gas_derivatives": ((2, 2), ()),
    "retro_derivatives": ("list", ()),
    "exotic_derivatives": ("list", ()),
    "parse_formula": ("text", ()),
    "parse_tabulated": ("table", ()),
    "nk_from_permittivity": ("complex", ()),
    "permittivity_from_nk": ("scalars", ()),  # complex result, real inputs n and k
    "absorption_coefficient": ("scalars", ()),
    "photon_energy_ev": ("scalars", ()),
    "wavelength_um": ("scalars", ()),
    "extinction_coefficient": ("scalars", ()),
    "wavenumber_per_cm": ("scalars", ()),
    "wavelength_from_wavenumber_um": ("scalars", ()),
    "frequency_thz": ("scalars", ()),
    "wavelength_from_frequency_um": ("scalars", ()),
    "drude": ("scalars", ()),
    "tauc_lorentz": ("scalars", ()),
    "lorentz": ((2, 3), ()),
    "drude_lorentz": ((4, 3), ()),
    "polynomial": ((2, 2), ()),
    "polynomial_derivatives": ((2, 2), ()),
    "sellmeier": ((2, 2), ()),
    "sellmeier2": ((2, 2), ()),
    "sellmeier_derivatives": ((2, 2), ()),
    "formula4": ("list", ()),
    "formula4_derivatives": ("list", ()),
    "evaluate": ("evaluate", (0,)),
    "material": ("material", (0,)),
    "find": ("text", ()),
    "refractive_index": ("refractive", (0,)),
    "interpolate_nk": ((1, 3), ()),
    "kk_eps1": ((2, 2), ()),
}
COMPLEX_RESULTS = {
    "nk_from_permittivity",
    "permittivity_from_nk",
    "lorentz",
    "drude_lorentz",
}
COMPLEX_RESULTS |= {"drude", "tauc_lorentz", "brendel_bormann", "interpolate_nk"}
LOOKUPS = ("material", "find")


def results_path() -> Path:
    """Return the results file; fail (never skip) when the variable is unset."""
    value = os.environ.get(VARIABLE)
    if not value:
        pytest.fail(
            f"{VARIABLE} is not set: it must name the fixture_results.tsv of the Rust core"
        )
    return Path(value)


def read_lines(path: Path) -> tuple[list[list[str]], int | None]:
    """Split a results file into its R lines and the count of its END line."""
    rows, end = [], None
    for line in path.read_text().splitlines():
        columns = line.split("\t")
        if columns[0] == "R":
            rows.append(columns)
        elif columns[0].startswith("END"):
            end = int(columns[0].split()[1])
    return rows, end


def words(bits: str) -> list[float]:
    """Decode a comma list of 16-digit bit patterns."""
    parts = [] if bits == "-" else bits.split(",")
    return [struct.unpack(">d", bytes.fromhex(b))[0] for b in parts]


def arguments(name: str, bits: str, suffix: str) -> tuple | None:
    """Return the package arguments of a line; None when no package call exists for it."""
    shape, ints = TABLE[name]
    raw = words(bits)
    for position in ints:
        raw[position] = int(raw[position])
    if isinstance(shape, tuple):
        head, width = shape
        return (*raw[:head], [raw[i : i + width] for i in range(head, len(raw), width)])
    skip = int(shape == "table")
    text = (
        bytes(int(v) for v in raw[skip:]).decode() if shape in ("text", "table") else ""
    )
    shapes = {
        "text": lambda: (text,),
        "table": lambda: (text, [()] * int(raw[0])),
        "list": lambda: (raw[0], raw[1:]),
        "complex": lambda: (api.Complex(*raw[:2]),),
        "evaluate": lambda: (raw[0], raw[2:], raw[1]),
        "material": lambda: (raw[0],),
        "refractive": lambda: (getattr(api, "material" + suffix)(raw[0]), raw[1]),
        "scalars": lambda: tuple(raw),
    }
    args = shapes[shape]()
    return None if args[0] is None else args


@runtime_checkable
class _ComplexResult(Protocol):
    """Real and imaginary parts of one complex result."""

    re: float
    im: float


def _text_bytes(text: str) -> list[float]:
    """Return the bytes of a text as floats, in order."""
    return [float(byte) for byte in text.encode()]


def _formula(result: object) -> list[float]:
    """Return a parsed formula in the order of the Rust core line."""
    if not isinstance(result, api.FormulaEntry):
        raise TypeError
    head = (
        float(result.formula),
        *result.range_um,
        *result.coefficients,
        float(result.count),
    )
    return [*head, *_text_bytes(result.references)]


def _rows(count: object, rows: object) -> list[float]:
    """Return a tabulated count and its filled rows as floats."""
    if (
        isinstance(count, bool)
        or not isinstance(count, int)
        or not isinstance(rows, list)
    ):
        raise TypeError
    values = [float(count)]
    for row in rows[:count]:
        if not isinstance(row, tuple):
            raise TypeError
        values.extend(float(item) for item in row)
    return values


def _record(result: object) -> list[float]:
    """Return a material record in the order of the Rust core line."""
    if not isinstance(result, api.MaterialRecord):
        raise TypeError
    text = _text_bytes(result.name)
    refs = _text_bytes(result.references)
    head = (
        1.0,
        float(result.formula),
        *result.range_um,
        float(len(result.coefficients)),
    )
    return [*head, *result.coefficients, float(len(text)), *text, *refs]


def _scalar(result: object) -> list[float]:
    """Return a tuple of numbers, or one number, as floats."""
    if isinstance(result, tuple):
        return [float(item) for item in result]
    if isinstance(result, bool) or not isinstance(result, int | float):
        raise TypeError
    return [float(result)]


def flatten(name: str, args: tuple[object, ...], result: object) -> list[float]:
    """Return the result values in the order of the Rust core line."""
    if name in COMPLEX_RESULTS:
        if not isinstance(result, _ComplexResult):
            raise TypeError
        return [result.re, result.im]
    if name == "parse_formula":
        return _formula(result)
    if name == "parse_tabulated":
        return _rows(result, args[1])
    if name in LOOKUPS and result is None:
        return [0.0]
    if name in LOOKUPS:
        return _record(result)
    return _scalar(result)


def compare(row: list[str], layer: ModuleType = api) -> str | None:
    """Replay one R line through the package (or one layer); return a difference text or None."""
    precision, index, number, bits, expected, status, field = row[1:8]
    name = NAMES[int(index)]
    suffix = "_f32" if precision == "f32" else ""
    where = f"line {number} {name}{suffix}"
    args = arguments(name, bits, suffix)
    if args is None:  # an unknown material number has no record to pass from Python
        return None if int(status) else f"{where}: no record but status 0"
    call = getattr(layer, name + suffix)
    if int(status):
        try:
            call(*args)
        except layer.MaterialsOpticalError as e:
            want = (int(status), "" if field == "-" else field)
            seen = (e.status, e.name)
            return None if seen == want else f"{where}: got {seen} want {want}"
        return f"{where}: no error, want status {status}"
    try:
        actual = flatten(name, args, call(*args))
    except layer.MaterialsOpticalError as e:
        return f"{where}: unexpected {type(e).__name__}: {e}"
    fmt = "<d" if name in LOOKUPS or not suffix else "<f"
    got = [struct.pack(fmt, v).hex() for v in actual]
    want = [struct.pack(fmt, v).hex() for v in words(expected)]
    return None if got == want else f"{where}: bits {got[:3]} want {want[:3]}"


def test_fixture_rows_replay() -> None:
    """Given the Rust core lines, when replayed, then status, bits and detail field agree."""
    rows, _end = read_lines(results_path())
    same(bool(rows), second=True)
    differences = [d for d in map(compare, rows) if d]
    if differences:
        pytest.fail(
            f"{len(differences)} differences; first: "
            + "; ".join(differences[:REPORTED])
        )


def pyo3_module() -> ModuleType:
    """Return the compiled module; fail when the gate (folder or wheel) says it must exist."""
    try:
        return import_module("pyrmathmaterialsoptical._native_pyo3")
    except ImportError:
        if os.environ.get(PYO3_FOLDER) or os.environ.get(WHEEL):
            raise
        pytest.skip(f"{PYO3_FOLDER} and {WHEEL} are not set (tools/gate.sh sets them)")


def test_fixture_rows_replay_pyo3() -> None:
    """Given the Rust core lines, when replayed through pyo3, then f64 and f32 bits agree.

    Lines of a function that the pyo3 module does not have yet are counted, not replayed.
    """
    native = pyo3_module()
    rows, _end = read_lines(results_path())
    present = [r for r in rows if hasattr(native, NAMES[int(r[2])])]
    same(bool(present), second=True)
    same({r[1] for r in present}, {"f64", "f32"})
    differences = [d for d in (compare(r, native) for r in present) if d]
    if differences:
        pytest.fail(
            f"{len(differences)} differences; first: "
            + "; ".join(differences[:REPORTED])
        )
    missing = sorted(
        {NAMES[int(r[2])] for r in rows} - {NAMES[int(r[2])] for r in present}
    )
    same(missing, sorted(PYO3_PENDING))


def test_every_function_covered() -> None:
    """Given the file, when read, then every function has a table entry and R count equals END."""
    rows, end = read_lines(results_path())
    same(set(TABLE), set(NAMES))
    same({int(r[2]) for r in rows}, set(range(len(NAMES))))
    same(end, len(rows))
