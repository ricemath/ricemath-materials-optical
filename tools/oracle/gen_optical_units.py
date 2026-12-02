"""Generate optical unit test numbers: oracle Python -I this-file --date YYYY-MM-DD."""

from __future__ import annotations

import argparse
import importlib
import pathlib
import sys
from functools import partial

import numpy as np
import scipy.constants

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fo = importlib.import_module("formulas")
gen = importlib.import_module("gen_fixtures")
mp = fo.mpmath
NAMES = ("extinction_coefficient", "wavenumber_per_cm", "wavelength_from_wavenumber_um",
         "frequency_thz", "wavelength_from_frequency_um")


def method(name: str, ctx: fo.Ctx, a: list) -> list:
    """Route O at 200 bits, or operation-by-operation mirror at type precision."""
    if name == NAMES[0]:
        return [(a[0] * a[1]) / (4 * ctx.pi())]
    return [ctx.const(10000.0 if name in NAMES[1:3] else 299.792458) / a[0]]


def alternate(name: str, a: list) -> list:
    """Route S via an absorption length, cm wavelength, or period in femtoseconds."""
    if name == NAMES[0]:
        return [mp.mpf(0) if a[0] == 0 else a[1] / (16 * mp.atan(1) / a[0])]
    if name in NAMES[1:3]:
        return [1 / (a[0] / 10000)]
    period_fs = a[0] * 10**9 / 299792458
    return [1000 / period_fs]


def route_x(name: str, a: list[float]) -> list[float]:
    """Route X with numpy float64 and scipy's SI speed of light."""
    v = np.array(a, dtype=np.float64)
    return [float(v[0] * v[1] / (4 * np.pi) if name == NAMES[0] else
                  (1e4 if name in NAMES[1:3] else scipy.constants.c * 1e-6) / v[0])]


def main() -> None:
    """Register five formulas and write only their two data files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    gen.X_TOL = 1e-12
    for name in NAMES:
        sig = [("alpha", fo.N), ("lambda", fo.P)] if name == NAMES[0] else [
            ("wavenumber_per_cm" if name == NAMES[2] else
             "frequency_thz" if name == NAMES[4] else "lambda_um", fo.P)]
        fo.FUNCS[name] = fo.Func(fo.Sig(sig), partial(method, name), partial(alternate, name),
                               lambda _a, o: list(map(abs, o)), partial(route_x, name),
                               alt_tol=1e-30)
    dest = gen.ROOT / "tests" / "data"
    dest.mkdir(exist_ok=True)
    for ty, suffix in (("f64", ""), ("f32", "_f32")):
        f = gen.FloatFile(ty)
        for name in NAMES:
            for lam in (0.1, 0.5, 1.0, 100.0, 1e4):
                value = 1e4 / lam if name == NAMES[2] else 299.792458 / lam
                f.row(name, [0.25, lam] if name == NAMES[0] else
                      [value if name in (NAMES[2], NAMES[4]) else lam])
            f.row(name, [gen.TYPES[ty][3], gen.TYPES[ty][3]] if name == NAMES[0] else
                  [float.fromhex("0x0.0000000000001p-1022") if ty == "f64" else 2.0**-149])
            for i in range(2 if name == NAMES[0] else 1):
                for bad in (float("nan"), -1.0, *(() if name == NAMES[0] and i == 0 else (0.0,))):
                    args = [1.0, 1.0] if name == NAMES[0] else [1.0]
                    args[i] = bad
                    f.row(name, args)
        f.row(NAMES[0], [0.0, 1.0])
        rows, ks, _ = f.finish()
        header = [f"# generator: {pathlib.Path(__file__).name} 1.0; {date}; {gen.versions()}",
                  "# O: exact rationals and pi, 200 bits; S: second forms, stop >1e-30 relative.",
                  "# X: numpy and scipy.constants.c, <=1e-12 relative; args rounded to type.",
                  f"# {ty}: k >= 4x float mirror error and >=16; {ks}; bound k*(eps*scale+tiny)."]
        gen.write(dest / f"optical_units{suffix}.tsv", header, gen.COLUMNS, rows)


if __name__ == "__main__":
    main()
