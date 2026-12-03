# Copyright (c) 2026 Kevin J. Rice
"""Public wrappers generated from one ABI-ordered parameter table."""

import ctypes as ct
import inspect
from collections.abc import Callable
from dataclasses import dataclass, make_dataclass

from ._errors import check
from ._native import (
    _KIND_NAMES,
    LIB,
    PREFIX,
    PROTOTYPES,
    STRUCTS,
    ErrorDetail,
    Material,
    OptionalMaterial,
)

Complex = make_dataclass("Complex", [("re", float), ("im", float)], frozen=True)


@dataclass(frozen=True)
class FormulaEntry:
    """Parsed formula with coefficients and source references."""

    formula: int
    range_um: tuple[float, ...]
    coefficients: tuple[float, ...]
    count: int
    references: str


@dataclass(frozen=True)
class MaterialRecord:
    """Built-in material record: name, formula number, coefficients, range and references."""

    name: str
    formula: int
    coefficients: tuple[float, ...]
    range_um: tuple[float, ...]
    references: str


def _record(raw: Material) -> MaterialRecord:
    """Copy a borrowed C material record into Python values."""
    name = ct.string_at(raw.name, raw.name_len).decode("utf-8")
    refs = ct.string_at(raw.references, raw.references_len).decode("utf-8")
    coefficients = tuple(raw.coefficients[i] for i in range(raw.coefficients_len))
    return MaterialRecord(name, raw.formula, coefficients, tuple(raw.range_um), refs)


def _raw(record: MaterialRecord, keep: list) -> Material:
    """Build a C material record; keep holds the buffers that must outlive the call."""
    name, refs = record.name.encode("utf-8"), record.references.encode("utf-8")
    parts = [(ct.c_uint8 * len(b)).from_buffer_copy(b) for b in (name, refs)]
    coefficients = (ct.c_double * len(record.coefficients))(*record.coefficients)
    keep.extend((*parts, coefficients))
    return Material(
        parts[0],
        len(name),
        record.formula,
        coefficients,
        len(record.coefficients),
        (ct.c_double * 2)(*record.range_um),
        parts[1],
        len(refs),
    )


_RESULTS = "Complex FormulaEntry MaterialRecord ErrorKind MaterialsOpticalError InvalidInputError "
_RESULTS += "NoValueError NullPointerError PanicError UnknownError LibraryNotFoundError"
exports = [n + s for n, _p, _c in PROTOTYPES for s in ("", "_f32")] + _RESULTS.split()


def _factory(name: str, parameters: str, codes: str, suffix: str) -> Callable:
    input_kinds = [
        _KIND_NAMES[c]
        for i, c in enumerate(codes)
        if c not in "oDcfwM" and not (c == "l" and i and codes[i - 1] in "234tvb3")
    ]
    parameter = inspect.Parameter
    signature = inspect.Signature(
        parameter(n + "_" if n == "lambda" else n, parameter.POSITIONAL_OR_KEYWORD)
        for n in parameters.split(",")
    )
    real = ct.c_float if suffix else ct.c_double
    result_kind = _KIND_NAMES[codes[-1]]
    results = {"out": real, "out3": real * 3, "written": ct.c_size_t}
    results["optional_material"] = OptionalMaterial
    result_type = results[result_kind] if result_kind in results else STRUCTS[result_kind + suffix]

    def invoke(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        converted, keep = [], []
        buffer = None
        for kind, value in zip(input_kinds, bound.arguments.values(), strict=True):
            if kind == "buffer":
                buffer = ((real * 3) * len(value))()
                converted.extend((buffer, len(value)))
            elif kind == "text":
                data = value.encode("utf-8")
                converted.extend((data, len(data)))
            elif kind == "values":
                converted.extend(((real * len(value))(*value), len(value)))
            elif kind == "value_complex":
                converted.append(STRUCTS["complex" + suffix](value.re, value.im))
            elif kind == "material":
                converted.append(ct.byref(_raw(value, keep)))
            elif kind.startswith("rows"):
                row = real * int(kind[-1])
                converted.extend(((row * len(value))(*(row(*r) for r in value)), len(value)))
            elif kind.startswith("arr"):
                size = int(kind[3:])
                values = [v for _, v in zip(range(size), value, strict=True)]
                converted.append(ct.pointer((real * size)(*values)))
            else:
                converted.append(value)
        result, detail = result_type(), ErrorDetail()
        code = getattr(LIB, PREFIX + name + suffix)(*converted, ct.byref(result), ct.byref(detail))
        check(code, detail)
        if buffer is not None:
            out = bound.arguments["out"]
            out[: result.value] = [tuple(row) for row in buffer[: result.value]]
            return result.value
        if result_kind == "formula":
            numbers = (
                result.formula,
                tuple(result.range_um),
                tuple(result.coefficients),
                result.count,
            )
            refs = ct.string_at(result.references, result.references_len).decode("utf-8")
            return FormulaEntry(*numbers, refs)
        if result_kind == "optional_material":
            return _record(result.value) if result.present else None
        if result_kind == "complex":
            return Complex(result.re, result.im)
        return tuple(result) if result_kind == "out3" else result.value

    invoke.__name__ = name + suffix
    invoke.__signature__ = signature
    invoke.__doc__ = f"Call {name}{suffix}; lambda_ denotes wavelength."
    return invoke


for _name, _parameters, _codes in PROTOTYPES:
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = _factory(_name, _parameters, _codes, _suffix)
