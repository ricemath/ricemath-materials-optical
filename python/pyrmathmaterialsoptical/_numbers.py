# Copyright (c) 2026 Kevin J. Rice
"""Type-directed calls over the selected backend and the scalar C ratio ABI."""

import ctypes as ct
import inspect
import sys
from collections.abc import Callable, Iterator
from fractions import Fraction
from functools import wraps
from itertools import starmap
from typing import TYPE_CHECKING, Protocol, cast

from . import _functions, _native, _uncertain
from ._errors import check
from ._native import _KIND_NAMES
from ._number_forms import FORMS

if TYPE_CHECKING:
    from collections.abc import Iterable


class _ComplexParts(Protocol):
    """Real and imaginary inputs selected by the complex ABI parameter kind."""

    @property
    def re(self) -> object:
        """Real component."""
        ...

    @property
    def im(self) -> object:
        """Imaginary component."""
        ...


class _Ratio(ct.Structure):
    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


def _is_float32(value: object) -> bool:
    """Recognize an already loaded numpy scalar without importing numpy."""
    numpy = sys.modules.get("numpy")
    return numpy is not None and type(value) is getattr(numpy, "float32", None)


def _leaves(value: object, kind: str) -> Iterator[object]:
    """Visit only real inputs; indices, text and material records are not real arguments."""
    if kind == "real":
        yield value
    elif kind == "value_complex":
        parts: _ComplexParts = cast("_ComplexParts", value)
        yield parts.re
        yield parts.im
    elif kind.startswith(("rows", "arr")) or kind == "values":
        items: Iterable[object] = cast("Iterable[object]", value)
        for item in items:
            if kind.startswith("rows"):
                yield from cast("Iterable[object]", item)
            else:
                yield item


def _checked_float(value: object) -> object:
    """Reject loss of an integer in a mixed plain call."""
    if isinstance(value, int):
        result = float(value)
        if result != value:
            message = "integer cannot be represented exactly as a float"
            raise ValueError(message)
        return result
    return float(value) if isinstance(value, Fraction) else value


def _convert(value: object, kind: str) -> object:
    """Convert real inputs in the same layout as the existing binding."""
    if kind == "real":
        return _checked_float(value)
    if kind == "value_complex":
        parts: _ComplexParts = cast("_ComplexParts", value)
        return _functions.Complex(_checked_float(parts.re), _checked_float(parts.im))
    if kind.startswith("rows"):
        rows: Iterable[Iterable[object]] = cast("Iterable[Iterable[object]]", value)
        return [[_checked_float(v) for v in row] for row in rows]
    if kind.startswith("arr") or kind == "values":
        items: Iterable[object] = cast("Iterable[object]", value)
        return [_checked_float(v) for v in items]
    return value


def _ratio_call(name: str, values: list, *, exact: bool) -> object:
    """Call the C ratio export, checking Python integers before ctypes can wrap them."""
    ratios = []
    for value in values:
        fraction = Fraction(value)
        if not exact:
            _checked_float(fraction.numerator)
            _checked_float(fraction.denominator)
        if not all(-(2**63) <= n < 2**63 for n in (fraction.numerator, fraction.denominator)):
            message = "ratio numerator and denominator must fit signed 64 bits"
            raise OverflowError(message)
        ratios.append(_Ratio(fraction.numerator, fraction.denominator))
    result = _Ratio() if exact else ct.c_double()
    detail = _native.ErrorDetail()
    function = getattr(_native.LIB, _native.PREFIX + name + "_ratio")
    function.argtypes = [_Ratio] * len(values) + [
        ct.POINTER(type(result)),
        ct.POINTER(type(detail)),
    ]
    function.restype = ct.c_int32
    check(function(*ratios, ct.byref(result), ct.byref(detail)), detail)
    return Fraction(result.num, result.den) if isinstance(result, _Ratio) else result.value


def _wrap(name: str, plain: Callable, single: Callable, codes: str, ratio: str) -> Callable:
    """Create one dispatcher, preserving its public name and signature."""
    signature = inspect.signature(getattr(_functions, name))
    kinds = [
        _KIND_NAMES[c]
        for i, c in enumerate(codes)
        if c not in "oDcfwM" and not (c == "l" and i and codes[i - 1] in "234tvb3")
    ]

    @wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        values = list(bound.arguments.values())
        leaves = [
            v for value, kind in zip(values, kinds, strict=True) for v in _leaves(value, kind)
        ]
        if any(isinstance(v, bool) for v in leaves):
            message = "bool is not a real-number argument"
            raise TypeError(message)
        if ratio == "fixed" or not leaves or _uncertain.contains_measured(values):
            return plain(*args, **kwargs)
        if all(_is_float32(v) for v in leaves):
            return single(*args, **kwargs)
        if all(isinstance(v, (int, Fraction)) for v in leaves):
            if ratio == "-":
                message = f"{name}: no ratio form; see Number types in the Python page"
                raise TypeError(message)
            return _ratio_call(name, values, exact=ratio == "exact")
        if any(isinstance(v, (int, Fraction)) for v in leaves):
            values = list(starmap(_convert, zip(values, kinds, strict=True)))
            return plain(*values)
        return plain(*args, **kwargs)

    call.__dict__["__signature__"] = signature
    return call


def install(namespace: dict) -> None:
    """Install generated forms after backend selection, keeping existing explicit f32 names."""
    for name, _parameters, codes, f32, ratio, _c_names in FORMS:
        if f32:
            single = namespace[name + "_f32"]
            namespace[name] = _wrap(name, namespace[name], single, codes, ratio)
            namespace[name + "_f32"] = _wrap(name, single, single, codes, "fixed")
