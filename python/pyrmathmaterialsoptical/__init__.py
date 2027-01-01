# Copyright (c) 2026 Kevin J. Rice
"""Optical material functions: the pyo3 module when present, else the C library through ctypes.

RICEMATH_MATERIALS_OPTICAL_PYO3 may name a folder that holds a built ``_native_pyo3`` module.
The pyo3 module serves the package only when it has every function of the ctypes layer, so the
package never mixes the result and error classes of two layers.
"""

import os
from collections.abc import Callable
from functools import wraps
from importlib import import_module

from . import _errors, _functions, _native, _numbers, _uncertain

_FOLDER = os.environ.get("RICEMATH_MATERIALS_OPTICAL_PYO3")
if _FOLDER and _FOLDER not in __path__:
    __path__.append(_FOLDER)
try:
    _pyo3 = import_module(__name__ + "._native_pyo3")
except ImportError:
    _pyo3 = None

_EXPORTS = [*_functions.exports, "NearLimitWarning", "UnavailableError"]
_FORMS = [n + s for n, _p, _c in _native.PROTOTYPES for s in ("", "_f32")]
if _pyo3 is not None and all(hasattr(_pyo3, n) for n in _FORMS):
    _LAYERS = [_pyo3, _errors, _functions, _native, _numbers, _uncertain]
    BACKEND = "pyo3"
    __version__ = _pyo3.__version__
else:
    _LAYERS = [_errors, _functions, _native, _numbers, _uncertain]
    BACKEND = "ctypes"
    __version__ = getattr(_native.LIB, _native.PREFIX + "version")().decode()

for _name in _EXPORTS:
    globals()[_name] = getattr(next(m for m in _LAYERS if hasattr(m, _name)), _name)
globals()["__all__"] = _EXPORTS


def _with_uncertainty(
    plain: Callable[..., object], fallback: Callable[..., object]
) -> Callable[..., object]:
    """Wrap a pyo3 function: only after it rejects an argument, hand measured values to ctypes."""

    @wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        try:
            return plain(*args, **kwargs)
        except TypeError:
            if _uncertain.contains_measured([*args, *kwargs.values()]):
                return fallback(*args, **kwargs)
            raise

    return call


if BACKEND == "pyo3":
    for _name in _FORMS:
        globals()[_name] = _with_uncertainty(globals()[_name], getattr(_functions, _name))


_numbers.install(globals())
