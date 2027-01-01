# Copyright (c) 2026 Kevin J. Rice
"""Optical material functions: the pyo3 module when present, else the C library through ctypes.

RICEMATH_MATERIALS_OPTICAL_PYO3 may name a folder that holds a built ``_native_pyo3`` module.
Available compiled functions serve plain calls; ctypes provides the remaining functions.
Results and failures keep the public classes of the ctypes layer for both backends.
"""

import os
from collections.abc import Callable
from functools import wraps
from importlib import import_module
from typing import TYPE_CHECKING, cast

from . import _errors, _functions, _native, _numbers, _uncertain

if TYPE_CHECKING:
    from ._numbers import _ComplexParts

_FOLDER = os.environ.get("RICEMATH_MATERIALS_OPTICAL_PYO3")
if _FOLDER and _FOLDER not in __path__:
    __path__.append(_FOLDER)
try:
    _pyo3 = import_module(__name__ + "._native_pyo3")
except ImportError:
    _pyo3 = None

_EXPORTS = [*_functions.exports, "NearLimitWarning", "UnavailableError"]
_FORMS = [n + s for n, _p, _c in _native.PROTOTYPES for s in ("", "_f32")]
_LAYERS = [_errors, _functions, _native, _uncertain]
if _pyo3 is not None:
    BACKEND = "pyo3"
    __version__ = _pyo3.__version__
else:
    BACKEND = "ctypes"
    __version__ = getattr(_native.LIB, _native.PREFIX + "version")().decode()

for _name in _EXPORTS:
    globals()[_name] = getattr(next(m for m in _LAYERS if hasattr(m, _name)), _name)
globals()["__all__"] = _EXPORTS


def _with_uncertainty(
    plain: Callable[..., object], fallback: Callable[..., object]
) -> Callable[..., object]:
    """Keep public result/error classes and hand measured inputs to their existing binding."""
    module = _pyo3
    assert module is not None

    @wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        try:
            result = plain(*args, **kwargs)
        except module.MaterialsOpticalError as error:
            detail = _native.ErrorDetail()
            detail.field, detail.reason = error.name.encode(), error.reason.encode()
            fields = ("expected", "found", "index", "expected_value", "found_value")
            for bit, field in enumerate(fields):
                if hasattr(error, field):
                    detail.set |= 1 << bit
                    setattr(detail, field, getattr(error, field))
            _errors.check(error.status, detail)
            raise
        except TypeError:
            if _uncertain.contains_measured([*args, *kwargs.values()]):
                return fallback(*args, **kwargs)
            raise
        if isinstance(result, module.Complex):
            parts = cast("_ComplexParts", result)
            return _functions.Complex(parts.re, parts.im)
        return result

    return call


if BACKEND == "pyo3":
    for _name in _FORMS:
        if hasattr(_pyo3, _name):
            globals()[_name] = _with_uncertainty(getattr(_pyo3, _name), getattr(_functions, _name))


_numbers.install(globals())
