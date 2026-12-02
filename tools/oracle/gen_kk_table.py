"""Generate KK table test numbers with independent quadrature checks."""
import argparse
import math
import platform
from importlib import import_module
from itertools import pairwise
from pathlib import Path
from typing import Any, TypeAlias

import numpy as np

mp = import_module("mpmath")
scipy = import_module("scipy")
quad = import_module("scipy.integrate").quad
Mpf: TypeAlias = Any
TABLE = [1.0, 0.0, 2.0, 1.0, 3.0, 0.0]
CASES = [[e, 1.5, *TABLE] for e in
         (0.5, 1.0, 1.5, 2.0 - 2**-20, 2.0, 2.0 + 2**-20, 3.0, 4.0)]
CASES += [[1.5, -2.0, 1.0, 1.0, 3.0, 2.0], [1.0, 1.0, 1.0, 1.0, 3.0, 2.0],
          [3.0, 1.0, 1.0, 1.0, 3.0, 2.0], [2.0, 1.5, 1.0, 0.0, 3.0, 0.0],
          [2.5, 1.0, 1.0, 0.0, 2.0, 1.0, 3.0, 0.5, 4.0, 2.0, 5.0, 1.0, 6.0, 0.0]]
CASES += [[bad, 1.0, *TABLE] for bad in (0.0, math.nan, math.inf)]
CASES += [[1.0, math.nan, *TABLE], [1.0, 1.0], [1.0, 1.0, 1.0, 0.0],
          [1.0, 1.0, 2.0, 1.0, 1.0, 0.0], [1.0, 1.0, 1.0, -1.0, 2.0, 0.0],
          [1.0, 1.0, 1.0, 0.0, 1.0, 1.0],
          [1.0 + 2**-20, 0.0, 1.0, 1e308, 2.0, 1e308]]

def nodes(args: list[Mpf]) -> tuple[Mpf, Mpf]:
    """Route O and rounded-operation mirror: gathered endpoint logarithms."""
    e, bg, *flat = args
    rows = list(zip(flat[::2], flat[1::2], strict=True))
    terms, previous = [rows[-1][1] - rows[0][1]], mp.mpf(0)
    magnitude = abs(terms[0])
    for i, (x, y) in enumerate(rows):
        slope = ((rows[i+1][1] - y) / (rows[i+1][0] - x)) if i+1 < len(rows) else 0
        loss = -y if i == 0 else y if i+1 == len(rows) else 0
        change = previous - slope
        a, b = (loss + change * (e-x)) / 2, (loss - change * (x+e)) / 2
        left, right = a * mp.log(abs(x-e)) if a else 0, b * mp.log(x+e) if b else 0
        terms.append(left + right)
        magnitude += abs(left) + abs(right)
        previous = slope
    factor = 2 / +mp.pi
    total = sum(terms)
    with mp.workprec(2 * mp.mp.prec):
        result = bg + factor * total
    return +result, abs(bg) + abs(factor) * magnitude

def integral(args: list[Mpf]) -> Mpf:
    """Route S: quadrature of the defining integrand, with its singularity removed."""
    e, bg, *flat = args
    rows = list(zip(flat[::2], flat[1::2], strict=True))
    inside = rows[0][0] < e < rows[-1][0]
    ye = next((ya + (yb-ya)*(e-a)/(b-a) for (a, ya), (b, yb) in pairwise(rows)
               if a <= e <= b), mp.mpf(0))
    ge = ye / 2 if inside else mp.mpf(0)
    value = mp.mpf(0)
    for (a, ya), (b, yb) in pairwise(rows):
        q = (yb-ya)/(b-a)
        def integrand(x: Mpf, a: Mpf = a, ya: Mpf = ya, q: Mpf = q,
                      b: Mpf = b) -> Mpf:
            if a <= e <= b:
                return q*x/(x+e) + ye/(2*(x+e))
            return (x*(ya+q*(x-a))/(x+e)-ge)/(x-e)
        value += mp.quad(integrand, [a, e, b] if a < e < b else [a, b])
    if ge:
        value += ge * mp.log(abs((rows[-1][0]-e)/(rows[0][0]-e)))
    return bg + 2/mp.pi*value

def external(args: list[float]) -> float:
    """Route X: per-segment quad; merge adjacent segments at an interior node pole."""
    e, bg, *flat = args
    rows = list(zip(flat[::2], flat[1::2], strict=True))
    ranges = list(pairwise(rows))
    if e in flat[2:-2:2]:
        i = flat[::2].index(e)
        ranges[i-1:i+1] = [(rows[i-1], rows[i+1])]
    value = 0.0
    for (a, _), (b, _) in ranges:
        def g(x: float) -> float:
            return x * float(np.interp(x, flat[::2], flat[1::2])) / (x+e)
        if a < e < b:
            value += quad(g, a, b, weight="cauchy", wvar=e, epsabs=1e-11)[0]
        else:
            value += quad(lambda x: g(x)/(x-e), a, b, epsabs=1e-11)[0]
    return bg + 2/math.pi*value

def generate(bits: int, date: str) -> str:
    """Validate routes and write per-row power-of-two bounds and ordered errors."""
    lines = [(f"# gen_kk_table.py v1; {date}; Python {platform.python_version()}; "
             f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}"),
             ("# O:200 bits; S:quad/1e-20 scale; X:Cauchy quad/1e-8 scale; P:Rust; "
             "k:pow2 >= max(16,4 mirror error); bound k(eps scale+tiny)"),
             "function\targs\terror\to\tscale\tk\tx\tmono\tgroup"]
    for raw in CASES:
        with np.errstate(over="ignore"):
            args = [mp.mpf(float(np.float32(v)) if bits == 24 else v) for v in raw]
        e, bg, *flat = args
        error = "InvalidInput:energy" if not mp.isfinite(e) or e <= 0 else ""
        if not error and not mp.isfinite(bg):
            error = "InvalidInput:eps_inf"
        if not error and (len(flat) < 4 or any(not mp.isfinite(v) or v < 0 or
                          (i % 2 == 0 and v == 0) for i, v in enumerate(flat)) or
                          any(b <= a for a, b in pairwise(flat[::2]))):
            error = "InvalidInput:table"
        if not error and ((e == flat[0] and flat[1] > 0) or
                          (e == flat[-2] and flat[-1] > 0)):
            error = "NoValue"
        text = ",".join(str(float(v)) for v in args)
        values = ["-", "-", "-", "-"]
        if not error:
            with mp.workprec(200):
                out, scale = nodes(args)
            maximum = np.finfo(np.float32 if bits == 24 else np.float64).max
            if abs(out) > float(maximum):
                error = "NoValue"
            else:
                with mp.workdps(100):
                    assert abs(integral(args)-out) <= mp.mpf("1e-20")*scale, text
                with mp.workprec(bits):
                    mirror, _ = nodes(args)
                tiny = mp.mpf(2)**(-126 if bits == 24 else -1022)
                err = abs(mirror-out)/(mp.mpf(2)**(1-bits)*scale+tiny)
                k = 16
                while k < 4*err:
                    k *= 2
                x = external([float(v) for v in args])
                assert abs(x-out) <= mp.mpf("1e-8")*scale, text
                values = [str(float(out)), str(float(scale)), str(k), str(x)]
        lines.append("\t".join(["kk_eps1", text, error or "-", *values, "-", "-"]))
    return "\n".join(lines) + "\n"

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    root = Path(__file__).resolve().parents[2] / "tests" / "data"
    for bits, suffix in ((53, ""), (24, "_f32")):
        (root / f"kk_table{suffix}.tsv").write_text(generate(bits, date), encoding="utf-8")
