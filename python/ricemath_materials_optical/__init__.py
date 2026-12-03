"""Optical material functions backed by the native C library."""

from . import _errors, _functions
from ._native import LIB, PREFIX

__all__ = [n + s for n, _ in _functions.FUNCTIONS for s in ("", "_f32")] + [
    "Complex",
    "FormulaEntry",
    "ErrorKind",
    "MaterialsOpticalError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "LibraryNotFoundError",
]
from ._native import LibraryNotFoundError

for _name in __all__:
    globals()[_name] = getattr(_functions, _name, getattr(_errors, _name, LibraryNotFoundError))
__version__ = getattr(LIB, PREFIX + "version")().decode()
