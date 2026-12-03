"""Package import contract."""

import ricemath_materials_optical as optical


def test_package_exports():
    """Given the package, when imported, then it exposes the first wrapper."""
    assert callable(optical.cauchy)
