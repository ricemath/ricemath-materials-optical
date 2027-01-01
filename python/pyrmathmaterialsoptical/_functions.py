# Copyright (c) 2026 Kevin J. Rice
"""Public wrappers generated from one ABI-ordered parameter table."""

import ctypes as ct
import inspect
from collections.abc import Callable, Iterable, Sized
from dataclasses import dataclass, make_dataclass
from typing import cast

from . import _uncertain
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


def _convert(kind: str, value: object, real: type, suffix: str, keep: list) -> list:
    """Return the C arguments of one Python argument; keep holds buffers for the call."""
    if kind == "text":
        data = value.encode("utf-8")
        converted = [data, len(data)]
    elif kind == "values":
        converted = [(real * len(value))(*value), len(value)]
    elif kind == "value_complex":
        converted = [STRUCTS["complex" + suffix](value.re, value.im)]
    elif kind == "material":
        converted = [ct.byref(_raw(value, keep))]
    elif kind.startswith("rows"):
        row = real * int(kind[-1])
        converted = [(row * len(value))(*(row(*r) for r in value)), len(value)]
    elif kind.startswith("arr"):
        size = int(kind[3:])
        values = [v for _, v in zip(range(size), value, strict=True)]
        converted = [ct.pointer((real * size)(*values))]
    else:
        converted = [value]
    return converted


def _input_kinds(codes: str) -> list[str]:
    """Name the Python-visible input kinds; a length after a pointer travels with it."""
    pointers = "234tvb3"
    return [
        _KIND_NAMES[c]
        for i, c in enumerate(codes)
        if c not in "oDcfwM" and not (c == "l" and i and codes[i - 1] in pointers)
    ]


def _result_type(kind: str, real: type, suffix: str) -> type:
    """Return the C type of the result slot."""
    results = {"out": real, "out3": real * 3, "written": ct.c_size_t}
    results["optional_material"] = OptionalMaterial
    return results[kind] if kind in results else STRUCTS[kind + suffix]


def _unpack(kind: str, result: object) -> object:
    """Turn a C result slot into a Python value."""
    if kind == "formula":
        numbers = (
            result.formula,
            tuple(result.range_um),
            tuple(result.coefficients),
            result.count,
        )
        refs = ct.string_at(result.references, result.references_len).decode("utf-8")
        return FormulaEntry(*numbers, refs)
    simple = {
        "optional_material": lambda r: _record(r.value) if r.present else None,
        "complex": lambda r: Complex(r.re, r.im),
        "out3": tuple,
    }
    return simple.get(kind, lambda r: r.value)(result)


def _check_rows(kind: str, value: object, argument: str, position: int) -> None:
    """Reject incomplete rows before ctypes can silently pad them with zeros."""
    if not kind.startswith("rows"):
        return
    width = int(kind[-1])
    for row in cast("Iterable[Sized]", value):
        if len(row) != width:
            detail = ErrorDetail()
            detail.field = argument.encode()
            detail.reason = b"each row must have the declared width"
            detail.set, detail.expected, detail.found = 3, width, len(row)
            check(1 + 256 * position, detail)


def _factory(name: str, parameters: str, codes: str, suffix: str) -> Callable:
    input_kinds = _input_kinds(codes)
    parameter = inspect.Parameter
    signature = inspect.Signature(
        parameter(n + "_" if n == "lambda" else n, parameter.POSITIONAL_OR_KEYWORD)
        for n in parameters.split(",")
    )
    real = ct.c_float if suffix else ct.c_double
    result_kind = _KIND_NAMES[codes[-1]]
    result_type = _result_type(result_kind, real, suffix)

    scoped = name in _uncertain.SCOPED and not suffix

    def invoke(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        converted, keep = [], []
        buffer = None
        try:
            for position, (argument, kind, value) in enumerate(
                zip(bound.arguments, input_kinds, bound.arguments.values(), strict=True), 1
            ):
                _check_rows(kind, value, argument, position)
                if kind == "buffer":
                    buffer = ((real * 3) * len(value))()
                    converted.extend((buffer, len(value)))
                else:
                    converted.extend(_convert(kind, value, real, suffix, keep))
            result, detail = result_type(), ErrorDetail()
            function = getattr(LIB, PREFIX + name + suffix)
            code = function(*converted, ct.byref(result), ct.byref(detail))
        except (TypeError, ct.ArgumentError) as error:
            # Only now, after the plain numeric path rejected an argument, look for measured values.
            if not _uncertain.contains_measured(list(bound.arguments.values())):
                raise
            if not scoped:
                message = (
                    f"{name}{suffix}: uncertain numbers are not accepted here "
                    "(batch arrays and _f32 forms)"
                )
                raise TypeError(message) from error
            is_index = name == "refractive_index"
            material = _raw(bound.arguments["material"], keep) if is_index else None
            return _uncertain.propagate(name, parameters, bound.arguments, material)
        check(code, detail)
        if buffer is not None:
            out = bound.arguments["out"]
            out[: result.value] = [tuple(row) for row in buffer[: result.value]]
            return result.value
        return _unpack(result_kind, result)

    invoke.__name__ = name + suffix
    invoke.__signature__ = signature
    invoke.__doc__ = f"Call {name}{suffix}; lambda_ denotes wavelength."
    return invoke


for _name, _parameters, _codes in PROTOTYPES:
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = _factory(_name, _parameters, _codes, _suffix)
