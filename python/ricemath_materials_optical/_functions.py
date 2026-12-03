# Copyright (c) 2026 Kevin J. Rice
"""Public wrappers generated from one ABI-ordered parameter table."""

import ctypes as ct
import inspect
from collections.abc import Callable
from dataclasses import dataclass

from ._errors import check
from ._native import LIB, PREFIX, PROTOTYPES, STRUCTS, ErrorDetail


@dataclass(frozen=True)
class Complex:
    """Complex value with unchanged native component bits."""

    re: float
    im: float


@dataclass(frozen=True)
class FormulaEntry:
    """Parsed formula with owned references and zero-padded coefficients."""

    formula: int
    range_um: tuple[float, ...]
    coefficients: tuple[float, ...]
    count: int
    references: str


FUNCTIONS = tuple(
    line.split(" ", 1)
    for line in """
brendel_bormann omega,omega_p,f0,gamma0,oscillators
cauchy lambda_,a,terms
conrady lambda_,a,b,c
herzberger lambda_,c
cauchy_derivatives lambda_,a,terms
conrady_derivatives lambda_,a,b,c
herzberger_derivatives lambda_,c
group_index lambda_,n,dn_dlambda_
group_velocity_dispersion lambda_,d2n_dlambda_2
dispersion_parameter lambda_,d2n_dlambda_2
abbe_number n_d,n_f,n_c
gas lambda_,a,terms
retro lambda_,c
exotic lambda_,c
gas_derivatives lambda_,a,terms
retro_derivatives lambda_,c
exotic_derivatives lambda_,c
parse_formula text
parse_tabulated text,out
""".strip().splitlines()
)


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
    all_kinds = dict(PROTOTYPES)[name].split(",")
    input_kinds = [
        k for k in all_kinds if k not in ("len", "out", "out3", "complex", "formula", "written")
    ]
    inputs = list(zip(parameters.split(","), input_kinds, strict=True))
    signature = inspect.Signature(
        [
            inspect.Parameter(
                n + "_" if n == "lambda" else n,
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
            )
            for n, _ in inputs
        ],
    )
    real = ct.c_float if suffix else ct.c_double
    result_kind = all_kinds[-1]
    result_type = {"out": real, "out3": real * 3, "written": ct.c_size_t}.get(
        result_kind,
        STRUCTS.get(result_kind + suffix),
    )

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
            return FormulaEntry(
                result.formula,
                tuple(result.range_um),
                tuple(result.coefficients),
                result.count,
                ct.string_at(result.references, result.references_len).decode("utf-8"),
            )
        if result_kind == "complex":
            return Complex(result.re, result.im)
        return tuple(result) if result_kind == "out3" else result.value

    invoke.__name__, invoke.__doc__, invoke.__signature__ = (
        name + suffix,
        (f"Call {name} at {'f32' if suffix else 'f64'} precision; lambda_ is wavelength."),
        signature,
    )
    return invoke


for _name, _parameters in FUNCTIONS:
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = _factory(_name, _parameters, _suffix)
