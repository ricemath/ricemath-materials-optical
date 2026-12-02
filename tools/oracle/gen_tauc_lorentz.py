"""Generate test-number Tauc-Lorentz rows; no material records or optics library code."""
import argparse
import math
import platform
import sys
from functools import partial
from importlib import import_module
from pathlib import Path
from typing import Any, TypeAlias

import numpy as np

# Oracle-only dependencies are loaded at runtime in the oracle environment.
mp = import_module("mpmath")
scipy = import_module("scipy")
quad = import_module("scipy.integrate").quad
# mpmath scalars have no local type stubs outside the oracle environment.
Mpf: TypeAlias = Any

# Isolated Python needs the local oracle directory explicitly on its module path.
sys.path.insert(0, str(Path(__file__).resolve().parent))
fo = import_module("formulas")

CASES = [[e, 1.5, 2.0, 3.0, 0.5, 1.0] for e in
         (0.125, 0.5, 1.0 - 2**-20, 1.0, 1.0 + 2**-20, 2.0,
          3.0 - 2**-20, 3.0, 3.0 + 2**-20, 4.0, 10.0, 1000.0)]
CASES += [[1.0, -2.0, 2.0, 3.0, 0.5, 0.0], [1.0, 2.0, 0.0, 3.0, 0.5, 1.0],
          [2.0, 1.0, 2.0, 1.0, 1.9, 2.0], [1e-100, 1.0, 1e300, 1e-100, 1e-100, 0.0],
          [1e-10, 1.0, 1e30, 1e-10, 1e-10, 0.0]]
CASES += [[bad if j == i else v
           for j, v in enumerate((1.0, 1.5, 2.0, 3.0, 0.5, 1.0))]
          for i in range(6) for bad in (math.nan, math.inf if i == 1 else -1.0)]
CASES += [[1.0, 1.0, 2.0, 3.0, 6.0, 1.0]]


def closed(args: list[Mpf]) -> tuple[list[Mpf], list[Mpf]]:
    """Evaluate the closed PV form and its sum-of-moduli scale."""
    energy, background, a, resonance, width, gap = args
    e, g, c = energy / resonance, gap / resonance, width / resonance
    strength = a / resonance * c
    alpha = mp.sqrt((2 - c) * (2 + c))
    h = c * c - 2
    qp = g * g + alpha * g + 1
    qm = (g - 1) * (g - 1) + c * c / (2 + alpha) * g
    angle = 2 / c * (mp.atan2(c, 2 * g + alpha) + mp.atan2(c, 2 * g - alpha))
    ratio = mp.log(qp) - mp.log(qm)
    i0, i2 = (angle - ratio / alpha) / 4, (angle + ratio / alpha) / 4
    i1 = mp.atan2(alpha * c, 2 * g * g + h) / (alpha * c)
    delta = ((resonance - energy) / resonance) * ((resonance + energy) / resonance)
    den = delta * delta + c * c * e * e
    u, v = -2 * g / den, (e * e + g * g) / den
    minus, plus = e - g, e + g
    edge = minus * minus * mp.log(abs(minus)) if minus else mp.mpf(0)
    terms = [(plus * plus * mp.log(plus) - edge) / (2 * e * den),
             -g / (2 * den) * (mp.log(qp) + mp.log(qm)), -v * i2,
             -u * (e * e + h / 2) * i1, (1 - v * (e * e + h)) * i0]
    terms = [2 / mp.pi * strength * term for term in terms]
    loss = strength * ((energy - gap) / resonance) ** 2 / (den * e) if e > g else mp.mpf(0)
    return [background + sum(terms), loss], [abs(background) + sum(map(abs, terms)), abs(loss)]


def spectral(x: Mpf | float, g: Mpf | float, c: Mpf | float) -> Mpf | float:
    """Return the normalized absorption numerator for the two numerical KK integrals."""
    return (x - g) ** 2 / ((x * x - 1) ** 2 + c * c * x * x)


def integral(args: list[Mpf]) -> Mpf:
    """Route S: singularity-subtracted defining KK integral, at 100 decimal digits."""
    energy, background, a, resonance, width, gap = args
    e, g, c = energy / resonance, gap / resonance, width / resonance
    f = partial(spectral, g=g, c=c)
    fe = f(e) if e > g else mp.mpf(0)
    def integrand(x: Mpf) -> Mpf:
        if x == e:
            return mp.diff(f, e) / (2 * e) if e > g else mp.mpf(0)
        return (f(x) - fe) / ((x - e) * (x + e))
    points = sorted({g, *[v for v in (e, mp.mpf(1), mp.mpf(2), 2 * e, 2 * g) if v > g]})
    result = mp.quad(integrand, [*points, mp.inf])
    if e > g:
        result -= fe * mp.log(abs((g - e) / (g + e))) / (2 * e)
    return background + 2 / mp.pi * (a / resonance) * c * result


