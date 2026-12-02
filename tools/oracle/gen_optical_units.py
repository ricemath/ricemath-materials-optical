"""Generate optical unit test numbers: oracle Python -I this-file --date YYYY-MM-DD."""

from __future__ import annotations

import argparse
import importlib
import pathlib
import sys
from functools import partial
from typing import TYPE_CHECKING

import numpy as np

if TYPE_CHECKING:
    from formulas import Ctx

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fo = importlib.import_module("formulas")
gen = importlib.import_module("gen_fixtures")
constants = importlib.import_module("scipy.constants")
mp = fo.mpmath
NAMES = ("extinction_coefficient", "wavenumber_per_cm", "wavelength_from_wavenumber_um",
         "frequency_thz", "wavelength_from_frequency_um")


def method(name: str, ctx: Ctx, a: list) -> list:
    """Route O at 200 bits, or operation-by-operation mirror at type precision."""
    if name == NAMES[0]:
        return [(a[0] * a[1]) / (4 * ctx.pi())]
    return [ctx.const(10000.0 if name in NAMES[1:3] else 299.792458) / a[0]]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    # Route S uses absorption length, cm wavelength, or period in femtoseconds.
    fo.FUNCS[NAMES[0]] = fo.Func(
        fo.Sig([("alpha", fo.N), ("lambda", fo.P)]), partial(method, NAMES[0]),
        lambda a: [mp.mpf(0) if a[0] == 0 else a[1] / (16 * mp.atan(1) / a[0])],
        fo.scale_abs, lambda a: [float(np.float64(a[0]) * a[1] / (4 * np.pi))],
        alt_tol=1e-30)
    for name, arg, numerator, denominator in (
        (NAMES[1], "lambda_um", 10000, 1),
        (NAMES[2], "wavenumber_per_cm", 10000, 1),
        (NAMES[3], "lambda_um", 299792458, 1000000),
        (NAMES[4], "frequency_thz", 299792458, 1000000),
    ):
        x_constant = 1e4 if denominator == 1 else constants.c * 1e-6
        fo.FUNCS[name] = fo.Func(
            fo.Sig([(arg, fo.P)]), partial(method, name),
            partial(lambda n, d, a: [1 / (a[0] * d / n)], numerator, denominator),
            fo.scale_abs, partial(lambda c, a: [float(c / np.float64(a[0]))], x_constant),
            alt_tol=1e-30)
    for ty, suffix in (("f64", ""), ("f32", "_f32")):
        f = gen.FloatFile(ty)
        for name in NAMES:
            for lam in (0.1, 0.5, 1.0, 100.0, 1e4):
                value = {NAMES[2]: 1e4 / lam, NAMES[4]: 299.792458 / lam}.get(name, lam)
                f.row(name, [0.25, lam] if name == NAMES[0] else [value])
            overflow = ([gen.TYPES[ty][3]] * 2 if name == NAMES[0] else
                        [float.fromhex("0x0.0000000000001p-1022") if ty == "f64" else 2.0**-149])
            f.row(name, overflow)
            gen.errors_fixed(f, name, [1.0] * len(fo.FUNCS[name].sig.fixed),
                             [rule for _, rule in fo.FUNCS[name].sig.fixed])
        f.row(NAMES[0], [0.0, 1.0])
        rows, _, _ = f.finish()
        for row in rows:
            fields = row.split("\t")
            if fields[2] == "-":
                assert abs(float(fields[6]) - float(fields[3])) <= 1e-12 * float(fields[4])
        header = [f"# generator: {pathlib.Path(__file__).name} 1.0; {date}; {gen.versions()}",
                  (f"# {ty}: O rationals/pi at 200 bits; S second forms, stop >1e-30 relative; "
                  "X numpy/scipy.constants.c <=1e-12 relative; args rounded to type; "
                  "k >=4x float mirror error and >=16; bound k*(eps*scale+tiny).")]
        gen.write(gen.ROOT / "tests" / "data" / f"optical_units{suffix}.tsv",
                  header, gen.COLUMNS, rows)
