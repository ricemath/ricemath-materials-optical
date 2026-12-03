# Copyright (c) 2026 Kevin J. Rice
"""Public wrappers generated from one ABI-ordered parameter table."""

import ctypes as ct
import inspect
from collections.abc import Callable
from dataclasses import make_dataclass

from ._errors import check
from ._native import _KIND_NAMES, LIB, PREFIX, PROTOTYPES, STRUCTS, ErrorDetail

Complex = make_dataclass("Complex", [("re", float), ("im", float)], frozen=True)
_FIELDS = "formula range_um coefficients count references"
_TYPES = (int, tuple[float, ...], tuple[float, ...], int, str)
FormulaEntry = make_dataclass(
    "FormulaEntry",
    zip(_FIELDS.split(), _TYPES, strict=True),
    frozen=True,
)
FUNCTIONS = PROTOTYPES[:19]


def _convert(kind: str, value: object, real: type) -> list:
    if kind == "text":
        data = value.encode("utf-8")
        return [data, len(data)]
    if kind.startswith("rows"):
        row = real * int(kind[-1])
        return [(row * len(value))(*(row(*r) for r in value)), len(value)]
    if kind.startswith("arr"):
        size = int(kind[3:])
        if len(value) != size:
            message = f"expected {size} coefficients"
            raise ValueError(message)
        return [ct.pointer((real * size)(*value))]
    return [value]


def _factory(name: str, parameters: str, suffix: str) -> Callable:
    codes = {n: c for n, _p, c in FUNCTIONS}[name]
    input_kinds = [_KIND_NAMES[c] for c in codes if c not in "loDcfw"]
    inputs = list(zip(parameters.split(","), input_kinds, strict=True))
    params = [inspect.Parameter(n + "_" if n == "lambda" else n, 1) for n, _k in inputs]
    signature = inspect.Signature(params)
    real = ct.c_float if suffix else ct.c_double
    result_kind = _KIND_NAMES[codes[-1]]
    results = {"out": real, "out3": real * 3, "written": ct.c_size_t}
    result_type = results.get(result_kind, STRUCTS.get(result_kind + suffix))

    def invoke(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        converted = []
        buffer = None
        for (_param, kind), value in zip(inputs, bound.arguments.values(), strict=True):
            if kind == "buffer":
                buffer = ((real * 3) * len(value))()
                converted.extend((buffer, len(value)))
            else:
                converted.extend(_convert(kind, value, real))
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

    invoke.__name__, invoke.__signature__ = name + suffix, signature
    invoke.__doc__ = f"Call {name}{suffix}; lambda_ denotes wavelength."
    return invoke


for _name, _parameters, _codes in FUNCTIONS:
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = _factory(_name, _parameters, _suffix)
