"""The only oracle text of ricemath-materials-optical: input rules, methods, route S, scales.

Every float function of the crate has an entry in FUNCS:

- `method(ctx, a)`: the method of the stub doc, operation by operation in the order of the
  Rust code. Run at 200 bits it is route O (the closed form at about 60 digits); run at 53
  or 24 bits (mpmath rounds each operation) it is the float mirror that sets the tolerance
  factor k of each function. Constants of the method are rounded to the type by `ctx.const`.
- `alt(a)`: route S, a second calculation at 100 digits that does not use the stated
  method (another algebraic form, mpmath complex arithmetic, a numerical derivative or a
  numerical integral).
- `scale(a, o)`: the scale of the bound of each output (the sum of the moduli of the terms
  of the stated sum, so that a cancellation does not make the bound zero).
- `x(a)`: route X, an independent float64 calculation with numpy or scipy.
- `naive(ctx, a)`: the plain form that the hard rows must reject (some functions only).

This file holds no data of a standard or a catalogue. The material coefficients are in
`materials.py`.
"""

from __future__ import annotations

from collections.abc import Callable, Sequence
from dataclasses import dataclass, field
from fractions import Fraction
from itertools import pairwise

import mpmath
import numpy as np
import scipy.constants
import scipy.special
from mpmath import mpc, mpf

P, N, F = "P", "N", "F"
PREC = 200
ALT_DPS = 100

# Exact SI defining constants (2019): h c / e in eV um, c in um/ps.
HC_EV_UM = Fraction(662607015, 10**42) * 299792458 / Fraction(1602176634, 10**28) * 10**6
C_UM_PS = Fraction(299792458, 10**6)


class NoValueError(Exception):
    """The model has no finite value at the arguments (a pole, a band, an overflow)."""


class InvalidError(Exception):
    """An argument breaks its rule; the message is the argument name."""


@dataclass
class Ctx:
    """The type of a run: f64, f32 or exact (route O)."""

    ty: str

    def const(self, v: float) -> mpf:
        """Return the decimal constant `v` as the type holds it (T::from_f64), or exact."""
        if self.ty == "f32":
            return mpf(float(np.float32(v)))
        if self.ty == "f64":
            return mpf(v)
        return mpf(repr(v))

    def pi(self) -> mpf:
        """Return pi as the type holds it (T::PI), or exact."""
        if self.ty == "exact":
            return +mpmath.pi
        return self.const(float(mpmath.pi))


def fma(a: mpf, b: mpf, c: mpf) -> mpf:
    """Return a b + c with one rounding at the working precision."""
    return mpmath.fadd(mpmath.fmul(a, b, exact=True), c)


def check(value: mpf, rule: str) -> bool:
    """Return True when the value meets the rule P, N or F."""
    if not mpmath.isfinite(value):
        return False
    if rule == P:
        return value > 0
    if rule == N:
        return value >= 0
    return True


@dataclass
class Sig:
    """The arguments of a function: fixed arguments, then optional rows of a slice."""

    fixed: list[tuple[str, str]]
    rows: tuple[str, list[str]] | None = None

    def validate(self, a: Sequence[float]) -> None:
        """Raise InvalidError with the name of the first argument that breaks its rule."""
        nf = len(self.fixed)
        for (name, rule), v in zip(self.fixed, a[:nf], strict=False):
            if not check(mpf(v), rule):
                raise InvalidError(name)
        if self.rows is not None:
            name, rules = self.rows
            rest = a[nf:]
            if len(rest) % len(rules):
                raise InvalidError(name)
            for i, v in enumerate(rest):
                if not check(mpf(v), rules[i % len(rules)]):
                    raise InvalidError(name)

    def split(self, a: Sequence[mpf]) -> tuple[list[mpf], list[list[mpf]]]:
        """Return the fixed arguments and the rows."""
        nf = len(self.fixed)
        rows = []
        if self.rows is not None:
            w = len(self.rows[1])
            rows = [list(a[i:i + w]) for i in range(nf, len(a), w)]
        return list(a[:nf]), rows


Method = Callable[["Ctx", list[mpf]], list[mpf]]


@dataclass
class Func:
    """One float function of the crate."""

    sig: Sig
    method: Callable[[Ctx, list[mpf]], list[mpf]]
    alt: Callable[[list[mpf]], list[mpf]]
    scale: Callable[[list[mpf], list[mpf]], list[mpf]]
    x: Callable[[list[float]], list[float] | None]
    naive: Callable[[Ctx, list[mpf]], list[mpf]] | None = None
    outputs: int = 1
    k_floor: dict[str, int] = field(default_factory=dict)
    alt_dps: int = ALT_DPS
    alt_tol: float = 1e-40


def index_from_square(s: mpf) -> mpf:
    """Return sqrt(s), or raise NoValueError when s is not greater than 0."""
    if not s > 0:
        raise NoValueError
    return mpmath.sqrt(s)


def positive(n: mpf) -> mpf:
    """Return n, or raise NoValueError when n is not greater than 0."""
    if not n > 0:
        raise NoValueError
    return n


# ---------------------------------------------------------------- sellmeier (formulas 1, 2)

def _f1_terms(a: list[mpf]) -> tuple[mpf, mpf, list[list[mpf]]]:
    fixed, rows = SIG_F1.split(a)
    return fixed[0], fixed[1], rows


