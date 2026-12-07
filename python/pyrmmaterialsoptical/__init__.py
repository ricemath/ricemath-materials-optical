# Copyright (c) 2026 Kevin J. Rice
"""Optical material functions: the pyo3 module when present, else the C library through ctypes.

RICEMATH_MATERIALS_OPTICAL_PYO3 may name a folder that holds a built ``_native_pyo3`` module.
A name that the pyo3 module does not have yet comes from the ctypes layer.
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
    _ctypes = []
    _PROBES = {"raise_core_error", "class_for_status"}
    __all__ = [n for n in dir(_pyo3) if n[:1] != "_" and n not in _PROBES]
else:
    _ctypes = [_errors, _functions, _native]
    __all__ = list(_functions.exports)

_layers = ([_pyo3] if _pyo3 is not None else []) + _ctypes
for _name in __all__:
    globals()[_name] = getattr(next(m for m in _layers if hasattr(m, _name)), _name)
BACKEND = "ctypes" if _pyo3 is None else "pyo3"
if _pyo3 is None:
    __version__ = getattr(_native.LIB, _native.PREFIX + "version")().decode()
else:
    __version__ = _pyo3.__version__
