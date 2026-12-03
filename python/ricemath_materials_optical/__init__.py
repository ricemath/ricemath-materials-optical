# Copyright (c) 2026 Kevin J. Rice
"""Optical material functions backed by the native C library."""

from . import _errors, _functions, _native
from ._functions import EXPORTS as __all__

for _module in (_errors, _functions, _native):
    globals().update({n: getattr(_module, n) for n in __all__ if hasattr(_module, n)})
__version__ = getattr(_native.LIB, _native.PREFIX + "version")().decode()