def sellmeier_m(_ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """Compute formula 1, the stable form q = (l / (l - c)) (l / (l + c))."""
    lam, a0, terms = _f1_terms(a)
    s = 1 + a0
    for b, c in terms:
        below = lam - c
        if below == 0:
            raise NoValueError
        s = s + b * ((lam / below) * (lam / (lam + c)))
    return [index_from_square(s)]


def sellmeier_naive(_ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """Compute formula 1, the plain form b l^2 / (l^2 - c^2)."""
    lam, a0, terms = _f1_terms(a)
    s = 1 + a0
    for b, c in terms:
        d = lam * lam - c * c
        if d == 0:
            raise NoValueError
        s = s + b * (lam * lam) / d
    return [index_from_square(s)]


def sellmeier_alt(a: list[mpf]) -> list[mpf]:
    """Route S: n^2 = 1 + a + sum b + sum b c^2 / (l^2 - c^2)."""
    lam, a0, terms = _f1_terms(a)
    s = 1 + a0 + sum(b for b, _ in terms)
    s += sum(b * c**2 / (lam**2 - c**2) for b, c in terms)
    return [mpmath.sqrt(s)]


def f1_abs(a: list[mpf]) -> mpf:
    """Return |1 + a| + sum |b q|, the scale of the sum n^2 of formula 1."""
    lam, a0, terms = _f1_terms(a)
    return abs(1 + a0) + sum(abs(b * lam**2 / (lam**2 - c**2)) for b, c in terms)


def sellmeier_scale(a: list[mpf], o: list[mpf]) -> list[mpf]:
    """Scale of n: max(n, (sum of the moduli of the terms of n^2) / (2 n))."""
    return [max(abs(o[0]), f1_abs(a) / (2 * o[0]))]


def sellmeier_x(a: list[float]) -> list[float]:
    """Route X: numpy float64, plain form."""
    v = np.array(a, dtype=np.float64)
    lam, a0, t = v[0], v[1], v[2:].reshape(-1, 2)
    s = 1.0 + a0 + np.sum(t[:, 0] * lam**2 / (lam**2 - t[:, 1] ** 2))
    return [float(np.sqrt(s))]


def sellmeier2_m(_ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """Compute formula 2: q = (l l) / fma(l, l, -c)."""
    lam, a0, terms = _f1_terms(a)
    square = lam * lam
    s = 1 + a0
    for b, c in terms:
        d = fma(lam, lam, -c)
        if d == 0:
            raise NoValueError
        s = s + b * (square / d)
    return [index_from_square(s)]


def sellmeier2_alt(a: list[mpf]) -> list[mpf]:
    """Route S: n^2 = 1 + a + sum b + sum b c / (l^2 - c)."""
    lam, a0, terms = _f1_terms(a)
    s = 1 + a0 + sum(b for b, _ in terms) + sum(b * c / (lam**2 - c) for b, c in terms)
    return [mpmath.sqrt(s)]


def sellmeier2_scale(a: list[mpf], o: list[mpf]) -> list[mpf]:
    """Scale of n for formula 2."""
    lam, a0, terms = _f1_terms(a)
    s = abs(1 + a0) + sum(abs(b * lam**2 / (lam**2 - c)) for b, c in terms)
    return [max(abs(o[0]), s / (2 * o[0]))]


def sellmeier2_x(a: list[float]) -> list[float]:
    """Route X: numpy float64, plain form."""
    v = np.array(a, dtype=np.float64)
    lam, a0, t = v[0], v[1], v[2:].reshape(-1, 2)
    return [float(np.sqrt(1.0 + a0 + np.sum(t[:, 0] * lam**2 / (lam**2 - t[:, 1]))))]


def derivatives_m(ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """Compute formula 1 and its first two derivatives, in the order of the Rust code."""
    lam, a0, terms = _f1_terms(a)
    three = ctx.const(3.0)
    s, s1, s2 = 1 + a0, mpf(0), mpf(0)
    for b, c in terms:
        below = lam - c
        if below == 0:
            raise NoValueError
        q = (lam / below) * (lam / (lam + c))
        w = (c / (lam - c)) * (c / (lam + c))
        t = b * w
        s = s + b * q
        s1 = s1 - 2 * t * q / lam
        s2 = s2 + 2 * t * (three * q + w) * q / (lam * lam)
    n = index_from_square(s)
    n1 = s1 / (2 * n)
    n2 = (s2 - 2 * n1 * n1) / (2 * n)
    return [n, n1, n2]


def derivatives_alt(a: list[mpf]) -> list[mpf]:
    """Route S: mpmath.diff of route S of formula 1 (numerical derivatives at 100 digits)."""
    rest = a[1:]

    def n_of(lam: mpf) -> mpf:
        return sellmeier_alt([lam, *rest])[0]

    lam = a[0]
    h = lam * mpf(10) ** -30
    return [n_of(lam), mpmath.diff(n_of, lam, 1, h=h), mpmath.diff(n_of, lam, 2, h=h)]


def derivatives_scale(a: list[mpf], o: list[mpf]) -> list[mpf]:
    """Scales of n, dn and d2n from the moduli of the terms of the three sums."""
    lam, _, terms = _f1_terms(a)
    n, n1, n2 = o
    big = f1_abs(a)
    a1 = sum(abs(2 * b * c**2 * lam / (lam**2 - c**2) ** 2) for b, c in terms)
    a2 = sum(abs(2 * b * c**2 * (3 * lam**2 + c**2) / (lam**2 - c**2) ** 3) for b, c in terms)
    rel = big / (2 * n * n)
    sc1 = max(abs(n1), a1 / (2 * n) + abs(n1) * rel)
    sc2 = max(abs(n2), (a2 + 2 * n1 * n1 + 4 * abs(n1) * sc1) / (2 * n) + abs(n2) * rel)
    return [max(n, big / (2 * n)), sc1, sc2]


def derivatives_x(a: list[float]) -> list[float]:
    """Route X: numpy float64 of the derivative formulas in the plain form."""
    v = np.array(a, dtype=np.float64)
    lam, a0, t = v[0], v[1], v[2:].reshape(-1, 2)
    b, c = t[:, 0], t[:, 1]
    d = lam**2 - c**2
    s = 1.0 + a0 + np.sum(b * lam**2 / d)
    s1 = np.sum(-2.0 * b * c**2 * lam / d**2)
    s2 = np.sum(2.0 * b * c**2 * (3.0 * lam**2 + c**2) / d**3)
    n = np.sqrt(s)
    n1 = s1 / (2.0 * n)
    return [float(n), float(n1), float((s2 - 2.0 * n1 * n1) / (2.0 * n))]


SIG_F1 = Sig([("lambda", P), ("a", F)], ("terms", [F, N]))
SIG_F2 = Sig([("lambda", P), ("a", F)], ("terms", [F, F]))

# ---------------------------------------------------------------- cauchy (formulas 5, 7)


def pairs(a: list[mpf], nf: int) -> list[tuple[mpf, mpf]]:
    """Return the rows of two after nf fixed arguments."""
    return [(a[i], a[i + 1]) for i in range(nf, len(a), 2)]


def cauchy_m(_ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """Compute formula 5: n = a + sum c l^p, powf per term."""
    n = a[1]
    for c, p in pairs(a, 2):
        n = n + c * mpmath.power(a[0], p)
    return [positive(n)]


def cauchy_alt(a: list[mpf]) -> list[mpf]:
    """Route S: the powers as exp(p ln l)."""
    return [a[1] + sum(c * mpmath.exp(p * mpmath.log(a[0])) for c, p in pairs(a, 2))]


def cauchy_scale(a: list[mpf], o: list[mpf]) -> list[mpf]:
    """Scale: |a| + sum |c l^p| (and |n|)."""
    s = abs(a[1]) + sum(abs(c * mpmath.power(a[0], p)) for c, p in pairs(a, 2))
    return [max(abs(o[0]), s)]


def cauchy_x(a: list[float]) -> list[float]:
    """Route X: numpy float64."""
    v = np.array(a, dtype=np.float64)
    t = v[2:].reshape(-1, 2)
    return [float(v[1] + np.sum(t[:, 0] * np.power(v[0], t[:, 1])))]


def conrady_m(ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """Conrady: n = a + b / l + c / powf(l, 3.5)."""
    lam, a0, b, c = a
    return [positive(a0 + b / lam + c / mpmath.power(lam, ctx.const(3.5)))]


def conrady_alt(a: list[mpf]) -> list[mpf]:
    """Route S: c l^-3.5 as c exp(-3.5 ln l) / ... in one fraction."""
    lam, a0, b, c = a
    return [(a0 * lam**3.5 + b * lam**2.5 + c) / mpmath.exp(mpf(3.5) * mpmath.log(lam))]


def conrady_scale(a: list[mpf], o: list[mpf]) -> list[mpf]:
    """Scale: |a| + |b / l| + |c / l^3.5|."""
    lam, a0, b, c = a
    return [max(abs(o[0]), abs(a0) + abs(b / lam) + abs(c / lam**3.5))]


def conrady_x(a: list[float]) -> list[float]:
    """Route X: numpy float64."""
    lam, a0, b, c = (np.float64(v) for v in a)
    return [float(a0 + b / lam + c / lam**3.5)]


def herzberger_m(ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """Compute formula 7: L = 1 / fma(l, l, -0.028); the order of the stub doc."""
    lam, c1, c2, c3, c4, c5, c6 = a
    d = fma(lam, lam, -ctx.const(0.028))
    if d == 0:
        raise NoValueError
    big_l = 1 / d
    l2 = lam * lam
    n = c1 + c2 * big_l
    n = n + (c3 * big_l) * big_l
    n = n + c4 * l2
    n = n + (c5 * l2) * l2
    n = n + ((c6 * l2) * l2) * l2
    return [positive(n)]


def herzberger_alt(a: list[mpf], k028: mpf) -> list[mpf]:
    """Route S: Horner forms in L and in l^2."""
    lam, c1, c2, c3, c4, c5, c6 = a
    big_l = 1 / (lam**2 - k028)
    l2 = lam**2
    return [c1 + big_l * (c2 + big_l * c3) + l2 * (c4 + l2 * (c5 + l2 * c6))]


def herzberger_scale(a: list[mpf], o: list[mpf], k028: mpf) -> list[mpf]:
    """Scale: the sum of the moduli of the six terms."""
    lam, c1, c2, c3, c4, c5, c6 = a
    big_l = 1 / (lam**2 - k028)
    l2 = lam**2
    s = abs(c1) + abs(c2 * big_l) + abs(c3 * big_l**2) + abs(c4 * l2) + abs(c5 * l2**2)
    return [max(abs(o[0]), s + abs(c6 * l2**3) + abs(c2 * big_l) + 2 * abs(c3 * big_l**2))]


def herzberger_x(a: list[float]) -> list[float]:
    """Route X: numpy float64."""
    lam, c1, c2, c3, c4, c5, c6 = (np.float64(v) for v in a)
    big_l = 1.0 / (lam**2 - 0.028)
    return [float(c1 + c2 * big_l + c3 * big_l**2 + c4 * lam**2 + c5 * lam**4 + c6 * lam**6)]


# ---------------------------------------------------------------- polynomial (formulas 3, 4)


def polynomial_m(_ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """Compute formula 3: n^2 = a + sum c l^p."""
    s = a[1]
    for c, p in pairs(a, 2):
        s = s + c * mpmath.power(a[0], p)
    return [index_from_square(s)]


def polynomial_alt(a: list[mpf]) -> list[mpf]:
    """Route S: exp(p ln l)."""
    s = a[1] + sum(c * mpmath.exp(p * mpmath.log(a[0])) for c, p in pairs(a, 2))
    return [mpmath.sqrt(s)]


def polynomial_scale(a: list[mpf], o: list[mpf]) -> list[mpf]:
    """Scale: (|a| + sum |c l^p|) / (2 n)."""
    s = abs(a[1]) + sum(abs(c * mpmath.power(a[0], p)) for c, p in pairs(a, 2))
    return [max(abs(o[0]), s / (2 * o[0]))]


def polynomial_x(a: list[float]) -> list[float]:
    """Route X: numpy float64."""
    v = np.array(a, dtype=np.float64)
    t = v[2:].reshape(-1, 2)
    return [float(np.sqrt(v[1] + np.sum(t[:, 0] * np.power(v[0], t[:, 1]))))]


def formula4_terms(lam: mpf, c: list[mpf], *, rounded: bool) -> list[mpf]:
    """Return the six terms of formula 4 (rounded: in the order of the Rust code)."""
    out = []
    for k, e, r, f in [(c[1], c[2], c[3], c[4]), (c[5], c[6], c[7], c[8])]:
        if k == 0:
            continue
        d = fma(lam, lam, -mpmath.power(r, f)) if rounded else lam**2 - mpmath.power(r, f)
        if d == 0:
            raise NoValueError
        term = k * mpmath.power(lam, e) / d
        # The scale form carries the condition of the difference lam^2 - r^f.
        out.append(term if rounded else term * (1 + abs(mpmath.power(r, f)) / abs(d)))
    out += [k * mpmath.power(lam, e) for k, e in zip(c[9::2], c[10::2], strict=True) if k != 0]
    return out


def formula4_m(_ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """Compute formula 4: s = c1, then the nonzero terms in order."""
    s = a[1]
    for t in formula4_terms(a[0], a[1:], rounded=True):
        s = s + t
    return [index_from_square(s)]


def formula4_alt(a: list[mpf]) -> list[mpf]:
    """Route S: exp-log powers, the rational terms over one denominator each."""
    lam, c = a[0], a[1:]

    def pw(x: mpf, e: mpf) -> mpf:
        return mpmath.exp(e * mpmath.log(x)) if x != 0 else mpmath.power(x, e)

    s = c[0]
    for k, e, r, f in [(c[1], c[2], c[3], c[4]), (c[5], c[6], c[7], c[8])]:
        if k != 0:
            s += k * pw(lam, e) / (lam * lam - pw(r, f))
    s += sum(k * pw(lam, e) for k, e in zip(c[9::2], c[10::2], strict=True) if k != 0)
    return [mpmath.sqrt(s)]


def formula4_scale(a: list[mpf], o: list[mpf]) -> list[mpf]:
    """Scale: (|c1| + sum |term| + the moduli of the denominators' parts) / (2 n)."""
    terms = formula4_terms(a[0], a[1:], rounded=False)
    s = abs(a[1]) + sum(abs(t) for t in terms)
    return [max(abs(o[0]), s / (2 * o[0]))]


def formula4_x(a: list[float]) -> list[float]:
    """Route X: numpy float64."""
    lam, c = np.float64(a[0]), [np.float64(v) for v in a[1:]]
    s = c[0]
    for k, e, r, f in [(c[1], c[2], c[3], c[4]), (c[5], c[6], c[7], c[8])]:
        if k != 0:
            s += k * lam**e / (lam**2 - r**f)
    for k, e in zip(c[9::2], c[10::2], strict=True):
        if k != 0:
            s += k * lam**e
    return [float(np.sqrt(s))]


# ---------------------------------------------------------------- forms (formulas 6, 8, 9)


def gas_m(_ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """Compute formula 6: u = 1 / (l l); m = a + sum b / (c - u); n = 1 + m."""
    u = 1 / (a[0] * a[0])
    m = a[1]
    for b, c in pairs(a, 2):
        d = c - u
        if d == 0:
            raise NoValueError
        m = m + b / d
    return [positive(1 + m)]


def gas_alt(a: list[mpf]) -> list[mpf]:
    """Route S: b l^2 / (c l^2 - 1)."""
    lam = a[0]
    return [1 + a[1] + sum(b * lam**2 / (c * lam**2 - 1) for b, c in pairs(a, 2))]


def gas_scale(a: list[mpf], o: list[mpf]) -> list[mpf]:
    """Scale: 1 + |a| + sum |b / (c - u)| (1 + 2 u / |c - u|): the condition of c - u."""
    u = 1 / a[0] ** 2
    terms = sum(abs(b / (c - u)) * (1 + 2 * u / abs(c - u)) for b, c in pairs(a, 2))
    return [max(abs(o[0]), 1 + abs(a[1]) + terms)]


def gas_x(a: list[float]) -> list[float]:
    """Route X: numpy float64."""
    v = np.array(a, dtype=np.float64)
    t = v[2:].reshape(-1, 2)
    return [float(1.0 + v[1] + np.sum(t[:, 0] / (t[:, 1] - v[0] ** -2.0)))]


def retro_m(_ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """Compute formula 8: r = (c1 + (c2 l2) / fma(l, l, -c3)) + c4 l2; n^2 = (1 + 2 r) / (1 - r)."""
    lam, c1, c2, c3, c4 = a
    l2 = lam * lam
    d = fma(lam, lam, -c3)
    if d == 0:
        raise NoValueError
    r = (c1 + (c2 * l2) / d) + c4 * l2
    if not r < 1:
        raise NoValueError
    return [index_from_square((1 + 2 * r) / (1 - r))]


def retro_alt(a: list[mpf]) -> list[mpf]:
    """Route S: n^2 = 1 + 3 r / (1 - r)."""
    lam, c1, c2, c3, c4 = a
    r = c1 + c2 * lam**2 / (lam**2 - c3) + c4 * lam**2
    return [mpmath.sqrt(1 + 3 * r / (1 - r))]


def retro_scale(a: list[mpf], o: list[mpf]) -> list[mpf]:
    """Scale: the moduli of the terms of r, times the condition of n^2(r), over 2 n."""
    lam, c1, c2, c3, c4 = a
    r_abs = abs(c1) + abs(c2 * lam**2 / (lam**2 - c3)) + abs(c4 * lam**2)
    r = c1 + c2 * lam**2 / (lam**2 - c3) + c4 * lam**2
    s = (1 + 2 * r) / (1 - r)
    ds = 3 / (1 - r) ** 2
    return [max(abs(o[0]), (abs(s) + ds * (r_abs + 1)) / (2 * o[0]))]


def retro_x(a: list[float]) -> list[float]:
    """Route X: numpy float64."""
    lam, c1, c2, c3, c4 = (np.float64(v) for v in a)
    r = c1 + c2 * lam**2 / (lam**2 - c3) + c4 * lam**2
    return [float(np.sqrt((1.0 + 2.0 * r) / (1.0 - r)))]


def exotic_m(_ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """Compute formula 9: s = (c1 + c2 / fma(l, l, -c3)) + (c4 e) / (e e + c6), e = l - c5."""
    lam, c1, c2, c3, c4, c5, c6 = a
    d = fma(lam, lam, -c3)
    if d == 0:
        raise NoValueError
    e = lam - c5
    g = e * e + c6
    if g == 0:
        raise NoValueError
    return [index_from_square((c1 + c2 / d) + (c4 * e) / g)]


def exotic_alt(a: list[mpf]) -> list[mpf]:
    """Route S: the two fractions over one denominator."""
    lam, c1, c2, c3, c4, c5, c6 = a
    d = lam**2 - c3
    g = (lam - c5) ** 2 + c6
    return [mpmath.sqrt(c1 + (c2 * g + c4 * (lam - c5) * d) / (d * g))]


def exotic_scale(a: list[mpf], o: list[mpf]) -> list[mpf]:
    """Scale: the moduli of the three terms over 2 n."""
    lam, c1, c2, c3, c4, c5, c6 = a
    t2 = abs(c2 / (lam**2 - c3)) * (1 + lam**2 / abs(lam**2 - c3))
    e = lam - c5
    t3 = abs(c4 * e / (e * e + c6)) * (1 + (e * e + abs(c6)) / abs(e * e + c6))
    return [max(abs(o[0]), (abs(c1) + t2 + t3) / (2 * o[0]))]


def exotic_x(a: list[float]) -> list[float]:
    """Route X: numpy float64."""
    lam, c1, c2, c3, c4, c5, c6 = (np.float64(v) for v in a)
    return [float(np.sqrt(c1 + c2 / (lam**2 - c3) + c4 * (lam - c5) / ((lam - c5) ** 2 + c6)))]


# ---------------------------------------------------------------- complex helpers


def cdiv(p: tuple[mpf, mpf], q: tuple[mpf, mpf]) -> tuple[mpf, mpf]:
    """Smith's division in the order of crate::complex (each operation rounds)."""
    if abs(q[0]) >= abs(q[1]):
        r = q[1] / q[0]
        d = q[0] + q[1] * r
        return (p[0] + p[1] * r) / d, (p[1] - p[0] * r) / d
    r = q[0] / q[1]
    d = q[0] * r + q[1]
    return (p[0] * r + p[1]) / d, (p[1] * r - p[0]) / d


def drude_m(_ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """Drude: eps = eps_inf - ((wp / w) wp) / (w + i g)."""
    w, eps_inf, wp, g = a
    re, im = cdiv(((wp / w) * wp, mpf(0)), (w, g))
    return [eps_inf - re, mpf(0) - im]


def drude_alt(a: list[mpf]) -> list[mpf]:
    """Route S: mpmath complex arithmetic of eps_inf - wp^2 / (w^2 + i g w)."""
    w, eps_inf, wp, g = a
    z = eps_inf - wp**2 / mpc(w**2, g * w)
    return [z.real, z.imag]


def drude_scale(a: list[mpf], o: list[mpf]) -> list[mpf]:
    """Norm-wise scale: |eps_inf| + |wp^2 / (w (w + i g))|."""
    w, eps_inf, wp, g = a
    s = abs(eps_inf) + abs(wp**2 / mpc(w**2, g * w))
    return [max(s, abs(mpc(*o)))] * 2


def drude_x(a: list[float]) -> list[float]:
    """Route X: numpy complex128."""
    w, eps_inf, wp, g = a
    z = np.complex128(eps_inf) - np.complex128(wp) ** 2 / (w * (w + 1j * g))
    return [float(z.real), float(z.imag)]


def lorentz_terms(w: mpf, osc: list[list[mpf]]) -> list[mpc]:
    """Return the oscillator terms A / (w0^2 - w^2 - i g w) at full precision."""
    return [s / mpc(w0**2 - w**2, -g * w) for s, w0, g in osc]


def lorentz_m(_ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """Lorentz: eps = eps_inf + sum A / ((w0 - w)(w0 + w) - i (g w))."""
    w, eps_inf = a[0], a[1]
    re, im = eps_inf, mpf(0)
    for s, w0, g in (a[i:i + 3] for i in range(2, len(a), 3)):
        q = ((w0 - w) * (w0 + w), -(g * w))
        if q[0] == 0 and q[1] == 0:
            raise NoValueError
        tr, ti = cdiv((s, mpf(0)), q)
        re, im = re + tr, im + ti
    return [re, im]


def lorentz_naive(_ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """Lorentz with the plain w0 w0 - w w."""
    w, eps_inf = a[0], a[1]
    re, im = eps_inf, mpf(0)
    for s, w0, g in (a[i:i + 3] for i in range(2, len(a), 3)):
        q = (w0 * w0 - w * w, -(g * w))
        if q[0] == 0 and q[1] == 0:
            raise NoValueError
        tr, ti = cdiv((s, mpf(0)), q)
        re, im = re + tr, im + ti
    return [re, im]


def lorentz_alt(a: list[mpf]) -> list[mpf]:
    """Route S: mpmath complex arithmetic."""
    osc = [a[i:i + 3] for i in range(2, len(a), 3)]
    z = a[1] + mpmath.fsum(lorentz_terms(a[0], osc))
    return [z.real, z.imag]


def lorentz_scale(a: list[mpf], o: list[mpf]) -> list[mpf]:
    """Norm-wise scale: |eps_inf| + sum |term|."""
    osc = [a[i:i + 3] for i in range(2, len(a), 3)]
    s = abs(a[1]) + sum(abs(t) for t in lorentz_terms(a[0], osc))
    return [max(s, abs(mpc(*o)))] * 2


def lorentz_x(a: list[float]) -> list[float]:
    """Route X: numpy complex128."""
    v = np.array(a, dtype=np.float64)
    w, t = v[0], v[2:].reshape(-1, 3)
    z = v[1] + np.sum(t[:, 0] / (t[:, 1] ** 2 - w**2 - 1j * t[:, 2] * w))
    return [float(z.real), float(z.imag)]


def dl_m(_ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """Drude-Lorentz (Rakic): 1 - ((f0 (wp / w)) wp) / (w + i g0) + sum (f wp2) / q."""
    w, wp, f0, g0 = a[:4]
    re, im = cdiv(((f0 * (wp / w)) * wp, mpf(0)), (w, g0))
    re, im = 1 - re, mpf(0) - im
    p2 = wp * wp
    for f, wj, g in (a[i:i + 3] for i in range(4, len(a), 3)):
        q = ((wj - w) * (wj + w), -(w * g))
        if q[0] == 0 and q[1] == 0:
            raise NoValueError
        tr, ti = cdiv((f * p2, mpf(0)), q)
        re, im = re + tr, im + ti
    return [re, im]


def dl_alt(a: list[mpf]) -> list[mpf]:
    """Route S: mpmath complex arithmetic of the Rakic form."""
    w, wp, f0, g0 = a[:4]
    z = 1 - f0 * wp**2 / (w * mpc(w, g0))
    z += mpmath.fsum(f * wp**2 / mpc(wj**2 - w**2, -w * g)
                     for f, wj, g in (a[i:i + 3] for i in range(4, len(a), 3)))
    return [z.real, z.imag]


def dl_scale(a: list[mpf], o: list[mpf]) -> list[mpf]:
    """Norm-wise scale: 1 + the moduli of the terms."""
    w, wp, f0, g0 = a[:4]
    s = 1 + abs(f0 * wp**2 / (w * mpc(w, g0)))
    s += sum(abs(f * wp**2 / mpc(wj**2 - w**2, -w * g))
             for f, wj, g in (a[i:i + 3] for i in range(4, len(a), 3)))
    return [max(s, abs(mpc(*o)))] * 2


def dl_x(a: list[float]) -> list[float]:
    """Route X: numpy complex128."""
    v = np.array(a, dtype=np.float64)
    w, wp, f0, g0 = v[:4]
    t = v[4:].reshape(-1, 3)
    z = 1.0 - f0 * wp**2 / (w * (w + 1j * g0))
    z += np.sum(t[:, 0] * wp**2 / (t[:, 1] ** 2 - w**2 - 1j * w * t[:, 2]))
    return [float(z.real), float(z.imag)]


# ---------------------------------------------------------------- Brendel-Bormann


def faddeeva(z: mpc) -> mpc:
    """w(z) = exp(-z^2) erfc(-i z) at the working precision."""
    return mpmath.exp(-z * z) * mpmath.erfc(-1j * z)


def bb_terms(a: list[mpf]) -> tuple[mpc, list[mpc]]:
    """Return the Drude term and the Brendel-Bormann terms by the Faddeeva function."""
    w, wp, f0, g0 = a[:4]
    drude = -f0 * wp**2 / (w * mpc(w, g0))
    out = []
    for f, wj, g, sg in (a[i:i + 4] for i in range(4, len(a), 4)):
        aj = mpmath.sqrt(mpc(w * w, w * g))
        r2 = mpmath.sqrt(2) * sg
        pre = 1j * mpmath.sqrt(mpmath.pi) * f * wp**2 / (2 * mpmath.sqrt(2) * aj * sg)
        out.append(pre * (faddeeva((aj - wj) / r2) + faddeeva((aj + wj) / r2)))
    return drude, out


def bb_m(_ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """Route O (and the mirror reference): the Faddeeva form at the working precision."""
    drude, terms = bb_terms(a)
    z = 1 + drude + mpmath.fsum(terms)
    return [z.real, z.imag]


def bb_alt(a: list[mpf]) -> list[mpf]:
    """Route S: the Gaussian average of Lorentz terms, mpmath.quad over the frequency."""
    w, wp, f0, g0 = a[:4]
    z = 1 - f0 * wp**2 / (w * mpc(w, g0))
    for f, wj, g, sg in (a[i:i + 4] for i in range(4, len(a), 4)):

        def lor(x: mpf, f: mpf = f, wj: mpf = wj, g: mpf = g, sg: mpf = sg) -> mpc:
            gauss = mpmath.exp(-((x - wj) ** 2) / (2 * sg**2))
            return gauss * f * wp**2 / mpc(x * x - w * w, -w * g)

        cut = [wj - 40 * sg, wj - 4 * sg, wj, wj + 4 * sg, wj + 40 * sg]
        pts = sorted({*cut, w, -w})
        val = mpmath.quad(lor, [-mpmath.inf, *pts, mpmath.inf])
        z += val / (mpmath.sqrt(2 * mpmath.pi) * sg)
    return [z.real, z.imag]


def bb_scale(a: list[mpf], o: list[mpf]) -> list[mpf]:
    """Norm-wise scale: 1 + the moduli of the terms."""
    drude, terms = bb_terms(a)
    return [max(1 + abs(drude) + sum(abs(t) for t in terms), abs(mpc(*o)))] * 2


def bb_x(a: list[float]) -> list[float]:
    """Route X: scipy.special.wofz in complex128."""
    v = np.array(a, dtype=np.float64)
    w, wp, f0, g0 = v[:4]
    z = 1.0 - f0 * wp**2 / (w * (w + 1j * g0))
    for f, wj, g, sg in v[4:].reshape(-1, 4):
        aj = np.sqrt(w * w + 1j * w * g)
        r2 = np.sqrt(2.0) * sg
        pre = 1j * np.sqrt(np.pi) * f * wp**2 / (2.0 * np.sqrt(2.0) * aj * sg)
        z += pre * (scipy.special.wofz((aj - wj) / r2) + scipy.special.wofz((aj + wj) / r2))
    return [float(z.real), float(z.imag)]


# ---------------------------------------------------------------- optical conversions


def nk_m(_ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """N + i k = sqrt(eps), the branch by the sign of eps1 (stub doc)."""
    e1, e2 = a
    m = mpmath.hypot(e1, e2)
    if m == 0:
        return [mpf(0), mpf(0)]
    if e1 >= 0:
        n = mpmath.sqrt((m + e1) * mpf(0.5))
        return [n, e2 / (2 * n)]
    k = mpmath.sqrt((m - e1) * mpf(0.5))
    return [e2 / (2 * k), k]


def nk_naive(_ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """Return the plain n = sqrt((|eps| + eps1) / 2), k = sqrt((|eps| - eps1) / 2)."""
    e1, e2 = a
    m = mpmath.hypot(e1, e2)
    return [mpmath.sqrt((m + e1) * mpf(0.5)), mpmath.sqrt((m - e1) * mpf(0.5))]


def nk_alt(a: list[mpf]) -> list[mpf]:
    """Route S: the principal mpmath complex square root."""
    z = mpmath.sqrt(mpc(a[0], a[1]))
    return [z.real, z.imag]


def nk_scale(_a: list[mpf], o: list[mpf]) -> list[mpf]:
    """Norm-wise scale |n + i k|."""
    return [abs(mpc(*o))] * 2


def nk_x(a: list[float]) -> list[float]:
    """Route X: numpy complex128 square root."""
    z = np.sqrt(np.complex128(complex(a[0], a[1])))
    return [float(z.real), float(z.imag)]


def eps_m(_ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """Eps = ((n - k)(n + k), (2 n) k)."""
    n, k = a
    return [(n - k) * (n + k), (2 * n) * k]


def eps_naive(_ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """Return the plain n n - k k."""
    n, k = a
    return [n * n - k * k, (2 * n) * k]


def eps_alt(a: list[mpf]) -> list[mpf]:
    """Route S: mpmath complex square."""
    z = mpc(a[0], a[1]) ** 2
    return [z.real, z.imag]


def eps_scale(a: list[mpf], o: list[mpf]) -> list[mpf]:
    """Scale: n^2 + k^2 for both parts."""
    return [max(a[0] ** 2 + a[1] ** 2, abs(mpc(*o)))] * 2


def eps_x(a: list[float]) -> list[float]:
    """Route X: numpy complex128 square."""
    z = np.complex128(complex(a[0], a[1])) ** 2
    return [float(z.real), float(z.imag)]


def absorption_m(ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """Alpha = ((4 pi) k) / lambda, 4 pi as T::from_f64(4) * T::PI."""
    k, lam = a
    return [((4 * ctx.pi()) * k) / lam]


def absorption_alt(a: list[mpf]) -> list[mpf]:
    """Route S: k / (lambda / (4 pi))."""
    return [a[0] / (a[1] / (4 * mpmath.pi))]


def absorption_x(a: list[float]) -> list[float]:
    """Route X: numpy float64."""
    return [float(4.0 * np.pi * np.float64(a[0]) / np.float64(a[1]))]


def energy_m(ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """E = HC / lambda with HC = h c / e in eV um rounded to the type."""
    hc = mpf(HC_EV_UM.numerator) / HC_EV_UM.denominator
    if ctx.ty != "exact":
        hc = ctx.const(float(HC_EV_UM))
    return [hc / a[0]]


def energy_alt(a: list[mpf]) -> list[mpf]:
    """Route S: exact Fraction h c / (e lambda), then mpf."""
    v = HC_EV_UM / Fraction(float(a[0]))
    return [mpf(v.numerator) / v.denominator]


def energy_x(a: list[float]) -> list[float]:
    """Route X: scipy.constants h c / e, lambda in um."""
    return [scipy.constants.h * scipy.constants.c / scipy.constants.e / (a[0] * 1e-6)]


def scale_abs(_a: list[mpf], o: list[mpf]) -> list[mpf]:
    """Scale |o| per output."""
    return [abs(v) for v in o]


# ---------------------------------------------------------------- derived quantities

K_GVD = Fraction(10**9) / (C_UM_PS * C_UM_PS)  # times 1 / (2 pi): see gvd_m
K_D = Fraction(10**6) / C_UM_PS


def k_gvd_mp() -> mpf:
    """1e9 / (2 pi c^2) with c in um/ps, at the working precision."""
    return mpf(K_GVD.numerator) / K_GVD.denominator / (2 * mpmath.pi)


def group_index_m(_ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """n_g = fma(-lambda, dn, n)."""
    lam, n, dn = a
    return [fma(-lam, dn, n)]


def group_index_alt(a: list[mpf]) -> list[mpf]:
    """Route S: n (1 - lambda dn / n)."""
    lam, n, dn = a
    return [n * (1 - lam * dn / n)]


def group_index_x(a: list[float]) -> list[float]:
    """Route X: numpy float64."""
    lam, n, dn = (np.float64(v) for v in a)
    return [float(n - lam * dn)]


def gvd_m(ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """beta2 = (((lambda lambda) lambda) d2n) K_GVD."""
    lam, d2 = a
    k = k_gvd_mp() if ctx.ty == "exact" else ctx.const(float(k_gvd_mp()))
    return [(((lam * lam) * lam) * d2) * k]


def gvd_alt(a: list[mpf]) -> list[mpf]:
    """Route S: lambda^3 d2n / (2 pi c^2) with c in um/ps, times 1e9."""
    lam, d2 = a
    c = mpf(C_UM_PS.numerator) / C_UM_PS.denominator
    return [lam**3 * d2 / (2 * mpmath.pi * c * c) * 10**9]


def gvd_x(a: list[float]) -> list[float]:
    """Route X: scipy.constants.c in um/ps."""
    c = scipy.constants.c * 1e-6
    return [a[0] ** 3 * a[1] / (2 * np.pi * c * c) * 1e9]


def dparam_m(ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """D = -((lambda d2n) K_D)."""
    lam, d2 = a
    k = mpf(K_D.numerator) / K_D.denominator
    if ctx.ty != "exact":
        k = ctx.const(float(K_D))
    return [-((lam * d2) * k)]


def dparam_alt(a: list[mpf]) -> list[mpf]:
    """Route S: -(lambda / c) d2n times 1e6."""
    c = mpf(C_UM_PS.numerator) / C_UM_PS.denominator
    return [-(a[0] / c) * a[1] * 10**6]


def dparam_x(a: list[float]) -> list[float]:
    """Route X: scipy.constants.c in um/ps."""
    return [-(a[0] / (scipy.constants.c * 1e-6)) * a[1] * 1e6]


def abbe_m(_ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """V = (n_d - 1) / (n_f - n_c)."""
    nd, nf, nc = a
    d = nf - nc
    if d == 0:
        raise NoValueError
    return [(nd - 1) / d]


def abbe_alt(a: list[mpf]) -> list[mpf]:
    """Route S: 1 / ((n_f - n_c) / (n_d - 1)) where n_d is not 1."""
    nd, nf, nc = a
    if nd == 1:
        return [mpf(0)]
    return [1 / ((nf - nc) / (nd - 1))]


def abbe_x(a: list[float]) -> list[float]:
    """Route X: numpy float64."""
    nd, nf, nc = (np.float64(v) for v in a)
    return [float((nd - 1.0) / (nf - nc))]


def abbe_scale(a: list[mpf], o: list[mpf]) -> list[mpf]:
    """Scale: |V| (1 + the condition of the two differences)."""
    nd, nf, nc = a
    c1 = abs(nd) / abs(nd - 1) if nd != 1 else mpf(1)
    c2 = (abs(nf) + abs(nc)) / abs(nf - nc)
    return [abs(o[0]) * (c1 + c2)]


# ---------------------------------------------------------------- tabulated n, k


def table_rows(a: list[mpf]) -> list[list[mpf]]:
    """Return the [lambda, n, k] rows of a tabulated row."""
    return [a[i:i + 3] for i in range(1, len(a), 3)]


def table_validate(a: list[float]) -> None:
    """Raise InvalidError for the table rules (count, order) and the range of lambda."""
    rows = table_rows([mpf(v) for v in a])
    table, lam_name = "table", "lambda"
    if len(rows) < 2:
        raise InvalidError(table)
    if any(rows[i + 1][0] <= rows[i][0] for i in range(len(rows) - 1)):
        raise InvalidError(table)
    lam = mpf(a[0])
    if not rows[0][0] <= lam <= rows[-1][0]:
        raise InvalidError(lam_name)


def interp_m(_ctx: Ctx, a: list[mpf]) -> list[mpf]:
    """Linear interpolation: the node itself, or n_i + t (n_j - n_i) by fma."""
    lam = a[0]
    rows = table_rows(a)
    last = rows[-1]
    if lam == last[0]:
        return [last[1], last[2]]
    for lo, hi in pairwise(rows):
        if lo[0] <= lam < hi[0]:
            t = (lam - lo[0]) / (hi[0] - lo[0])
            return [fma(hi[1] - lo[1], t, lo[1]), fma(hi[2] - lo[2], t, lo[2])]
    raise NoValueError


def interp_alt(a: list[mpf]) -> list[mpf]:
    """Route S: the weights of both nodes, (1 - t) y_i + t y_j."""
    lam = a[0]
    rows = table_rows(a)
    for lo, hi in pairwise(rows):
        if lo[0] <= lam <= hi[0]:
            t = (lam - lo[0]) / (hi[0] - lo[0])
            return [(1 - t) * lo[1] + t * hi[1], (1 - t) * lo[2] + t * hi[2]]
    raise NoValueError


def interp_scale(a: list[mpf], o: list[mpf]) -> list[mpf]:
    """Scale: the larger node value of each output."""
    rows = table_rows(a)
    return [max(abs(r[j]) for r in rows) + abs(o[j - 1]) for j in (1, 2)]


def interp_x(a: list[float]) -> list[float]:
    """Route X: numpy.interp."""
    v = np.array(a[1:], dtype=np.float64).reshape(-1, 3)
    return [float(np.interp(a[0], v[:, 0], v[:, 1])), float(np.interp(a[0], v[:, 0], v[:, 2]))]


FUNCS: dict[str, Func] = {
    "sellmeier": Func(SIG_F1, sellmeier_m, sellmeier_alt, sellmeier_scale, sellmeier_x,
                      naive=sellmeier_naive),
    "sellmeier2": Func(SIG_F2, sellmeier2_m, sellmeier2_alt, sellmeier2_scale, sellmeier2_x),
    "sellmeier_derivatives": Func(SIG_F1, derivatives_m, derivatives_alt, derivatives_scale,
                                  derivatives_x, outputs=3, alt_tol=1e-30),
    "cauchy": Func(Sig([("lambda", P), ("a", F)], ("terms", [F, F])), cauchy_m, cauchy_alt,
                   cauchy_scale, cauchy_x),
    "conrady": Func(Sig([("lambda", P), ("a", F), ("b", F), ("c", F)]), conrady_m,
                    conrady_alt, conrady_scale, conrady_x),
    "polynomial": Func(Sig([("lambda", P), ("a", F)], ("terms", [F, F])), polynomial_m,
                       polynomial_alt, polynomial_scale, polynomial_x),
    "formula4": Func(Sig([("lambda", P)], ("c", [F, F, F, N, F, F, F, N, F, F, F, F, F, F, F,
                                                 F, F])),
                     formula4_m, formula4_alt, formula4_scale, formula4_x),
    "gas": Func(Sig([("lambda", P), ("a", F)], ("terms", [F, F])), gas_m, gas_alt, gas_scale,
                gas_x),
    "retro": Func(Sig([("lambda", P)], ("c", [F, F, F, F])), retro_m, retro_alt, retro_scale,
                  retro_x),
    "exotic": Func(Sig([("lambda", P)], ("c", [F, F, F, F, F, F])), exotic_m, exotic_alt,
                   exotic_scale, exotic_x),
    "drude": Func(Sig([("omega", P), ("eps_inf", F), ("omega_p", N), ("gamma", N)]), drude_m,
                  drude_alt, drude_scale, drude_x, outputs=2),
    "lorentz": Func(Sig([("omega", P), ("eps_inf", F)], ("oscillators", [F, N, N])),
                    lorentz_m, lorentz_alt, lorentz_scale, lorentz_x, naive=lorentz_naive,
                    outputs=2),
    "drude_lorentz": Func(Sig([("omega", P), ("omega_p", N), ("f0", N), ("gamma0", N)],
                              ("oscillators", [F, N, N])),
                          dl_m, dl_alt, dl_scale, dl_x, outputs=2),
    "brendel_bormann": Func(Sig([("omega", P), ("omega_p", N), ("f0", N), ("gamma0", N)],
                                ("oscillators", [F, N, N, P])),
                            bb_m, bb_alt, bb_scale, bb_x, outputs=2,
                            k_floor={"f64": 2**20, "f32": 2**8}, alt_dps=30, alt_tol=1e-20),
    "nk_from_permittivity": Func(Sig([("eps", F), ("eps", N)]), nk_m, nk_alt, nk_scale, nk_x,
                                 naive=nk_naive, outputs=2),
    "permittivity_from_nk": Func(Sig([("n", N), ("k", N)]), eps_m, eps_alt, eps_scale, eps_x,
                                 naive=eps_naive, outputs=2),
    "absorption_coefficient": Func(Sig([("k", N), ("lambda", P)]), absorption_m,
                                   absorption_alt, scale_abs, absorption_x),
    "photon_energy_ev": Func(Sig([("lambda_um", P)]), energy_m, energy_alt, scale_abs,
                             energy_x),
    "wavelength_um": Func(Sig([("energy_ev", P)]), energy_m, energy_alt, scale_abs, energy_x),
    "group_index": Func(Sig([("lambda", P), ("n", P), ("dn_dlambda", F)]), group_index_m,
                        group_index_alt, scale_abs, group_index_x),
    "group_velocity_dispersion": Func(Sig([("lambda", P), ("d2n_dlambda2", F)]), gvd_m,
                                      gvd_alt, scale_abs, gvd_x),
    "dispersion_parameter": Func(Sig([("lambda", P), ("d2n_dlambda2", F)]), dparam_m,
                                 dparam_alt, scale_abs, dparam_x),
    "abbe_number": Func(Sig([("n_d", P), ("n_f", P), ("n_c", P)]), abbe_m, abbe_alt,
                        abbe_scale, abbe_x),
    "interpolate_nk": Func(Sig([("lambda", P)], ("table", [P, N, N])), interp_m, interp_alt,
                           interp_scale, interp_x, outputs=2),
}


def herzberger_func() -> Func:
    """Return the entry of herzberger (route S and the scale use the exact 0.028)."""
    exact = Ctx("exact")
    return Func(Sig([("lambda", P)], ("c", [F] * 6)), herzberger_m,
                lambda a: herzberger_alt(a, exact.const(0.028)),
                lambda a, o: herzberger_scale(a, o, exact.const(0.028)), herzberger_x)


FUNCS["herzberger"] = herzberger_func()


def evaluate_formula(formula: int, coeffs: Sequence[mpf]) -> tuple[str, list[mpf]]:
    """Map a refractiveindex.info formula and its C1..C17 to a function and its arguments.

    The coefficient list is padded with zeros to 17; for the formulas with pairs, a pair
    whose first coefficient is 0 is left out (design point G7).
    """
    c = [*coeffs, *([mpf(0)] * (17 - len(coeffs)))]
    pair_formulas = {1: "sellmeier", 2: "sellmeier2", 3: "polynomial", 5: "cauchy", 6: "gas"}
    if formula in pair_formulas:
        rest = [v for i in range(1, 17, 2) if c[i] != 0 for v in (c[i], c[i + 1])]
        return pair_formulas[formula], [c[0], *rest]
    sizes = {4: ("formula4", 17), 7: ("herzberger", 6), 8: ("retro", 4), 9: ("exotic", 6)}
    name, size = sizes[formula]
    return name, c[:size]
