# Copyright (c) 2026 Kevin J. Rice
"""Caller-owned uncertain numbers: C propagation with the caller's own arithmetic.

An argument is measured when it has the attributes ``nominal`` and ``std_dev``. This module is
reached only after the plain numeric path has rejected an argument. It imports no uncertainty
package: the result is ``value + sum(g[i] * (x[i] - x[i].nominal))`` in the caller's types.
A caller type may add a method ``covariance(other)`` to pass correlations to C.
"""

import ctypes as ct
import math
import warnings
from collections.abc import Callable, Iterator, Sequence
from dataclasses import field, make_dataclass
from importlib import import_module
from typing import Any, Protocol, SupportsFloat, TypeGuard, cast, overload

from ._errors import MaterialsOpticalError, check
from ._native import LIB, ErrorDetail, Material


class NearLimitWarning(UserWarning):
    """The two-standard-deviation interval of an input crosses a limit or a seam."""


class UnavailableError(ArithmeticError):
    """No output of the call has a usable uncertainty."""


_COMPLEX: list = []


def _complex_class() -> type:
    """Build UncertainComplex, a subclass of Complex, on first use (Complex lives in _functions)."""
    if not _COMPLEX:
        # Late: _functions imports this module, so it cannot be imported at the top.
        complex_base = import_module("._functions", __package__).Complex
        fields = [("unavailable", dict, field(default_factory=dict))]
        _COMPLEX.append(
            make_dataclass(
                "UncertainComplex", fields, bases=(complex_base,), frozen=True
            )
        )
    return _COMPLEX[0]


class UncertainTriple(Sequence):
    """The values n, dn and d2n; ``unavailable`` maps a field name to the reason."""

    __slots__ = ("_values", "unavailable")

    def __init__(self, values: Sequence, unavailable: dict) -> None:
        """Keep the three values and the reasons for the unavailable fields."""
        self._values = tuple(values)
        self.unavailable = unavailable

    def __len__(self) -> int:
        """Return the number of values."""
        return len(self._values)

    @overload
    def __getitem__(self, index: int) -> Any: ...

    @overload
    def __getitem__(self, index: slice) -> Sequence: ...

    def __getitem__(self, index: int | slice) -> Any:
        """Return one value, or a slice of the values."""
        return self._values[index]

    def __iter__(self) -> Iterator:
        """Iterate over the values."""
        return iter(self._values)

    def __repr__(self) -> str:
        """Return the values and the reasons."""
        return f"UncertainTriple({self._values!r}, unavailable={self.unavailable!r})"


_NAMES = (
    "absorption_coefficient extinction_coefficient photon_energy_ev wavelength_um "
    "wavenumber_per_cm wavelength_from_wavenumber_um frequency_thz wavelength_from_frequency_um "
    "permittivity_from_nk nk_from_permittivity drude tauc_lorentz conrady conrady_derivatives "
    "group_index group_velocity_dispersion dispersion_parameter abbe_number refractive_index"
)
SCOPED = frozenset(_NAMES.split())
_OUTPUTS = {
    "permittivity_from_nk": ("re", "im"),
    "nk_from_permittivity": ("re", "im"),
    "drude": ("re", "im"),
    "tauc_lorentz": ("re", "im"),
    "conrady_derivatives": ("n", "dn", "d2n"),
}
_ready: set[str] = set()


class _Measured(Protocol):
    """A caller-owned uncertain number: nominal and std_dev, with its own arithmetic."""

    nominal: float
    std_dev: float


def is_measured(value: object) -> TypeGuard[_Measured]:
    """Return True when value exposes nominal and std_dev."""
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def contains_measured(value: object, depth: int = 4) -> bool:
    """Return True when value, or an item of a nested sequence, is measured."""
    if is_measured(value):
        return True
    if hasattr(value, "re") and hasattr(value, "im"):
        return any(is_measured(getattr(value, part)) for part in ("re", "im"))
    if depth and isinstance(value, (list, tuple)):
        return any(contains_measured(v, depth - 1) for v in value)
    return False


def _labels(name: str, parameters: str) -> list[str]:
    names = [n + "_" if n == "lambda" else n for n in parameters.split(",")]
    if name == "nk_from_permittivity":
        return ["eps.re", "eps.im"]
    return names[1:] if name == "refractive_index" else names


def _function(name: str) -> Callable[..., int]:
    function = getattr(LIB, "rm_materials_optical_" + name + "_propagate")
    if name not in _ready:
        dp, ip = ct.POINTER(ct.c_double), ct.POINTER(ct.c_int32)
        args = [dp, dp, dp, dp, dp, ip, dp, ct.POINTER(ErrorDetail)]
        if name == "refractive_index":
            args.insert(0, ct.POINTER(Material))
        function.argtypes = args
        function.restype = ct.c_int32
        _ready.add(name)
    return function


