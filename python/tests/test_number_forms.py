# Copyright (c) 2026 Kevin J. Rice
"""Given Python numbers, when dispatched, then the declared numeric form is used."""

import ast
import csv
import operator
import subprocess
import sys
from collections.abc import Callable
from fractions import Fraction
from pathlib import Path

import pyrmathmaterialsoptical as api
import pytest
from pyrmathmaterialsoptical import _functions, _native
from pyrmathmaterialsoptical._number_forms import FORMS

ROOT = Path(__file__).resolve().parents[2]
PAGE = (ROOT / "python/README.md").read_text()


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
    with pytest.raises(TypeError):
        api.photon_energy_ev_f32(lambda_um=True)


def _rows() -> dict:
    """Read the independent declared list, rather than treating generated metadata as truth."""
    with (ROOT / "docs/number-forms.tsv").open() as source:
        return {row["function"]: row for row in csv.DictReader(source, delimiter="\t")}


def _example(name: str) -> tuple:
    """Translate the table's Rust example syntax into the existing Python input layout."""
    text = _rows()[name]["example"]
    if name == "parse_formula":
        return (text.replace("\\n", "\n"),)
    if name == "parse_tabulated":
        return (text.split(", &mut", 1)[0].replace("\\n", "\n"), [None, None])
    if name == "refractive_index":
        return (api.material(0), float(text.rsplit(",", 1)[1]))
    if name == "nk_from_permittivity":
        return (api.Complex(*ast.literal_eval(text.split("::new", 1)[1])),)
    if name == "find":
        return (text,)
    return ast.literal_eval("(" + text.replace("&", "") + ",)")


def _map(value: object, convert: Callable) -> object:
    """Change floating inputs recursively, keeping indices and material structures intact."""
    if isinstance(value, float):
        return convert(value)
    if isinstance(value, (tuple, list)):
        return [_map(v, convert) for v in value]
    if isinstance(value, api.Complex):
        return api.Complex(convert(value.re), convert(value.im))
    return value


def _exact(formula: str, parameters: str, values: list) -> Fraction:
    """Evaluate the exact arithmetic expression from the table with Fraction operations."""
    variables = dict(zip(parameters.split(","), values, strict=True))
    operations = {
        ast.Add: operator.add,
        ast.Sub: operator.sub,
        ast.Mult: operator.mul,
        ast.Div: operator.truediv,
    }

    def visit(node: ast.expr) -> Fraction:
        if isinstance(node, ast.Name):
            return Fraction(variables[node.id])
        if isinstance(node, ast.Constant):
            assert isinstance(node.value, (int, float))
            return Fraction(node.value)
        assert isinstance(node, ast.BinOp)
        return operations[type(node.op)](visit(node.left), visit(node.right))

    return visit(ast.parse(formula, mode="eval").body)


@pytest.mark.parametrize(("name", "parameters", "codes", "single", "ratio", "_c_names"), FORMS)
def test_table_coverage_and_examples(
    name: str, parameters: str, codes: str, *, single: bool, ratio: str, _c_names: tuple
) -> None:
    """Given each bound table example, when its forms run, then none is absent or changed."""
    row = _rows()[name]
    args = _example(name)
    function = getattr(api, name)
    assert function(*args) == getattr(_functions, name)(*args)
    if single:
        numpy = pytest.importorskip("numpy")
        converted = [_map(v, numpy.float32) for v in args]
        if name not in ("parse_formula", "parse_tabulated"):
            assert function(*converted) == getattr(api, name + "_f32")(*args)
        else:
            assert getattr(api, name + "_f32")(*args) == getattr(_functions, name + "_f32")(*args)
    if ratio == "-":
        assert name in PAGE or row["ratio"] == "-"
        return
    assert row["ratio"] == ratio
    assert codes == "r" * len(args) + "o"
    for values in ([Fraction(str(v)) for v in args], [Fraction(str(v)).numerator for v in args]):
        result = function(*values)
        if ratio == "exact":
            assert isinstance(result, Fraction)
            assert result == _exact(row["formula"], parameters, values)
        else:
            assert result == getattr(_functions, name)(*[float(v) for v in values])


def test_generated_coverage_matches_table_and_header() -> None:
    """Given generated declarations, when independently checked, then no binding form is lost."""
    table = _rows()
    header = (ROOT / "capi/include/ricemath_materialsoptical.h").read_text()
    assert {r[0] for r in FORMS} == {r[0] for r in _native.PROTOTYPES}
    bound = {r[0] for r in FORMS}
    for name, row in table.items():
        if name not in bound and any(row[k] != "-" for k in ("f64", "f32", "ratio", "integer")):
            assert row["module"] == "batch"
            assert "batch operations" in PAGE
    for name, _parameters, _codes, single, ratio, c_names in FORMS:
        assert single == (table[name]["f32"] != "-")
        available = f"rm_materialsoptical_{name}_ratio(" in header
        assert (ratio != "-") == available
        if available:
            assert c_names == (name + "_ratio", name + "_i64")
        assert name in vars(api)["__all__"]
        assert name + "_ratio" not in vars(api)["__all__"]
        assert name + "_i64" not in vars(api)["__all__"]


def test_no_numpy_import() -> None:
    """Given a fresh interpreter, when the package runs, then numpy stays unloaded."""
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys; import pyrmathmaterialsoptical as p; "
                "assert p.wavenumber_per_cm(2.0) == 5000.0; assert 'numpy' not in sys.modules"
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
        timeout=10,
    )
    assert result.returncode == 0, result.stderr


def test_denominator_zero_and_float32_overflow() -> None:
    """Given invalid numeric limits, when constructed or called, then errors remain visible."""
    with pytest.raises(ZeroDivisionError):
        api.wavenumber_per_cm(Fraction(1, 0))
    with pytest.raises((api.InvalidInputError, api.NoValueError)):
        api.photon_energy_ev_f32(2**128)
    numpy = pytest.importorskip("numpy")
    with pytest.raises((api.InvalidInputError, api.NoValueError)):
        api.photon_energy_ev(numpy.float32(float("inf")))
    with pytest.raises(api.InvalidInputError):
        api.photon_energy_ev(0)
    with pytest.raises(api.NoValueError):
        api.abbe_number(2, 1, 1)


def test_mixed_and_nested_inputs() -> None:
    """Given mixed numeric layouts, when called, then conversion is checked throughout."""
    assert api.absorption_coefficient(1, 2.0) == api.absorption_coefficient(1.0, 2.0)
    assert api.absorption_coefficient(Fraction(1, 2), 2.0) == api.absorption_coefficient(0.5, 2.0)
    assert api.wavenumber_per_cm(2**53 + 1) == Fraction(10000, 2**53 + 1)
    with pytest.raises(ValueError, match="represented exactly"):
        api.cauchy(2.0, 1.5, [[2**53 + 1, -2.0]])
    with pytest.raises(TypeError, match="bool"):
        api.cauchy(2.0, 1.5, [[True, -2.0]])
