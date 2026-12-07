# Copyright (c) 2026 Kevin J. Rice
"""Optical material functions: the pyo3 module when present, else the C library through ctypes.

RICEMATH_MATERIALS_OPTICAL_PYO3 may name a folder that holds a built ``_native_pyo3`` module.
The pyo3 module serves the package only when it has every function of the ctypes layer, so the
package never mixes the result and error classes of two layers.
"""

import os
from importlib import import_module

_FOLDER = os.environ.get("RICEMATH_MATERIALS_OPTICAL_PYO3")
if _FOLDER and _FOLDER not in __path__:
    __path__.append(_FOLDER)
try:
    _pyo3 = import_module(__name__ + "._native_pyo3")
except ImportError:
    _pyo3 = None

try:
    from . import _errors, _functions, _native
except OSError:
    if _pyo3 is None:
        raise
    _PROBES = {"raise_core_error", "class_for_status"}
    _EXPORTS = [n for n in dir(_pyo3) if n[:1] != "_" and n not in _PROBES]
    _LAYERS = [_pyo3]
    BACKEND = "pyo3"
    __version__ = _pyo3.__version__
else:
    _EXPORTS = list(_functions.exports)
    _FORMS = [n + s for n, _p, _c in _native.PROTOTYPES for s in ("", "_f32")]
    if _pyo3 is not None and all(hasattr(_pyo3, n) for n in _FORMS):
        _LAYERS = [_pyo3, _errors, _functions, _native]
        BACKEND = "pyo3"
        __version__ = _pyo3.__version__
    else:
        _LAYERS = [_errors, _functions, _native]
        BACKEND = "ctypes"
        __version__ = getattr(_native.LIB, _native.PREFIX + "version")().decode()

for _name in _EXPORTS:
    globals()[_name] = getattr(next(m for m in _LAYERS if hasattr(m, _name)), _name)
globals()["__all__"] = _EXPORTS
