# Copyright (c) 2026 Kevin J. Rice
"""Per-call error objects preserving the C boundary detail."""

from enum import IntEnum

from ._native import LIB, PREFIX, ErrorDetail


class ErrorKind(IntEnum):
    """Fixed C status kinds."""

    OK = 0
    INVALID_INPUT = 1
    NO_VALUE = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5


class MaterialsOpticalError(Exception):
    """A C failure with independent detail attributes for this call."""

    def __init__(self, status: int, detail: ErrorDetail) -> None:
        self.status = status
        self.kind = ErrorKind(status & 255)
        self.kind_name = getattr(LIB, PREFIX + "error_kind_name")(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(MaterialsOpticalError, ValueError):
    """An input violates the core rules."""


class NoValueError(MaterialsOpticalError, ArithmeticError):
    """The computation has no finite value."""


class NullPointerError(MaterialsOpticalError):
    """A required C pointer was null."""


class PanicError(MaterialsOpticalError):
    """The C boundary caught a panic."""


class UnknownError(MaterialsOpticalError):
    """The C boundary reported an unknown failure."""


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the exception corresponding to a nonzero C status."""
    if code:
        classes = (
            MaterialsOpticalError,
            InvalidInputError,
            NoValueError,
            NullPointerError,
            PanicError,
            UnknownError,
        )
        raise classes[code & 255](code, detail)
