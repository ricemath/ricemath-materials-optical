# Copyright (c) 2026 Kevin J. Rice
"""Per-call error objects preserving the C boundary detail."""

from enum import IntEnum

from ._native import LIB, PREFIX, ErrorDetail

_KINDS = "OK INVALID_INPUT NO_VALUE NULL_POINTER PANIC UNKNOWN_ERROR"
ErrorKind = IntEnum("ErrorKind", _KINDS.split(), start=0)


class MaterialsOpticalError(Exception):
    """A C failure with independent detail attributes for this call."""

    def __init__(self, status: int, detail: ErrorDetail) -> None:
        self.status, self.kind = status, ErrorKind(status & 255)
        self.kind_name = getattr(LIB, PREFIX + "error_kind_name")(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        self.input_name: str | None = None
        for bit, name in enumerate(
            ("expected", "found", "index", "expected_value", "found_value")
        ):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


_CLASSES = [MaterialsOpticalError]
_NAMES = "InvalidInput NoValue NullPointer Panic Unknown"
for _stem in _NAMES.split():
    _name = _stem + "Error"
    _base = {"InvalidInput": ValueError, "NoValue": ArithmeticError}.get(
        _stem, Exception
    )
    _class = type(
        _name, (MaterialsOpticalError, _base), {"__doc__": f"C {_name} failure."}
    )
    globals()[_name] = _class
    _CLASSES.append(_class)


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the exception corresponding to a nonzero C status."""
    if code:
        raise _CLASSES[code & 255](code, detail)
