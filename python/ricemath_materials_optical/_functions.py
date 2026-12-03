# Copyright (c) 2026 Kevin J. Rice
"""Public wrappers generated from one ABI-ordered parameter table."""

import ctypes as ct
import inspect
from collections.abc import Callable
from dataclasses import dataclass, make_dataclass

from ._errors import check
from ._native import _KIND_NAMES, LIB, PREFIX, PROTOTYPES, STRUCTS, ErrorDetail

Complex = make_dataclass("Complex", [("re", float), ("im", float)], frozen=True)


@dataclass(frozen=True)
class FormulaEntry:
    """Parsed formula with coefficients and source references."""

    formula: int
    range_um: tuple[float, ...]
    coefficients: tuple[float, ...]
    count: int
    references: str


FUNCTIONS = PROTOTYPES[:19]
_RESULTS = "Complex FormulaEntry ErrorKind MaterialsOpticalError InvalidInputError NoValueError "
_RESULTS += "NullPointerError PanicError UnknownError LibraryNotFoundError"
exports = [n + s for n, _p, _c in FUNCTIONS for s in ("", "_f32")] + _RESULTS.split()


def _factory(name: str, parameters: str, codes: str, suffix: str) -> Callable:
    input_kinds = [_KIND_NAMES[c] for c in codes if c not in "loDcfw"]
    parameter = inspect.Parameter
    signature = inspect.Signature(
        parameter(n + "_" if n == "lambda" else n, parameter.POSITIONAL_OR_KEYWORD)
        for n in parameters.split(",")
    )
    real = ct.c_float if suffix else ct.c_double
    result_kind = _KIND_NAMES[codes[-1]]
    results = {"out": real, "out3": real * 3, "written": ct.c_size_t}
    result_type = results[result_kind] if result_kind in results else STRUCTS[result_kind + suffix]

    def invoke(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        converted = []
        buffer = None
        for kind, value in zip(input_kinds, bound.arguments.values(), strict=True):
            if kind == "buffer":
                buffer = ((real * 3) * len(value))()
                converted.extend((buffer, len(value)))
            elif kind == "text":
                data = value.encode("utf-8")
                converted.extend((data, len(data)))
            elif kind.startswith("rows"):
                row = real * int(kind[-1])
                converted.extend(((row * len(value))(*(row(*r) for r in value)), len(value)))
            elif kind.startswith("arr"):
                if len(value) != (size := int(kind[3:])):
                    message = f"expected {size} coefficients"
                    raise ValueError(message)
                converted.append(ct.pointer((real * size)(*value)))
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
        if result_kind == "complex":
            return Complex(result.re, result.im)
        return tuple(result) if result_kind == "out3" else result.value

    invoke.__name__ = name + suffix
    invoke.__signature__ = signature
    invoke.__doc__ = f"Call {name}{suffix}; lambda_ denotes wavelength."
    return invoke


for _name, _parameters, _codes in FUNCTIONS:
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = _factory(_name, _parameters, _codes, _suffix)
