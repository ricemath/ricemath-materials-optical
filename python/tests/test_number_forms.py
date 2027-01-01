# Copyright (c) 2026 Kevin J. Rice
"""Given Python numbers, when dispatched, then the declared numeric form is used."""

from fractions import Fraction

import pyrmathmaterialsoptical as api
import pytest


def test_exact_integer_and_fraction() -> None:
    """Given exact inputs, when called, then the result remains a Fraction."""
    assert api.wavenumber_per_cm(2) == Fraction(5000)
    assert isinstance(api.wavenumber_per_cm(2), Fraction)
    assert api.wavenumber_per_cm(Fraction(2, 3)) == Fraction(15000)


def test_rounded_integer_rejects_loss() -> None:
    """Given an unrepresentable integer, when rounded, then conversion fails."""
    with pytest.raises((ValueError, OverflowError)):
        api.photon_energy_ev(2**53 + 1)
    with pytest.raises((ValueError, OverflowError)):
        api.absorption_coefficient(2**53 + 1, 2.0)


def test_bool_is_refused() -> None:
    """Given bool in a real argument, when called, then it is refused."""
    with pytest.raises(TypeError):
        api.photon_energy_ev(lambda_um=True)
