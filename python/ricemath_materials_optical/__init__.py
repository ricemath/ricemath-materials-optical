# Copyright (c) 2026 Kevin J. Rice
"""Optical material functions backed by the native C library."""

from . import _errors, _functions, _native

__all__ = [n + s for n, _p, _c in _functions.FUNCTIONS for s in ("", "_f32")]
__all__ += [
    "Complex",
    "ErrorKind",
    "FormulaEntry",
    "InvalidInputError",
    "MaterialsOpticalError",
    "NoValueError",
]
__all__ += ["LibraryNotFoundError", "NullPointerError", "PanicError", "UnknownError"]
for _module in (_errors, _functions, _native):
    globals().update({n: getattr(_module, n) for n in __all__ if hasattr(_module, n)})
__version__ = getattr(_native.LIB, _native.PREFIX + "version")().decode()
