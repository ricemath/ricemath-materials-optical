"""Write tests/fixtures/values.tsv, values_f32.tsv, exact.tsv and MANIFEST.

Run from the repository root with the oracle Python (mpmath, numpy, scipy):
    nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

The grids are test numbers (and the built-in material coefficients of materials.py). The
generator stops when route O and route S differ, or when the float mirror has no value where
the oracle has one.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib
import math
import pathlib
import platform
import struct
import sys
from dataclasses import dataclass, field
from itertools import pairwise
from typing import TYPE_CHECKING

import mpmath
import numpy as np
import scipy
from mpmath import mpf

if TYPE_CHECKING:
    from formulas import Func, Method
    from materials import Material

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

fo = importlib.import_module("formulas")
ma = importlib.import_module("materials")

ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
VERSION = "1.0"
COLUMNS = "function\targs\terror\to\tscale\tk\tx\tmono\tgroup"
INF, NAN = math.inf, math.nan
TYPES = {"f64": (53, 2.0**-52, sys.float_info.min, sys.float_info.max),
         "f32": (24, 2.0**-23, 2.0**-126, float(np.finfo(np.float32).max))}
SILICA = [0.6961663, 0.0684043, 0.4079426, 0.1162414, 0.8974794, 9.896161]
X_TOL = 1e-9


def to_type(v: float, ty: str) -> float:
    """Round v to the type (f32: IEEE round to nearest, through numpy)."""
    if ty == "f32" and math.isfinite(v):
        with np.errstate(over="ignore"):
            return float(np.float32(v))
    return float(v)


def num(v: float) -> str:
    """Return the text of a number in a fixture (Python repr of the float64 value)."""
    return repr(float(v))


def arg_text(v: float) -> str:
    """Return the text of an argument (an int stays an int)."""
    return str(v) if isinstance(v, int) else num(v)


@dataclass
class Pending:
    """A value row before k is known."""

    function: str
    args: str
    o: list[float]
    scale: list[float]
    err: float
    naive_err: float | None
    x: list[float] | None
    mono: str
    group: str


@dataclass
class FloatFile:
    """The rows of one float fixture file."""

    ty: str
    pending: list[Pending | str] = field(default_factory=list)
    worst: dict[str, float] = field(default_factory=dict)

    def resolve(self, function: str, a: list[float]) -> tuple[str, list[mpf]]:
        """Return the function that computes a row and its arguments (dispatch rows)."""
        if function == "evaluate":
            name, args = fo.evaluate_formula(int(a[0]), [mpf(v) for v in a[2:]])
            return name, [mpf(a[1]), *args]
        if function == "refractive_index":
            m = ma.MATERIALS[int(a[0])]
            coeffs = [mpf(to_type(c, self.ty)) for c in m.coefficients]
            name, args = fo.evaluate_formula(m.formula, coeffs)
            return name, [mpf(a[1]), *args]
        return function, [mpf(v) for v in a]

    def validate(self, function: str, a: list[float]) -> None:
        """Raise InvalidError for the input rules of the function."""
        if function == "evaluate":
            if int(a[0]) not in range(1, 10):
                name = "formula"
                raise fo.InvalidError(name)
            if len(a) - 2 > 17:
                name = "coefficients"
                raise fo.InvalidError(name)
            name, args = fo.evaluate_formula(int(a[0]), [mpf(v) for v in a[2:]])
            fo.FUNCS[name].sig.validate([a[1], *[float(v) for v in args]])
        elif function == "refractive_index":
            m = ma.MATERIALS[int(a[0])]
            lam = a[1]
            if not (math.isfinite(lam) and m.range_um[0] <= lam <= m.range_um[1]):
                name = "lambda_um"
                raise fo.InvalidError(name)
        elif function == "interpolate_nk":
            fo.FUNCS[function].sig.validate(a)
            fo.table_validate(a)
        else:
            fo.FUNCS[function].sig.validate(a)

    def row(self, function: str, values: list[float | int], mono: str = "-",
            group: str = "-") -> None:
        """Add one row: rounds the arguments to the type and computes every route."""
        a = [v if isinstance(v, int) else to_type(v, self.ty) for v in values]
        text = ",".join(arg_text(v) for v in a)
        af = [float(v) for v in a]
        try:
            self.validate(function, af)
        except fo.InvalidError as e:
            self.pending.append(f"{function}\t{text}\tInvalidInput:{e}\t-\t-\t-\t-\t-\t-")
            return
        name, args = self.resolve(function, af)
        fn = fo.FUNCS[name]
        big = TYPES[self.ty][3]
        try:
            with mpmath.workprec(fo.PREC):
                o = fn.method(fo.Ctx("exact"), args)
                sc = fn.scale(args, o)
        except fo.NoValueError:
            o = None
        if o is None or any(abs(v) > big for v in o):
            self.pending.append(f"{function}\t{text}\tNoValue\t-\t-\t-\t-\t-\t-")
            return
        with mpmath.workdps(fn.alt_dps):
            s = fn.alt(args)
        for oi, si, ci in zip(o, s, sc, strict=True):
            if abs(si - oi) > fn.alt_tol * ci:
                msg = f"route S differs: {function}({text}): {oi} {si}"
                raise SystemExit(msg)
        err = self.mirror(fn.method, args, o, sc)
        if err is None:
            msg = f"the mirror has no value: {function}({text})"
            raise SystemExit(msg)
        naive = self.mirror(fn.naive, args, o, sc, naive=True) if fn.naive else None
        x = self.route_x(fn, [float(v) for v in args], o, sc)
        self.worst[function] = max(self.worst.get(function, 0.0), err)
        self.pending.append(Pending(function, text, [float(v) for v in o],
                                    [float(v) for v in sc], err, naive, x, mono, group))

    def mirror(self, method: Method, args: list[mpf], o: list[mpf], sc: list[mpf], *,
               naive: bool = False) -> float | None:
        """Return the largest error of the method at the precision of the type, in units.

        None (or infinity for a plain form) when the method has no value there.
        """
        bits, eps, tiny, _ = TYPES[self.ty]
        try:
            with mpmath.workprec(bits):
                m = method(fo.Ctx(self.ty), [+v for v in args])
        except fo.NoValueError:
            return math.inf if naive else None
        return max(float(abs(mi - oi) / (eps * ci + tiny)) for mi, oi, ci in zip(m, o, sc,
                                                                                   strict=True))

    @staticmethod
    def route_x(fn: Func, args: list[float], o: list[mpf], sc: list[mpf]) -> list[float] | None:
        """Return route X where it is finite and within X_TOL of the oracle."""
        with np.errstate(all="ignore"):
            x = fn.x(args)
        if x is None or not all(math.isfinite(v) for v in x):
            return None
        if all(abs(xi - float(oi)) <= X_TOL * float(ci) for xi, oi, ci in zip(x, o, sc,
                                                                                strict=True)):
            return x
        return None

    def k_of(self, function: str) -> int:
        """Return the tolerance factor: a power of two at least 4 times the worst mirror error."""
        name = function
        if function in {"evaluate", "refractive_index"}:
            name = "sellmeier"
        floor = fo.FUNCS[name].k_floor.get(self.ty, 16) if name in fo.FUNCS else 16
        k = 16
        while k < 4 * self.worst.get(function, 0.0):
            k *= 2
        return max(k, floor)

    def finish(self) -> tuple[list[str], dict[str, int], dict[str, int]]:
        """Return the rows, k by function and the naive-rejection counts."""
        rows, ks, rejected = [], {}, {}
        for p in self.pending:
            if isinstance(p, str):
                rows.append(p)
                continue
            k = ks.setdefault(p.function, self.k_of(p.function))
            if p.naive_err is not None and p.naive_err > k:
                rejected[p.function] = rejected.get(p.function, 0) + 1
            x = ",".join(num(v) for v in p.x) if p.x else "-"
            rows.append("\t".join([p.function, p.args, "-", ",".join(num(v) for v in p.o),
                                   ",".join(num(v) for v in p.scale), str(k), x, p.mono,
                                   p.group]))
        return rows, ks, rejected


def errors_fixed(f: FloatFile, function: str, base: list[float], rules: list[str]) -> None:
    """Rows that break each fixed rule: NaN, infinity and a value outside the domain."""
    for i, rule in enumerate(rules):
        bad = [NAN, INF] + ([0.0, -1.0] if rule == fo.P else [-1.0] if rule == fo.N else [])
        for v in bad:
            a = list(base)
            a[i] = v
            f.row(function, a)


def sweep(f: FloatFile, function: str, lams: list[float], rest: list[float],
          mono: str) -> None:
    """Return a sweep over the wavelength (first argument) in one monotonic group."""
    for lam in lams:
        f.row(function, [lam, *rest], mono, f"{function}-{mono}")


def geom(a: float, b: float, n: int) -> list[float]:
    """N points from a to b in geometric steps."""
    return [a * (b / a) ** (i / (n - 1)) for i in range(n)]


def sellmeier_rows(f: FloatFile) -> None:
    """Formulas 1, 2 and the derivatives: the hard cases of PLAN.md."""
    silica = [0.0, *SILICA]
    for fn in ["sellmeier", "sellmeier_derivatives"]:
        sweep(f, fn, geom(0.25, 6.0, 9), silica, "down")
        for lam, rest in [(1.55, silica), (0.6328, [0.5, 1.2, 0.1, 2.0, 15.0]), (3.0, [2.5]),
                          (0.8, [1.0, 1.0, 0.0]), (1e-3, [0.0, 1.0, 0.0]),
                          (1e30, [0.2, 1.0, 0.3]), (5e-4, [0.3, 1.0, 1e-3])]:
            f.row(fn, [lam, *rest])
        for c in [0.1162414, 9.896161, 0.5]:
            for off in [2.0**-30, 2.0**-20, 2.0**-10, -(2.0**-30)]:
                f.row(fn, [c * (1 + off), 0.0, 1.0, c])
        f.row(fn, [0.5, 0.0, 1.0, 0.5])
        f.row(fn, [1.01, 0.0, -5.0, 1.0])
        f.row(fn, [1.0, -1.0])
        f.row(fn, [1.0, -2.0])
        f.row(fn, [1e10, 0.0, 1e300, 1.0])
        errors_fixed(f, fn, [1.55, 0.0, *SILICA], [fo.P, fo.F])
        for bad in [[NAN, 0.1], [1.0, -0.1], [1.0, INF], [INF, 0.1]]:
            f.row(fn, [1.55, 0.0, *SILICA[:2], *bad])
    sq = [0.0, 2.282, 0.01185, 3.27644, 282.734]
    sweep(f, "sellmeier2", geom(0.4, 5.0, 8), sq, "down")
    for c in [0.01185, 282.734, 0.25]:
        for off in [2.0**-30, 2.0**-20, -(2.0**-20)]:
            f.row("sellmeier2", [math.sqrt(c) * (1 + off), 0.0, 1.0, c])
    f.row("sellmeier2", [0.5, 0.0, 1.0, 0.25])
    f.row("sellmeier2", [0.7, 0.4, 0.3, -0.5])
    f.row("sellmeier2", [2.0, 0.0, 3.0, 0.0])
    errors_fixed(f, "sellmeier2", [1.0, *sq[0:1], *sq[1:]], [fo.P, fo.F])
    f.row("sellmeier2", [1.0, 0.0, 2.282, NAN])


def cauchy_rows(f: FloatFile) -> None:
    """Compute formula 5, Conrady and formula 7."""
    cau = [1.5046, 0.0042, -2.0, 0.0, -4.0]
    sweep(f, "cauchy", geom(0.4, 2.0, 7), [1.5046, 0.0042, -2.0, 1e-4, -4.0], "down")
    for lam, rest in [(0.5, [1.0]), (1.0, [1.2, 0.1, 0.5, -0.3, 1.7]), (1e-3, [1.4, 1e-9, -2.0]),
                      (2.0, [1.0, -1.0, 1.0]), (3.0, [1.0, -1.0, 1.0])]:
        f.row("cauchy", [lam, *rest])
    errors_fixed(f, "cauchy", [0.6, *cau], [fo.P, fo.F])
    f.row("cauchy", [0.6, 1.5, NAN, -2.0])
    f.row("cauchy", [0.6, 1.5, 0.004, INF])
    con = [1.5, 0.01, 1e-4]
    sweep(f, "conrady", geom(0.35, 2.5, 7), con, "down")
    f.row("conrady", [0.5, 1.4, -0.2, 0.0])
    f.row("conrady", [0.5, 1.0, -0.4, 0.0])
    f.row("conrady", [1e-3, 1.0, 0.0, 1e-12])
    errors_fixed(f, "conrady", [0.6, *con], [fo.P, fo.F, fo.F, fo.F])
    hz = [1.38, 0.0072, -1e-4, -2e-4, 1e-6, -1e-8]
    sweep(f, "herzberger", geom(0.4, 3.0, 7), hz, "down")
    for lam in [math.sqrt(0.028) * (1 + 2.0**-20), 5.0, 0.2]:
        f.row("herzberger", [lam, *hz])
    f.row("herzberger", [0.6, 1.5, 0.0, 0.0, 0.0, 0.0, 0.0])
    errors_fixed(f, "herzberger", [0.6, *hz], [fo.P])
    for i in range(6):
        a = [0.6, *hz]
        a[1 + i] = NAN
        f.row("herzberger", a)


def polynomial_rows(f: FloatFile) -> None:
    """Formulas 3 and 4."""
    poly = [2.25, -0.01, 2.0, 0.012, -2.0]
    sweep(f, "polynomial", geom(0.4, 3.0, 7), poly, "down")
    for lam, rest in [(1.0, [4.0]), (2.0, [1.0, 1.0, 1.0]), (0.5, [1.0, -1.0, 0.0]),
                      (10.0, [1.0, -1.0, 0.0]), (0.7, [2.1, 0.3, 0.5, -0.02, 3.0])]:
        f.row("polynomial", [lam, *rest])
    errors_fixed(f, "polynomial", [0.6, *poly], [fo.P, fo.F])
    f.row("polynomial", [0.6, 2.25, NAN, 2.0])
    f4 = [2.0, 0.8, 2.0, 0.1, 2.0, 1.2, 2.0, 9.0, 2.0, -0.01, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
    sweep(f, "formula4", geom(0.4, 5.0, 7), f4, "-")
    for lam in [0.1 * (1 + 2.0**-25), 1.0, 2.0]:
        f.row("formula4", [lam, *f4])
    alt = [1.5, 0.0, 2.0, 0.0, 0.0, 0.3, 1.5, 1.0, 1.0, 0.01, 1.0, -0.002, 2.0, 1e-4, 3.0,
           1e-5, -1.0]
    f.row("formula4", [1.0, *alt])
    f.row("formula4", [0.9, *alt])
    zero = [2.25] + [0.0] * 16
    f.row("formula4", [1.0, *zero])
    errors_fixed(f, "formula4", [0.6, *f4], [fo.P])
    for i in [0, 3, 4]:
        a = [0.6, *f4]
        a[1 + i] = -1.0 if i == 3 else NAN
        f.row("formula4", a)


def forms_rows(f: FloatFile) -> None:
    """Formulas 6, 8 and 9."""
    air = [0.0, 0.05792105, 238.0185, 0.00167917, 57.362]
    sweep(f, "gas", geom(0.25, 1.6, 7), air, "down")
    for lam, rest in [(1.0, [0.5]), (2.0, [0.0, 0.002, 1.0]), (1e3, air[0:1] + air[1:]),
                      (1.0 / math.sqrt(57.362) * (1 + 2.0**-20), air)]:
        f.row("gas", [lam, *rest])
    f.row("gas", [0.5, 0.0, 1.0, 4.0])
    f.row("gas", [0.5, -3.0])
    errors_fixed(f, "gas", [0.6, *air], [fo.P, fo.F])
    f.row("gas", [0.6, 0.0, NAN, 1.0])
    retro = [0.15, 0.1, 0.01, -0.002]
    sweep(f, "retro", geom(0.4, 3.0, 7), retro, "down")
    for lam, c in [(1.0, [0.2, 0.0, 0.0, 0.0]), (0.5, [0.0, 0.0, 0.0, 0.0]),
                   (1.0, [0.9, 0.0, 0.0, 0.0]), (1.0, [1.0, 0.0, 0.0, 0.0]),
                   (0.1, [0.15, 0.1, 0.01, -0.002]), (1.0, [-0.6, 0.0, 0.0, 0.0])]:
        f.row("retro", [lam, *c])
    errors_fixed(f, "retro", [0.6, *retro], [fo.P])
    f.row("retro", [0.6, 0.15, NAN, 0.01, 0.0])
    ex = [2.0, 0.05, 0.02, 0.1, 0.3, 0.01]
    sweep(f, "exotic", geom(0.8, 3.0, 7), ex, "-")
    for lam, c in [(0.3, ex), (0.35, ex), (math.sqrt(0.02), ex), (1.0, [2.0, 0.0, 0.0, 0.0, 0.0,
                                                                        0.0]),
                   (1.0, [2.0, 0.0, 0.0, 1.0, 1.0, 0.0]), (0.5, [-1.0, 0.0, 0.0, 0.0, 0.0, 0.0])]:
        f.row("exotic", [lam, *c])
    errors_fixed(f, "exotic", [0.6, *ex], [fo.P])
    f.row("exotic", [0.6, 2.0, 0.05, 0.02, 0.1, 0.3, INF])


def oscillator_rows(f: FloatFile) -> None:
    """Drude, Lorentz and Drude-Lorentz (unit-neutral frequencies, test numbers in eV)."""
    dr = [1.0, 9.0, 0.07]
    sweep(f, "drude", geom(0.5, 6.0, 7), dr, "up")
    for w, rest in [(1.0, [1.0, 0.0, 0.0]), (1.0, [3.5, 9.0, 0.0]), (1e-6, [1.0, 9.0, 0.07]),
                    (1e6, [1.0, 9.0, 0.07]), (2.0, [1.0, 2.0, 1e3])]:
        f.row("drude", [w, *rest])
    errors_fixed(f, "drude", [1.0, *dr], [fo.P, fo.F, fo.N, fo.N])
    osc = [2.0, 3.0, 0.1, 0.5, 6.0, 0.4]
    sweep(f, "lorentz", geom(0.2, 2.5, 7), [1.5, *osc], "up")
    for w, rest in [(3.0, [1.0, *osc]), (3.0 * (1 + 2.0**-30), [1.0, 2.0, 3.0, 0.0]),
                    (3.0 * (1 + 2.0**-20), [1.0, 2.0, 3.0, 1e-9]), (3.0, [1.0, 2.0, 3.0, 0.0]),
                    (1.0, [2.25]), (10.0, [1.0, -0.5, 2.0, 0.3])]:
        f.row("lorentz", [w, *rest])
    errors_fixed(f, "lorentz", [1.0, 1.5, *osc], [fo.P, fo.F])
    for bad in [[NAN, 3.0, 0.1], [1.0, -3.0, 0.1], [1.0, 3.0, -0.1]]:
        f.row("lorentz", [1.0, 1.5, *bad])
    # Rakic-like test numbers for a noble metal (not the published parameters).
    dl = [9.0, 0.76, 0.05, 0.02, 0.8, 0.24, 0.01, 2.0, 0.35, 0.07, 3.5, 1.0]
    sweep(f, "drude_lorentz", geom(0.2, 1.5, 6), dl, "-")
    for w, rest in [(2.0, dl), (5.0, dl), (0.8, [9.0, 0.76, 0.05, 0.02, 0.8, 0.0]),
                    (1e-4, [9.0, 0.76, 0.05]), (1.0, [0.0, 0.0, 0.0])]:
        f.row("drude_lorentz", [w, *rest])
    errors_fixed(f, "drude_lorentz", [1.0, *dl], [fo.P, fo.N, fo.N, fo.N])
    f.row("drude_lorentz", [1.0, *dl[:4], NAN, 0.8, 0.24])


def bb_rows(f: FloatFile) -> None:
    """Brendel-Bormann (test numbers in eV)."""
    bb = [9.0, 0.8, 0.05, 0.03, 0.9, 0.2, 0.3, 0.1, 2.5, 0.8, 0.6]
    for w in geom(0.3, 6.0, 8):
        f.row("brendel_bormann", [w, *bb])
    for w, rest in [(1.0, [9.0, 0.8, 0.05]), (0.9, [9.0, 0.0, 0.0, 0.03, 0.9, 0.02, 0.05]),
                    (2.0, [9.0, 0.5, 0.05, 0.1, 2.0, 0.5, 2.0]),
                    (40.0, [9.0, 0.8, 0.05, 0.03, 0.9, 0.2, 0.3])]:
        f.row("brendel_bormann", [w, *rest])
    errors_fixed(f, "brendel_bormann", [1.0, *bb], [fo.P, fo.N, fo.N, fo.N])
    for bad in [[0.03, 0.9, 0.2, 0.0], [0.03, -0.9, 0.2, 0.3], [NAN, 0.9, 0.2, 0.3]]:
        f.row("brendel_bormann", [1.0, *bb[:4], *bad])


def optical_rows(f: FloatFile) -> None:
    """Return the n, k and permittivity conversions, absorption, photon energy."""
    for e in [(2.25, 0.0), (2.25, 0.1), (-30.0, 1.5), (-1e6, 1.0), (-1e6, 1e-3), (0.0, 0.0),
              (0.0, 4.0), (-4.0, 0.0), (1e-300, 1e-300), (1e300, 1e300), (-1e300, 1.0)]:
        f.row("nk_from_permittivity", list(e))
    for e in [(NAN, 1.0), (INF, 1.0), (1.0, -1.0), (1.0, NAN), (1.0, INF)]:
        f.row("nk_from_permittivity", list(e))
    for nk in [(1.5, 0.0), (0.2, 3.4), (1.0, 1.0 + 2.0**-30), (3.0, 3.0), (0.0, 0.0),
               (1e200, 1e200), (2.0, 1e-30)]:
        f.row("permittivity_from_nk", list(nk))
    errors_fixed(f, "permittivity_from_nk", [1.5, 0.1], [fo.N, fo.N])
    for k in geom(1e-8, 10.0, 6):
        f.row("absorption_coefficient", [k, 0.5], "up", "absorption-up")
    f.row("absorption_coefficient", [0.0, 0.5])
    f.row("absorption_coefficient", [3.0, 1e-300])
    errors_fixed(f, "absorption_coefficient", [0.1, 0.5], [fo.N, fo.P])
    for fn in ["photon_energy_ev", "wavelength_um"]:
        for v in [0.1, 0.5876, 1.0, 1.239841984332, 10.0, 1e-300, 1e30]:
            f.row(fn, [v])
        errors_fixed(f, fn, [1.0], [fo.P])


def derived_rows(f: FloatFile) -> None:
    """Group index, group velocity dispersion, dispersion parameter, Abbe number."""
    for lam, n, dn in [(1.55, 1.444, -0.0119), (0.8, 1.4533, -0.0173), (1.0, 2.0, 1.0),
                       (1.0, 1.0, 1.0 - 2.0**-40), (0.5, 1.5, 0.0)]:
        f.row("group_index", [lam, n, dn])
    errors_fixed(f, "group_index", [1.55, 1.444, -0.0119], [fo.P, fo.P, fo.F])
    for fn in ["group_velocity_dispersion", "dispersion_parameter"]:
        for lam, d2 in [(1.55, -0.00418), (0.8, 0.04), (1.3, 0.0), (2.0, -1.0), (1e-3, 1e5)]:
            f.row(fn, [lam, d2])
        errors_fixed(f, fn, [1.55, -0.004], [fo.P, fo.F])
    for nd, nf, nc in [(1.5168, 1.52238, 1.51432), (1.4585, 1.46317, 1.45637),
                       (1.0, 1.1, 1.0), (1.5, 1.5, 1.5), (1.5, 1.49, 1.5), (2.0, 2.0 + 2.0**-40,
                                                                             2.0)]:
        f.row("abbe_number", [nd, nf, nc])
    errors_fixed(f, "abbe_number", [1.5, 1.51, 1.49], [fo.P, fo.P, fo.P])


def tabulated_rows(f: FloatFile) -> None:
    """Linear interpolation of tabulated n and k."""
    table = [0.4, 0.05, 2.2, 0.5, 0.06, 2.9, 0.6, 0.2, 3.1, 0.8, 0.25, 4.9, 1.2, 0.3, 8.0]
    for lam in [0.4, 0.45, 0.5, 0.55, 0.6, 0.7, 0.8, 1.0, 1.2]:
        f.row("interpolate_nk", [lam, *table], "up", "interp-n-up")
    f.row("interpolate_nk", [0.4 + 2.0**-40, *table])
    f.row("interpolate_nk", [1.0, 1.0, 1.5, 0.0, 1.0 + 2.0**-30, 1.6, 0.1])
    for lam in [0.39, 1.21, NAN, INF, 0.0]:
        f.row("interpolate_nk", [lam, *table])
    f.row("interpolate_nk", [0.5, 0.5, 1.5, 0.0])
    f.row("interpolate_nk", [0.5, 0.4, 1.5, 0.0, 0.4, 1.6, 0.0])
    f.row("interpolate_nk", [0.5, 0.6, 1.5, 0.0, 0.4, 1.6, 0.0])
    f.row("interpolate_nk", [0.5, 0.4, -1.5, 0.0, 0.6, 1.6, 0.0])
    f.row("interpolate_nk", [0.5, 0.4, 1.5, NAN, 0.6, 1.6, 0.0])


def dispatch_rows(f: FloatFile) -> None:
    """evaluate: every formula number, padding, zero pairs, and the errors."""
    cases = [(1, 1.55, [0.0, *SILICA]), (1, 1.55, [0.0, *SILICA, 0.0, 0.0]),
             (1, 1.55, [0.0, 0.0, 1.55, *SILICA]), (2, 1.0, [0.0, 2.282, 0.01185, 3.27644,
                                                             282.734]),
             (3, 0.7, [2.25, -0.01, 2.0, 0.012, -2.0]), (5, 0.6, [1.5046, 0.0042, -2.0]),
             (6, 0.6, [0.0, 0.05792105, 238.0185, 0.00167917, 57.362]),
             (4, 1.0, [2.0, 0.8, 2.0, 0.1, 2.0, 1.2, 2.0, 9.0, 2.0, -0.01, 2.0]),
             (7, 0.6, [1.38, 0.0072, -1e-4, -2e-4, 1e-6, -1e-8]), (8, 0.6, [0.15, 0.1, 0.01]),
             (9, 1.0, [2.0, 0.05, 0.02, 0.1, 0.3, 0.01]), (1, 0.6, [1.25]), (5, 0.6, [])]
    for formula, lam, c in cases:
        f.row("evaluate", [formula, lam, *c])
    f.row("evaluate", [0, 1.0, 1.0])
    f.row("evaluate", [10, 1.0, 1.0])
    f.row("evaluate", [1, 1.0, *([0.1] * 18)])
    f.row("evaluate", [1, NAN, 0.0, *SILICA])
    f.row("evaluate", [1, 0.1162414, 0.0, *SILICA])


def materials_rows(f: FloatFile) -> None:
    """refractive_index of each built-in material: a sweep inside the range, the ends."""
    for i, m in enumerate(ma.MATERIALS):
        lo, hi = m.range_um
        for lam in geom(lo, hi, 5):
            f.row("refractive_index", [i, lam])
        f.row("refractive_index", [i, m.spot[0]])
        f.row("refractive_index", [i, lo * 0.99])
        f.row("refractive_index", [i, hi * 1.01])
    f.row("refractive_index", [0, NAN])


def float_rows(f: FloatFile) -> None:
    """Every float function of the plan."""
    for builder in [sellmeier_rows, cauchy_rows, polynomial_rows, forms_rows, oscillator_rows,
                    bb_rows, optical_rows, derived_rows, tabulated_rows, dispatch_rows,
                    materials_rows]:
        builder(f)


# ---------------------------------------------------------------- exact file (texts)


def hexbits(v: float) -> str:
    """Return the 16 hex digits of the float64 bits of v."""
    return struct.pack(">d", float(v)).hex()


def parse_number(t: str) -> float:
    """Return a number of the YAML subset: the Rust f64 parser accepts it and it is finite."""
    v = float(t)
    if not math.isfinite(v) or t.strip() != t or "_" in t:
        raise ValueError(t)
    return v


def data_items(text: str) -> list[tuple[str, list[str]]]:
    """Return the DATA items as (type, lines of the item) (route O of the reader)."""
    lines = [ln.removesuffix("\r") for ln in text.split("\n")]
    if "DATA:" not in [ln.rstrip() for ln in lines]:
        msg = "no DATA"
        raise ValueError(msg)
    start = [ln.rstrip() for ln in lines].index("DATA:") + 1
    items: list[tuple[str, list[str]]] = []
    for ln in lines[start:]:
        if ln and not ln[0].isspace() and not ln.startswith("-"):
            break
        s = ln.strip()
        if s.startswith("- type: "):
            items.append((s.removeprefix("- type: ").strip(), [ln]))
        elif items:
            items[-1][1].append(ln)
    return items


def references_of(text: str) -> str:
    """Return the REFERENCES text of a file (single-line form; else empty)."""
    for ln in text.split("\n"):
        if ln.startswith("REFERENCES:"):
            v = ln.removeprefix("REFERENCES:").strip()
            if v.startswith(("|", ">")):
                return ""
            if len(v) >= 2 and v[0] == v[-1] == '"':
                v = v[1:-1]
            return v
    return ""


def key_value(lines: list[str], key: str) -> str:
    """Return the value of `key:` inside an item."""
    for ln in lines:
        s = ln.strip()
        if s.startswith(key + ":"):
            return s.removeprefix(key + ":").strip()
    raise ValueError(key)


def parse_formula_py(text: str) -> str:
    """Route O of parse_formula: the value text, or raise ValueError."""
    item = next((i for i in data_items(text) if i[0].startswith("formula ")), None)
    if item is None:
        msg = "no formula item"
        raise ValueError(msg)
    number = item[0].removeprefix("formula ").strip()
    if number not in {str(i) for i in range(1, 10)}:
        raise ValueError(number)
    lo, hi = (parse_number(t) for t in key_value(item[1], "wavelength_range").split())
    if not 0 < lo < hi:
        msg = "range"
        raise ValueError(msg)
    coeffs = [parse_number(t) for t in key_value(item[1], "coefficients").split()]
    if not 1 <= len(coeffs) <= 17:
        msg = "count"
        raise ValueError(msg)
    padded = coeffs + [0.0] * (17 - len(coeffs))
    return "|".join([number, str(len(coeffs)), f"{hexbits(lo)},{hexbits(hi)}",
                     ",".join(hexbits(c) for c in padded), references_of(text)])


def parse_tabulated_py(text: str, size: int) -> tuple[str | None, str | None]:
    """Route O of parse_tabulated: (value, error name)."""
    item = next((i for i in data_items(text) if i[0] in {"tabulated nk", "tabulated n"}), None)
    if item is None:
        return None, "text"
    cols = 3 if item[0] == "tabulated nk" else 2
    head = next(j for j, ln in enumerate(item[1]) if ln.strip().startswith("data:"))
    indent = len(item[1][head]) - len(item[1][head].lstrip())
    rows = []
    for ln in item[1][head + 1:]:
        if not ln.strip() or len(ln) - len(ln.lstrip()) <= indent:
            break
        parts = ln.split()
        if len(parts) != cols:
            return None, "text"
        try:
            vals = [parse_number(t) for t in parts]
        except ValueError:
            return None, "text"
        rows.append(vals if cols == 3 else [*vals, 0.0])
    if not rows or any(b[0] <= a[0] for a, b in pairwise(rows)):
        return None, "text"
    if len(rows) > size:
        return None, "out"
    flat = ",".join(hexbits(v) for r in rows for v in r)
    return f"{len(rows)}|{flat}", None


def yaml_formula(m: Material, *, quotes: bool = True, extra: str = "") -> str:
    """Return a YAML text in the refractiveindex.info layout for one material (own text)."""
    ref = f'"{m.references}"' if quotes else m.references
    coeffs = " ".join(repr(c) for c in m.coefficients)
    return (f"# test text written by tools/oracle/gen_fixtures.py\nREFERENCES: {ref}\n"
            f'COMMENTS: "test"\nDATA:\n  - type: formula {m.formula}\n'
            f"    wavelength_range: {m.range_um[0]!r} {m.range_um[1]!r}\n"
            f"    coefficients: {coeffs}\n{extra}SPECS:\n    temperature: 20.0 C\n")


def yaml_table(kind: str, rows: list[list[float]], ref: str = '"test table"') -> str:
    """Return a tabulated YAML text (test numbers)."""
    body = "".join("        " + " ".join(repr(v) for v in r) + "\n" for r in rows)
    return (f"REFERENCES: {ref}\nDATA:\n  - type: tabulated {kind}\n    data: |\n{body}"
            "SPECS:\n    n_absolute: true\n")


def escape(text: str) -> str:
    r"""Return the fixture form of a text: backslash as \\, newline as \n, tab as \t."""
    return text.replace("\\", "\\\\").replace("\n", "\\n").replace("\t", "\\t").replace(
        "\r", "\\r")


@dataclass
class ExactFile:
    """The rows of exact.tsv."""

    rows: list[str] = field(default_factory=list)

    def add(self, function: str, args: str, value: str | None, error: str | None = None) -> None:
        """Add one row (route X: none for these functions)."""
        e = "-" if error is None else error
        v = "-" if value is None else value
        self.rows.append(f"{function}\t{args}\t{e}\t{v}\t-")


def loader_rows(e: ExactFile) -> None:
    """parse_formula and parse_tabulated over own texts in the refractiveindex.info layout."""
    texts = [yaml_formula(m) for m in ma.MATERIALS]
    texts.append(yaml_formula(ma.MATERIALS[0], quotes=False))
    texts.append(yaml_formula(ma.MATERIALS[0]).replace("\n", "\r\n"))
    texts.append(yaml_formula(ma.MATERIALS[0]).replace('REFERENCES: "', 'REFERENCES: |\n  "'))
    texts.append('REFERENCES: "two items"\nDATA:\n  - type: tabulated nk\n    data: |\n'
                 "        0.5 1.5 0.0\n  - type: formula 2\n    wavelength_range: 0.4 5.0\n"
                 "    coefficients: 0 2.282 0.01185 3.27644 282.734\n")
    good = yaml_formula(ma.MATERIALS[0])
    bad = [good.replace("DATA:", "DATA_X:"), good.replace("formula 1", "formula 10"),
           good.replace("formula 1", "formula 0"), good.replace("6.7", "0.1"),
           good.replace("0.21 6.7", "0.21"), good.replace("0.6961663", "0.69x"),
           good.replace("0.6961663", "inf"), good.replace("coefficients: ", "coefficients:"
                                                          " 1 2 3 4 5 6 7 8 9 10 11 "),
           good.replace("    coefficients: ", "    coeff: "),
           good.replace("0.21 6.7", "-0.21 6.7"), yaml_table("nk", [[0.5, 1.5, 0.0]])]
    for t in texts + bad:
        try:
            v, err = parse_formula_py(t), None
        except (ValueError, StopIteration):
            v, err = None, "InvalidInput:text"
        e.add("parse_formula", escape(t), v, err)
    tab = [[0.3 + 0.1 * i, 1.4 + 0.01 * i, 0.001 * i] for i in range(12)]
    tcases = [(yaml_table("nk", tab), 64), (yaml_table("n", [r[:2] for r in tab]), 64),
              (yaml_table("nk", tab), 12), (yaml_table("nk", tab), 11),
              (yaml_table("nk", [[0.5, 1.5, 0.1]]), 1), (yaml_table("k", tab), 64),
              (yaml_table("nk", [[0.5, 1.5, 0.1], [0.5, 1.6, 0.1]]), 8),
              (yaml_table("nk", [[0.5, 1.5], [0.6, 1.6]]), 8),
              (yaml_table("nk", [[0.5, 1.5, 0.1], [0.6, float("nan"), 0.1]]), 8),
              (yaml_table("nk", tab).replace("DATA:", "DATA_X:"), 64),
              (yaml_table("nk", tab) + "  - type: tabulated n\n    data: |\n        2.0 1.1\n", 64),
              (yaml_formula(ma.MATERIALS[0]), 8)]
    for t, size in tcases:
        try:
            v, err = parse_tabulated_py(t, size)
        except ValueError:
            v, err = None, "text"
        e.add("parse_tabulated", f"{size},{escape(t)}", v,
              None if err is None else f"InvalidInput:{err}")
    check_loader_route_s()


def check_loader_route_s() -> None:
    """Route S of the reader: the parsed values equal the values the texts were made of."""
    for m in ma.MATERIALS:
        v = parse_formula_py(yaml_formula(m)).split("|")
        coeffs = [struct.unpack(">d", bytes.fromhex(h))[0] for h in v[3].split(",")]
        want = list(m.coefficients) + [0.0] * (17 - len(m.coefficients))
        if coeffs != want or v[4] != m.references or int(v[0]) != m.formula:
            msg = f"route S of the reader differs: {m.name}"
            raise SystemExit(msg)


def material_text(m: Material) -> str:
    """Return the value text of a material row."""
    return "|".join([m.name, str(m.formula), ",".join(hexbits(c) for c in m.coefficients),
                     f"{hexbits(m.range_um[0])},{hexbits(m.range_um[1])}", m.references])


def materials_exact(e: ExactFile) -> None:
    """Material (the table) and find (by name)."""
    for i, m in enumerate(ma.MATERIALS):
        e.add("material", str(i), material_text(m))
    e.add("material", str(len(ma.MATERIALS)), "none")
    for i, m in enumerate(ma.MATERIALS):
        e.add("find", m.name, str(i))
    for name in ["Fused_Silica", "fused silica", "", "bk7", "silicon "]:
        e.add("find", name, "none")


def spot_check() -> None:
    """Gross typing check of materials.py: each model near its recalled index (3e-3)."""
    for m in ma.MATERIALS:
        name, args = fo.evaluate_formula(m.formula, [mpf(c) for c in m.coefficients])
        with mpmath.workprec(fo.PREC):
            n = fo.FUNCS[name].method(fo.Ctx("exact"), [mpf(m.spot[0]), *args])[0]
        if abs(float(n) - m.spot[1]) > 3e-3:
            msg = f"spot check failed: {m.name}: {float(n)} vs {m.spot[1]}"
            raise SystemExit(msg)


def versions() -> str:
    """Return the versions of the oracle environment."""
    return (f"python {platform.python_version()}; mpmath {mpmath.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}")


def float_header(ty: str, date: str, ks: dict[str, int], rejected: dict[str, int]) -> list[str]:
    """Return the header lines of a float file."""
    bits, _, _, _ = TYPES[ty]
    eps = "2^-52" if bits == 53 else "2^-23"
    return [
        f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}; {versions()}",
        (f"# type: {'float64' if bits == 53 else 'float32'}; args: the arguments as exact "
         "values of the type, comma-separated, in the order of the signature (slices flat)"),
        ("# outputs: o, scale and x are comma lists, one entry per output (n; n, dn, d2n; "
         "re, im)"),
        ("# route O: o = the method of the stub doc at 200 bits (tools/oracle/formulas.py), "
         "rounded to f64; route S (another form, mpmath complex arithmetic, mpmath.diff or "
         "mpmath.quad) agrees within 1e-40 of the scale (Brendel-Bormann: 1e-20)"),
        (f"# bound per output: |y - o| <= k * (eps * scale + tiny); eps = {eps}; tiny = the "
         "smallest normal value of the type; scale = the sum of the moduli of the terms "
         "(formulas.py, *_scale)"),
        ("# k: the smallest power of two at least 4 times the largest error of the method "
         "run at the precision of the type (mpmath rounds each operation), at least 16"),
        ("# route X: x = numpy or scipy in float64 where within 1e-9 * scale of o; check "
         "|y - x| <= bound + |x - o|"),
        ("# route P: mono up or down (first output) over the rows of one group in file "
         "order: no step against the direction larger than 2 * bound"),
        "# error: NoValue or InvalidInput:<argument name>",
        "# k by function: " + ", ".join(f"{k} {v}" for k, v in ks.items()),
        "# rows that reject the plain form: " + (", ".join(f"{k} {v}" for k, v in
                                                            rejected.items()) or "none"),
    ]


def exact_header(date: str) -> list[str]:
    """Return the header lines of exact.tsv."""
    return [
        f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}; {versions()}",
        ("# exact results, function = parse_formula, parse_tabulated, material, find; "
         "layout in PLAN.md, section 'Fixture layout'; a float is the 16 hex digits of its "
         "f64 bits"),
        (r"# texts: backslash as \\, newline as \n, tab as \t, carriage return as \r"),
        ("# route O: the reader of the grammar of src/loader.rs in Python (gen_fixtures.py); "
         "route S: the parsed values equal the values the texts were made of; route X: none "
         "(no YAML package in the oracle environment)"),
        "# error: InvalidInput:<argument name>",
    ]


def write(path: pathlib.Path, header: list[str], columns: str, rows: list[str]) -> None:
    """Write one fixture file."""
    text = "\n".join([*header, columns, *rows]) + "\n"
    path.write_text(text, encoding="utf-8")


def main() -> int:
    """Generate every fixture file and the MANIFEST."""
    p = argparse.ArgumentParser()
    p.add_argument("--date", required=True)
    date = p.parse_args().date
    spot_check()
    files = {}
    for ty, name in [("f64", "values.tsv"), ("f32", "values_f32.tsv")]:
        f = FloatFile(ty)
        float_rows(f)
        rows, ks, rejected = f.finish()
        write(FIX / name, float_header(ty, date, ks, rejected), COLUMNS, rows)
        files[name] = len(rows)
    e = ExactFile()
    loader_rows(e)
    materials_exact(e)
    write(FIX / "exact.tsv", exact_header(date), "function\targs\terror\tvalue\tx", e.rows)
    files["exact.tsv"] = len(e.rows)
    lines = ["# sha256 data-rows path (written by tools/oracle/gen_fixtures.py)"]
    for name, n in files.items():
        lines.append(f"{hashlib.sha256((FIX / name).read_bytes()).hexdigest()} {n} "
                     f"tests/fixtures/{name}")
    for src in ["formulas.py", "materials.py", "gen_fixtures.py"]:
        path = HERE / src
        lines.append(f"{hashlib.sha256(path.read_bytes()).hexdigest()} 0 tools/oracle/{src}")
    (FIX / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")
    for name, n in files.items():
        print(f"{name}: {n} rows")
    return 0


if __name__ == "__main__":
    sys.exit(main())