def external(args: list[float]) -> list[float]:
    """Route X: scipy Cauchy-weight quadrature on a finite interval plus a tail."""
    energy, background, a, resonance, width, gap = args
    e, g, c = energy / resonance, gap / resonance, width / resonance
    f = partial(spectral, g=g, c=c)
    end = max(8.0, 2 * e, 2 * g)
    if e > g:
        val = quad(lambda x: f(x) / (x + e), g, end, weight="cauchy", wvar=e,
                   epsabs=1e-12, epsrel=1e-12)[0]
    else:
        val = quad(lambda x: (x - g) / (((x * x - 1) ** 2 + c * c * x * x) * (x + e))
                   if e == g else f(x) / ((x - e) * (x + e)),
                   g, end, epsabs=1e-12, epsrel=1e-12)[0]
    val += quad(lambda x: f(x) / ((x - e) * (x + e)), end, math.inf,
                epsabs=1e-12, epsrel=1e-12)[0]
    return [background + 2 / math.pi * a / resonance * c * val,
            a / resonance * c * f(e) / e if e > g else 0.0]


def generate(bits: int, date: str) -> str:
    """Check O against S; derive k from a rounded-operation float mirror."""
    tiny, maximum = (mp.mpf(2)**-1022, mp.mpf(float.fromhex("0x1.fffffffffffffp1023")))
    if bits == 24:
        tiny, maximum = mp.mpf(2)**-126, mp.mpf(float(np.finfo(np.float32).max))
    lines = [(f"# gen_tauc_lorentz.py v1; date {date}; Python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}"),
             ("# O:200 bits; S:KK quad 100 dps/1e-20 scale; X:Cauchy quad+tail/1e-9 scale; "
             "P:Rust; k:pow2 >= max(16,4 mirror error), bound k(eps scale+tiny)"),
             "function\targs\terror\to\tscale\tk\tx\tmono\tgroup"]
    for raw in CASES:
        with np.errstate(over="ignore"):
            args = [fo.Ctx("f32" if bits == 24 else "f64").const(v) for v in raw]
        text = ",".join(str(float(v)) for v in args)
        error = next((f"InvalidInput:{name}" for v, name, rule in
                      zip(args, ("energy", "eps_inf", "a", "e0", "c", "eg"), "PFNPPN", strict=True)
                      if not fo.check(v, rule)), "")
        if not error and args[4] >= 2 * args[3]:
            error = "InvalidInput:c"
        if error:
            lines.append(f"tauc_lorentz\t{text}\t{error}\t-\t-\t-\t-\t-\t-")
            continue
        with mp.workprec(200):
            out, scale = closed(args)
        if any(abs(v) > maximum for v in out):
            lines.append(f"tauc_lorentz\t{text}\tNoValue\t-\t-\t-\t-\t-\t-")
            continue
        with mp.workdps(100):
            assert abs(integral(args) - out[0]) <= mp.mpf("1e-20") * scale[0], text
        with mp.workprec(bits):
            mirror, _ = closed(args)
        err = max(abs(m - o) / (mp.mpf(2)**(1 - bits) * s + tiny)
                  for m, o, s in zip(mirror, out, scale, strict=True))
        k = 16
        while k < 4 * err:
            k *= 2
        x = external([float(v) for v in args])
        xtext = ",".join(map(str, x)) if all(abs(v - o) <= mp.mpf("1e-9") * s
                 for v, o, s in zip(x, out, scale, strict=True)) else "-"
        numbers = [",".join(str(float(v)) for v in values) for values in (out, scale)]
        lines.append("\t".join(["tauc_lorentz", text, "-", *numbers, str(k), xtext, "-", "-"]))
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    root = Path(__file__).resolve().parents[2] / "tests" / "data"
    root.mkdir(exist_ok=True)
    for bits, suffix in ((53, ""), (24, "_f32")):
        (root / f"tauc_lorentz{suffix}.tsv").write_text(generate(bits, date), encoding="utf-8")
