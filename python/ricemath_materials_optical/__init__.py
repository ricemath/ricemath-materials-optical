# Copyright (c) 2026 Kevin J. Rice
"""Optical material functions backed by the native C library."""

from . import _errors, _functions, _native

_TYPES = "Complex FormulaEntry ErrorKind MaterialsOpticalError InvalidInputError NoValueError "
_TYPES += "NullPointerError PanicError UnknownError LibraryNotFoundError"
__all__: list[str] = []
__all__.extend([n + s for n, _p, _c in _functions.FUNCTIONS for s in ("", "_f32")] + [
    str(n) for n in _TYPES.split()
])
for _module in (_errors, _functions, _native):
    globals().update({n: getattr(_module, n) for n in __all__ if hasattr(_module, n)})
__version__ = getattr(_native.LIB, _native.PREFIX + "version")().decode()
