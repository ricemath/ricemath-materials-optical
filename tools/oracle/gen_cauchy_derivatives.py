"""Generate derivative test numbers: oracle Python -I this-file --date YYYY-MM-DD.

O: explicit derivatives at 200 bits; S: diff at 100 digits; X: numpy float64.
The existing fixture harness sets k from the operation-by-operation float mirror.
"""

from __future__ import annotations

import argparse
import importlib
import math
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
mp = fo.mpmath


def pieces(name: str, a: list, ctx: Ctx) -> tuple[list, list]:
    """Return derivative summands in Rust operation order (also used for scales)."""
    lam = a[0]
    if name != "herzberger":
        terms = fo.pairs(a, 2) if name == "cauchy" else [(a[2], -1), (a[3], -mp.mpf(3.5))]
        first, second = [], []
        for c, p in terms:
            if 0 in (c, p):
                continue
            first.append(c * p * lam ** (p - 1))
            if p != 1:
                second.append(c * p * (p - 1) * lam ** (p - 2))
        return first, second
    _, _, c2, c3, c4, c5, c6 = a
    big_l = 1 / fo.fma(lam, lam, -ctx.const(0.028))
    l2 = lam * lam
    lp = -2 * lam * big_l * big_l
    lpp = 8 * l2 * big_l * big_l * big_l - 2 * big_l * big_l
    return ([c2 * lp, 2 * c3 * big_l * lp, 2 * c4 * lam, 4 * c5 * l2 * lam,
             6 * c6 * l2 * l2 * lam],
            [c2 * lpp, 2 * c3 * (lp * lp + big_l * lpp), 2 * c4, 12 * c5 * l2,
             30 * c6 * l2 * l2])


def method(name: str, ctx: Ctx, a: list) -> list:
    """Route O and float mirror, including the base index calculation."""
    n = fo.FUNCS[name].method(ctx, a)[0]
    first, second = pieces(name, a, ctx)
    return [n, sum(first, mp.mpf(0)), sum(second, mp.mpf(0))]


def alternate(name: str, a: list) -> list:
    """Route S: differentiate the independent base model at 100 digits."""
    def base(lam: mp.mpf) -> mp.mpf:
        return fo.FUNCS[name].alt([lam, *a[1:]])[0]
    return [base(a[0]), mp.diff(base, a[0]), mp.diff(base, a[0], 2)]


def scale(name: str, a: list, o: list) -> list:
    """Sum moduli of derivative summands, retaining internal rational cancellation."""
    first, second = pieces(name, a, fo.Ctx("exact"))
    scales = [sum(map(abs, first)), sum(map(abs, second))]
    if name == "herzberger":
        lam, _, c2, c3, *_ = a
        big_l = 1 / (lam**2 - mp.mpf("0.028"))
        lp = 2 * abs(lam * big_l**2)
        lpp = abs(8 * lam**2 * big_l**3) + abs(2 * big_l**2)
        scales[1] += abs(c2) * lpp + 2 * abs(c3) * (lp**2 + abs(big_l) * lpp)
    return [fo.FUNCS[name].scale(a, o[:1])[0], *scales]


def route_x(name: str, a: list[float]) -> list[float]:
    """Independent numpy expressions, without the mirror's derivative summands."""
    v = np.array(a, dtype=np.float64)
    lam = v[0]
    if name == "herzberger":
        _, _, b, c, d, e, f = v
        den = lam**2 - 0.028
        dn = -2*b*lam/den**2 - 4*c*lam/den**3 + 2*d*lam + 4*e*lam**3 + 6*f*lam**5
        d2n = (b*(6*lam**2 + 0.056)/den**3 + c*(20*lam**2 + 0.112)/den**4
               + 2*d + 12*e*lam**2 + 30*f*lam**4)
    else:
        t = v[2:].reshape(-1, 2) if name == "cauchy" else np.array([[v[2], -1], [v[3], -3.5]])
        c, p = t[:, 0], t[:, 1]
        dn = np.sum(c*p*lam**(p-1))
        d2n = np.sum(c*p*(p-1)*lam**(p-2))
    return [fo.FUNCS[name].x(a)[0], float(dn), float(d2n)]


def main() -> None:
    """Register only new functions and write only the two derivative data files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for name in ("cauchy", "conrady", "herzberger"):
        fo.FUNCS[name + "_derivatives"] = fo.Func(
            fo.FUNCS[name].sig, partial(method, name), partial(alternate, name),
            partial(scale, name), partial(route_x, name), outputs=3, alt_tol=1e-30)
    dest = gen.ROOT / "tests" / "data"
    dest.mkdir(exist_ok=True)
    for ty, suffix in (("f64", ""), ("f32", "_f32")):
        f = gen.FloatFile(ty)
        for name in ("cauchy", "conrady", "herzberger"):
            rest = {"cauchy": [1.5, 0.004, -2.0, 0.0001, -4.0],
                    "conrady": [1.5, 0.01, 0.001],
                    "herzberger": [1.5, 0.01, 0.0001, 0.0, 0.0, 0.0]}[name]
            key = name + "_derivatives"
            gen.sweep(f, key, gen.geom(0.2, 20, 10), rest, "down")
            f.row(key, [math.sqrt(0.028) + 2**-20, *rest])
            constant = {"cauchy": [1.5], "conrady": [1.5, 0.0, 0.0],
                        "herzberger": [1.5, 0.0, 0.0, 0.0, 0.0, 0.0]}[name]
            f.row(key, [1.0, *constant])
            if name == "cauchy":
                for terms in ([0.1, 0.5, -0.01, 1.7], [0.25, 0.0, 0.5, 1.0], [1.0, -400.0]):
                    f.row(key, [0.5, 1.5, *terms])
                f.row(key, [1e-100 if f.ty == "f64" else 1e-12, 1.5, 1.0, -2.0])
            if name == "herzberger":
                f.row(key, [0.6, 1.5, 0.01, -0.0001, -0.001, 0.00001, -0.000001])
            f.row(key, [1.0, -1.0, *([0.0] * (len(rest) - 1))])
            for i in range(len(rest) + 1):
                for bad in (math.nan, math.inf, *((0.0, -1.0) if i == 0 else ())):
                    args = [0.6, *rest]
                    args[i] = bad
                    f.row(key, args)
        data, ks, rejected = f.finish()
        header = gen.float_header(ty, date, ks, rejected)
        header[0] = (f"# generator: tools/oracle/gen_cauchy_derivatives.py 1.0; "
                     f"date {date}; {gen.versions()}")
        header[3] = "# route O: explicit derivatives at 200 bits in this generator, rounded to f64."
        header.append("# Route S: mpmath.diff at 100 digits; stop above 1e-30 of scale.")
        gen.write(dest / f"cauchy_derivatives{suffix}.tsv", header, gen.COLUMNS, data)


if __name__ == "__main__":
    main()