def _read(label: str, value: SupportsFloat | _Measured) -> tuple[float, float, bool]:
    """Return nominal, standard deviation and the measured flag of one input."""
    if is_measured(value):
        try:
            return float(value.nominal), float(value.std_dev), True
        except (TypeError, ValueError) as error:
            message = f"input {label}: nominal and std_dev must be numbers"
            raise TypeError(message) from error
    try:
        return float(cast(SupportsFloat, value)), 0.0, False
    except (TypeError, ValueError) as error:
        message = f"input {label}: expected a number or a measured value"
        raise TypeError(message) from error


def _correlations(
    items: list, sds: list[float], flags: list[bool]
) -> "ct.Array[ct.c_double] | None":
    """Return a row-major correlation array when correlated inputs expose covariance, else None."""
    count = len(items)
    matrix = [[1.0 if i == j else 0.0 for j in range(count)] for i in range(count)]
    found = False
    for i in range(count):
        for j in range(i + 1, count):
            if not (flags[i] and flags[j] and sds[i] > 0.0 and sds[j] > 0.0):
                continue
            if items[i] is items[j]:
                matrix[i][j] = matrix[j][i] = 1.0
                found = True
            elif hasattr(items[i], "covariance"):
                value = float(items[i].covariance(items[j])) / (sds[i] * sds[j])
                matrix[i][j] = matrix[j][i] = value
                found = value != 0.0 or found
    return (
        (ct.c_double * (count * count))(*(v for row in matrix for v in row))
        if found
        else None
    )


def propagate(name: str, parameters: str, bound: dict, material: object) -> object:
    """Call the C propagation of ``name`` and build the result with the caller's arithmetic."""
    labels = _labels(name, parameters)
    values = list(bound.values())
    if name == "refractive_index":
        values = values[1:]
    elif name == "nk_from_permittivity":
        values = [values[0].re, values[0].im]
    reads = [_read(label, v) for label, v in zip(labels, values, strict=True)]
    count, outputs = len(reads), _OUTPUTS.get(name, ("value",))
    nominal = (ct.c_double * count)(*(r[0] for r in reads))
    sds = (ct.c_double * count)(*(r[1] for r in reads))
    corr = _correlations(values, [r[1] for r in reads], [r[2] for r in reads])
    size = len(outputs)
    out = [(ct.c_double * size)(), (ct.c_double * size)(), (ct.c_int32 * size)()]
    grad, detail = (ct.c_double * (size * count))(), ErrorDetail()
    arguments = [nominal, sds, corr, *out, grad, ct.byref(detail)]
    if name == "refractive_index":
        arguments.insert(0, ct.byref(cast(Material, material)))
    code = _function(name)(*arguments)
    try:
        check(code, detail)
    except MaterialsOpticalError as error:
        if error.position is not None and 0 <= error.position < count:
            error.input_name = labels[error.position]
            error.args = (f"{error.args[0]} (input {error.input_name})",)
        raise
    return _build(name, outputs, (labels, values, reads), out, grad)


def _build(
    name: str,
    outputs: tuple,
    inputs: tuple[list, list, list],
    out: list,
    grad: "ct.Array[ct.c_double]",
) -> object:
    labels, values, reads = inputs
    count, results, unavailable = len(reads), [], {}
    text = LIB.rm_materials_optical_note_text
    text.restype = ct.c_char_p
    for k, output in enumerate(outputs):
        note = out[2][k]
        kind, position = note & 255, (note >> 8) - 1
        subject = labels[position] if 0 <= position < count else "an input"
        if kind == 1:
            message = (
                f"{name}: output {output}: input {subject} is near a limit or seam"
            )
            warnings.warn(message, NearLimitWarning, stacklevel=4)
        row = grad[k * count : (k + 1) * count]
        if kind == 2 or math.isnan(out[0][k]) or any(math.isnan(g) for g in row):
            unavailable[output] = text(note).decode() + f" (input {subject})"
            results.append(None)
            continue
        terms = [
            g * (x - x.nominal)
            for g, x, r in zip(row, values, reads, strict=True)
            if r[2]
        ]
        results.append(out[0][k] + sum(terms))
    if all(r is None for r in results):
        message = f"{name}: no usable uncertainty: {unavailable}"
        raise UnavailableError(message)
    if len(outputs) == 1:
        return results[0]
    if name == "conrady_derivatives":
        return UncertainTriple(results, unavailable)
    return _complex_class()(results[0], results[1], unavailable)
