# Copyright (c) 2026 Kevin J. Rice
"""Per-call error objects preserving the C boundary detail."""

from enum import IntEnum

from ._native import LIB, PREFIX, ErrorDetail


class ErrorKind(IntEnum):
    """The kind of a C status: its low byte, in the order of the C ABI."""

    OK = 0
    INVALID_INPUT = 1
    NO_VALUE = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5


class MaterialsOpticalError(Exception):
    """A C failure with independent detail attributes for this call."""

    status: int
    kind: ErrorKind
    kind_name: str
    name: str
    reason: str
    position: int | None

    def __init__(self, status: int, detail: ErrorDetail) -> None:
        self.status, self.kind = status, ErrorKind(status & 255)
        self.kind_name = getattr(LIB, PREFIX + "error_kind_name")(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(MaterialsOpticalError, ValueError):
    """C InvalidInputError failure."""


class NoValueError(MaterialsOpticalError, ArithmeticError):
    """C NoValueError failure."""


class NullPointerError(MaterialsOpticalError, Exception):
    """C NullPointerError failure."""


class PanicError(MaterialsOpticalError, Exception):
    """C PanicError failure."""


class UnknownError(MaterialsOpticalError, Exception):
    """C UnknownError failure."""


# Indexed by the low byte of a nonzero C status: 1 is InvalidInput, and so on.
_CLASSES: list[type[MaterialsOpticalError]] = [
    MaterialsOpticalError,
    InvalidInputError,
    NoValueError,
    NullPointerError,
    PanicError,
    UnknownError,
]


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the exception corresponding to a nonzero C status."""
    if code:
        raise _CLASSES[code & 255](code, detail)
