# Copyright (c) 2026 Kevin J. Rice
"""Given caller-owned measured numbers, when scoped functions run, then C gradients propagate."""

import ctypes
import inspect
import math
import sys
import warnings
from typing import Any, cast

import pyrmathmaterialsoptical as api
import pytest
from pyrmathmaterialsoptical import _uncertain

# The result type of an uncertain call is the caller's own; the tests read it loosely.
loose: Any = cast(Any, api)


class Affine:
    """A small correlated test class: nominal plus coefficients on independent unit sources."""

    def __init__(self, nominal: float, terms: dict) -> None:
        """Keep the nominal value and the coefficients."""
        self.nominal, self.terms = nominal, terms

    @property
    def std_dev(self) -> float:
        """Return the standard deviation of independent unit sources."""
        return math.sqrt(sum(c * c for c in self.terms.values()))

    def covariance(self, other: "Affine") -> float:
        """Return the covariance with another value."""
        return sum(c * other.terms.get(k, 0.0) for k, c in self.terms.items())

    def _combine(self, other: "Affine | float", sign: float) -> "Affine":
        if not isinstance(other, Affine):
            other = Affine(float(other), {})
        keys = self.terms.keys() | other.terms.keys()
        terms = {
            k: self.terms.get(k, 0.0) + sign * other.terms.get(k, 0.0) for k in keys
        }
        return Affine(self.nominal + sign * other.nominal, terms)

    def __add__(self, other: "Affine | float") -> "Affine":
        """Add a value."""
        return self._combine(other, 1.0)

    __radd__ = __add__

    def __sub__(self, other: "Affine | float") -> "Affine":
        """Subtract a value."""
        return self._combine(other, -1.0)

    def __rsub__(self, other: float) -> "Affine":
        """Subtract this value from a number."""
        return Affine(float(other), {}) - self

    def __mul__(self, factor: float) -> "Affine":
        """Scale by a number."""
        return Affine(
            self.nominal * factor, {k: c * factor for k, c in self.terms.items()}
        )

    __rmul__ = __mul__


def test_plain_unchanged_and_no_inspection() -> None:
    """Given plain numbers, when called, then attributes are not read and no package is imported."""
    assert api.absorption_coefficient(2.0, 3.0) == api.absorption_coefficient(
        k=2.0, lambda_=3.0
    )
    assert "pyrmathuncertain" not in sys.modules
    parameters = inspect.signature(api.absorption_coefficient).parameters
    assert list(parameters) == ["k", "lambda_"]


def test_mixed_inputs_match_plain_nominal_and_gradient() -> None:
    """Given a measured k and plain lambda, then nominal bits match and sd follows the gradient."""
    k = Affine(0.5, {"a": 0.01})
    result = api.absorption_coefficient(k, 2.0)
    plain = api.absorption_coefficient(0.5, 2.0)
    assert result.nominal == plain
    expected = api.absorption_coefficient(0.51, 2.0) - plain
    assert result.std_dev == pytest.approx(abs(expected), rel=1e-6)


def test_each_position_and_lambda() -> None:
    """Given the measured number at the second position, then the call works."""
    lam = Affine(2.0, {"a": 0.02})
    result = api.absorption_coefficient(0.5, lam)
    assert result.nominal == api.absorption_coefficient(0.5, 2.0)
    assert result.std_dev > 0.0


def test_correlation_survives_composition() -> None:
    """Given one input reused in two calls, when subtracted, then correlations cancel."""
    lam = Affine(2.0, {"a": 0.02})
    a = loose.wavenumber_per_cm(lam)
    b = loose.wavenumber_per_cm(lam)
    assert (a - b).std_dev == pytest.approx(0.0, abs=1e-9)
    assert (a + b).std_dev == pytest.approx(2.0 * a.std_dev, rel=1e-12)


def test_covariance_is_passed_to_c() -> None:
    """Given two correlated inputs with covariance, then the sd differs from the independent one."""
    x = Affine(1.5, {"a": 0.01})
    y = Affine(2.0, {"a": 0.01})
    z = Affine(2.0, {"b": 0.01})
    correlated = api.group_index(2.0, x, 0.0)
    assert correlated.nominal == api.group_index(2.0, 1.5, 0.0)
    both = api.abbe_number(x, y, 1.4)
    independent = api.abbe_number(x, z, 1.4)
    assert both.std_dev != independent.std_dev


def test_complex_and_derivative_shapes() -> None:
    """Given measured inputs, then structured results hold measured fields."""
    out = loose.drude(Affine(1.0, {"a": 0.01}), 1.0, 2.0, 0.1)
    assert isinstance(out, api.Complex)
    assert out.re.nominal == api.drude(1.0, 1.0, 2.0, 0.1).re
    assert out.unavailable == {}
    triple = loose.conrady_derivatives(Affine(1.0, {"a": 0.01}), 1.5, 0.01, 0.02)
    assert len(triple) == 3
    assert triple.unavailable == {}
    eps = loose.permittivity_from_nk(Affine(1.5, {"a": 0.01}), 0.1)
    assert eps.re.nominal == api.permittivity_from_nk(1.5, 0.1).re
    nk = loose.nk_from_permittivity(api.Complex(Affine(2.0, {"a": 0.01}), 0.5))
    assert nk.re.nominal == api.nk_from_permittivity(api.Complex(2.0, 0.5)).re


def test_errors_name_the_input() -> None:
    """Given an invalid std_dev, then the error names std_dev and the input."""

    class Bad:
        nominal = 1.0
        std_dev = -1.0

    with pytest.raises(api.InvalidInputError) as caught:
        api.absorption_coefficient(Bad(), 2.0)
    assert "std_dev" in str(caught.value)
    with pytest.raises(api.MaterialsOpticalError):
        api.absorption_coefficient(Affine(1.0, {"a": 0.1}), -2.0)


loose: Any = api


def test_non_number_without_attributes_keeps_plain_error() -> None:
    """Given a text argument, then the plain TypeError is raised."""
    with pytest.raises((TypeError, ctypes.ArgumentError)):
        loose.absorption_coefficient("x", 2.0)


def test_batch_and_f32_reject_measured() -> None:
    """Given measured numbers in a batch or an _f32 call, then a clear TypeError."""
    with pytest.raises(TypeError, match="uncertain numbers are not accepted"):
        loose.cauchy(1.0, 1.5, [[Affine(1.0, {"a": 0.1}), 2.0]])
    with pytest.raises(TypeError, match="uncertain numbers are not accepted"):
        loose.absorption_coefficient_f32(Affine(1.0, {"a": 0.1}), 2.0)


def test_warning_class_and_unavailable_error() -> None:
    """Given the module, then NearLimitWarning is a UserWarning and a refractive index works."""
    assert issubclass(_uncertain.NearLimitWarning, UserWarning)
    assert issubclass(_uncertain.UnavailableError, ArithmeticError)
    material = api.find("BK7") if hasattr(api, "find") else None
    if material is not None:
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            result = api.refractive_index(material, Affine(0.6, {"a": 0.001}))
        assert result.nominal == api.refractive_index(material, 0.6)
