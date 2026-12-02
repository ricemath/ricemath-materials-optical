"""Generate tests/data/polynomial_derivatives.tsv and _f32.tsv (formula 3 and 4 derivatives).

Route O: the forms of the stub doc at 200 bits. Route S: mpmath.diff of the base model at 100
digits. Route X: numpy float64, quotient rule. The column layout is that of values.tsv.
Run: python -I tools/oracle/gen_polynomial_derivatives.py --date YYYY-MM-DD
"""

from __future__ import annotations

import argparse
import math
import pathlib
import platform
import sys

import mpmath
import numpy as np
import scipy
from mpmath import mpf

OUT = pathlib.Path(__file__).resolve().parent.parent.parent / "tests" / "data"
COLUMNS = "function\targs\terror\to\tscale\tk\tx\tmono\tgroup"
PREC = 200
S_TOL = 1e-30
X_TOL = 1e-9
NAN, INF = math.nan, math.inf
TYPES = {
    "f64": (53, 2.0**-52, 2.0**-1022, 1.7976931348623157e308),
    "f32": (24, 2.0**-23, 2.0**-126, float(np.finfo(np.float32).max)),
}
POLY = "polynomial_derivatives"
GEN4 = "formula4_derivatives"


class NoValueError(Exception):
    """The function has no value for the arguments."""


class InvalidError(Exception):
    """An argument breaks an input rule; the text is its name."""


def to_type(v: float, ty: str) -> float:
    """Round v to the type."""
    if ty == "f32" and math.isfinite(v):
        with np.errstate(over="ignore"):
            return float(np.float32(v))
    return float(v)


def fma(a: mpf, b: mpf, c: mpf) -> mpf:
    """Return a * b + c with one rounding at the working precision."""
    with mpmath.workprec(800):
        r = a * b + c
    return +r


def power_terms(lam: mpf, k: mpf, e: mpf) -> tuple[list[mpf], list[mpf]]:
    """Return (values, moduli) of k lam^e for s, s', s'' (zero coefficient: all zero)."""
    if k == 0:
        return [mpf(0)] * 3, [mpf(0)] * 3
    v = [
        k * lam**e,
        k * e * lam ** (e - 1) if e else mpf(0),
        k * e * (e - 1) * lam ** (e - 2) if e not in (0, 1) else mpf(0),
    ]
    return v, [abs(x) for x in v]


def pole_terms(lam: mpf, c: list[mpf]) -> tuple[list[mpf], list[mpf]]:
    """Return (values, moduli) of k lam^e / (lam^2 - r^f); the moduli carry the condition."""
    k, e, r, f = c
    if k == 0:
        return [mpf(0)] * 3, [mpf(0)] * 3
    rf = r**f
    d = fma(lam, lam, -rf)
    if d == 0:
        msg = "pole"
        raise NoValueError(msg)
    t = k * lam**e / d
    u = e / lam - 2 * lam / d
    q = u * u - e / (lam * lam) - 2 / d + 4 * (lam * lam) / (d * d)
    cond = (lam * lam + abs(rf)) / abs(d)
    mods = [abs(t) * cond, abs(t * u) * cond, abs(t * q) * cond]
    return [t, t * u, t * q], mods


def terms_of(kind: str, a: list[mpf]) -> tuple[list[mpf], list[mpf]]:
    """Return the sums s, s', s'' and the sums of moduli of the model."""
    lam = a[0]
    vals, mods = [mpf(0)] * 3, [mpf(0)] * 3
    vals[0], mods[0] = a[1], abs(a[1])
    if kind == POLY:
        parts = [power_terms(lam, a[i], a[i + 1]) for i in range(2, len(a), 2)]
    else:
        parts = [pole_terms(lam, a[2:6]), pole_terms(lam, a[6:10])]
        parts += [power_terms(lam, a[i], a[i + 1]) for i in (10, 12, 14, 16)]
    for v, m in parts:
        vals = [x + y for x, y in zip(vals, v, strict=True)]
        mods = [x + y for x, y in zip(mods, m, strict=True)]
    return vals, mods


def method(kind: str, a: list[mpf]) -> tuple[list[mpf], list[mpf]]:
    """Return ([n, dn, d2n], scale) in the working precision; NoValueError without value."""
    vals, mods = terms_of(kind, a)
    s, s1, s2 = vals
    if s <= 0:
        msg = "n^2 <= 0"
        raise NoValueError(msg)
    n = mpmath.sqrt(s)
    dn = s1 / (2 * n)
    d2n = (s2 - 2 * dn * dn) / (2 * n)
    scale = [mpmath.sqrt(mods[0]), mods[1] / (2 * n), (mods[2] + 2 * dn * dn) / (2 * n)]
    return [n, dn, d2n], scale


def base_square(kind: str, a: list[mpf]) -> mpf:
    """Return n^2 of the base model as a plain function of a[0] (route S)."""
    lam = a[0]
    if kind == POLY:
        return a[1] + sum(a[i] * lam ** a[i + 1] for i in range(2, len(a), 2) if a[i] != 0)
    s = a[1]
    for k, e, r, f in (a[2:6], a[6:10]):
        if k != 0:
            s += k * lam**e / (lam * lam - r**f)
    return s + sum(a[i] * lam ** a[i + 1] for i in (10, 12, 14, 16) if a[i] != 0)


def route_s(kind: str, a: list[mpf]) -> list[mpf]:
    """Return [n, dn, d2n] as mpmath.diff of the base model at 100 digits."""

    def n_of(x: mpf) -> mpf:
        return mpmath.sqrt(base_square(kind, [x, *a[1:]]))

    with mpmath.workdps(100):
        lam = +a[0]
        return [n_of(lam), mpmath.diff(n_of, lam, 1), mpmath.diff(n_of, lam, 2)]


def plain(kind: str, a: list[float]) -> list[float] | None:
    """Return [n, dn, d2n] in numpy float64 with the quotient rule (route X)."""
    lam = np.float64(a[0])
    s = np.array([a[1], 0.0, 0.0])
    tail = a[2:] if kind == POLY else a[10:]
    for k, e in zip(tail[::2], tail[1::2], strict=True):
        if k == 0:
            continue
        s += k * np.array([lam**e, e * lam ** (e - 1), e * (e - 1) * lam ** (e - 2)])
    if kind == GEN4:
        for k, e, r, f in (a[2:6], a[6:10]):
            if k != 0:
                nn = np.array([lam**e, e * lam ** (e - 1), e * (e - 1) * lam ** (e - 2)]) * k
                d = lam * lam - r**f
                s += np.array(
                    [
                        nn[0] / d,
                        (nn[1] * d - nn[0] * 2 * lam) / d**2,
                        nn[2] / d
                        - 4 * nn[1] * lam / d**2
                        - 2 * nn[0] / d**2
                        + 8 * nn[0] * lam**2 / d**3,
                    ]
                )
    if s[0] <= 0:
        return None
    n = np.sqrt(s[0])
    dn = s[1] / (2 * n)
    return [float(n), float(dn), float((s[2] - 2 * dn * dn) / (2 * n))]


def validate(kind: str, a: list[float]) -> None:
    """Raise InvalidError with the name of the first argument that breaks its rule."""
    if not (math.isfinite(a[0]) and a[0] > 0):
        name = "lambda"
        raise InvalidError(name)
    if kind == POLY:
        names = ["a", *["terms"] * (len(a) - 2)]
        bad = [not math.isfinite(v) for v in a[1:]]
    else:
        names = ["c"] * 17
        bad = [not math.isfinite(v) or (i in (3, 7) and v < 0) for i, v in enumerate(a[1:])]
    for nm, b in zip(names, bad, strict=True):
        if b:
            raise InvalidError(nm)


class Rows:
    """The rows of one float file."""

    def __init__(self, ty: str) -> None:
        """Start an empty file for the type."""
        self.ty = ty
        self.items: list[tuple[str, str, list[float], list[float], float, list[float] | None]] = []
        self.errors: list[tuple[int, str]] = []
        self.worst: dict[str, float] = {}

    def add(self, kind: str, values: list[float]) -> None:
        """Add the row of one argument list; the row is an error row where the rules say so."""
        a = [to_type(v, self.ty) for v in values]
        text = ",".join(repr(v) for v in a)
        try:
            validate(kind, a)
        except InvalidError as e:
            self.errors.append(
                (len(self.items), f"{kind}\t{text}\tInvalidInput:{e}\t-\t-\t-\t-\t-\t-")
            )
            self.items.append((kind, text, [], [], 0.0, None))
            return
        bits, eps, tiny, big = TYPES[self.ty]
        mp_a = [mpf(v) for v in a]
        try:
            with mpmath.workprec(PREC):
                o, sc = method(kind, mp_a)
        except NoValueError:
            o = None
        if o is None or any(abs(v) > big for v in o):
            self.errors.append((len(self.items), f"{kind}\t{text}\tNoValue\t-\t-\t-\t-\t-\t-"))
            self.items.append((kind, text, [], [], 0.0, None))
            return
        self.check_s(kind, mp_a, o, sc, text)
        try:
            with mpmath.workprec(bits):
                m, _ = method(kind, [+v for v in mp_a])
        except NoValueError:
            msg = f"the mirror has no value: {kind}({text})"
            raise SystemExit(msg) from None
        err = max(
            float(abs(mi - oi) / (eps * si + tiny)) for mi, oi, si in zip(m, o, sc, strict=True)
        )
        self.worst[kind] = max(self.worst.get(kind, 0.0), err)
        with np.errstate(all="ignore"):
            x = plain(kind, a)
        keep = x is not None and all(
            math.isfinite(xi) and abs(xi - float(oi)) <= X_TOL * float(si)
            for xi, oi, si in zip(x, o, sc, strict=True)
        )
        self.items.append(
            (kind, text, [float(v) for v in o], [float(v) for v in sc], err, x if keep else None)
        )

    @staticmethod
    def check_s(kind: str, a: list[mpf], o: list[mpf], sc: list[mpf], text: str) -> None:
        """Stop when route S differs from route O by more than the limit."""
        s = route_s(kind, a)
        for oi, si, ci in zip(o, s, sc, strict=True):
            if abs(si - oi) > S_TOL * ci:
                msg = f"route S differs: {kind}({text}): {oi} {si}"
                raise SystemExit(msg)

    def k_of(self, kind: str) -> int:
        """Return the power of two at least 4 times the worst mirror error, at least 16."""
        k = 16
        while k < 4 * self.worst.get(kind, 0.0):
            k *= 2
        return k

    def lines(self) -> tuple[list[str], dict[str, int]]:
        """Return the data rows and k by function."""
        ks = {POLY: self.k_of(POLY), GEN4: self.k_of(GEN4)}
        errs = dict(self.errors)
        out = []
        for i, (kind, text, o, sc, _, x) in enumerate(self.items):
            if i in errs:
                out.append(errs[i])
                continue
            xs = ",".join(repr(v) for v in x) if x else "-"
            out.append(
                "\t".join(
                    [
                        kind,
                        text,
                        "-",
                        ",".join(repr(v) for v in o),
                        ",".join(repr(v) for v in sc),
                        str(ks[kind]),
                        xs,
                        "-",
                        "-",
                    ]
                )
            )
        return out, ks


def poly_rows(f: Rows) -> None:
    """Rows of polynomial_derivatives."""
    terms = [0.0113, -2.0, 0.00041, -4.0, -0.0021, 2.0]
    for lam in (0.4, 0.55, 0.8, 1.0, 1.55, 2.5, 4.0):
        f.add(POLY, [lam, 2.2, *terms])
    f.add(POLY, [1.3, 1.1, 0.7, 0.5, 0.2, 1.0, 0.1, 0.0])  # e = 0 and e = 1 terms
    f.add(POLY, [1.3, 1.1, 0.0, 3.0, 0.7, 2.5])  # a zero coefficient skips its term
    f.add(POLY, [0.9, 1.5, 0.3, 1.5, -0.1, -0.75])  # fractional exponents
    f.add(POLY, [2.0, 3.0])  # no terms
    f.add(POLY, [1e-12, 1.0, 1.0, -1.0])  # large derivatives
    f.add(POLY, [1e3, 1.0, 1e-6, 1.0, 1e-9, 2.0])
    f.add(POLY, [1.0, -1.0, 0.5, 1.0])  # n^2 < 0
    f.add(POLY, [1.0, 0.0])  # n^2 = 0
    f.add(POLY, [2.0, 1.0, 1.0, 1e30])  # n^2 overflows in f32
    f.add(POLY, [1e-20, 1.0, 1.0, -1.0])  # derivative overflows in f32
    f.add(POLY, [1.0, 2.0, 0.5, 1.0, 2.0, 3.0])  # near-exact values
    for bad in (NAN, INF, 0.0, -1.0):
        f.add(POLY, [bad, 2.0, *terms])
    for pos in (1, 2, 3):
        for bad in (NAN, INF):
            row = [1.0, 2.0, *terms]
            row[pos] = bad
            f.add(POLY, row)


def c4(**kw: float) -> list[float]:
    """Return the 17 coefficients of formula 4 with the named ones set (c1, c2, ...)."""
    c = [0.0] * 17
    for name, v in kw.items():
        c[int(name[1:]) - 1] = v
    return c


def gen4_rows(f: Rows) -> None:
    """Rows of formula4_derivatives."""
    both = c4(
        c1=2.1,
        c2=0.4,
        c3=1.0,
        c4=0.3,
        c5=1.0,
        c6=0.2,
        c7=0.5,
        c8=1.5,
        c9=2.0,
        c10=0.01,
        c11=2.0,
        c12=-0.002,
        c13=-2.0,
        c14=0.0003,
        c15=1.5,
        c16=0.001,
        c17=3.0,
    )
    for lam in (0.5, 0.8, 1.0, 1.4, 2.0, 3.5):
        f.add(GEN4, [lam, *both])
    one = c4(c1=2.0, c2=0.5, c3=2.0, c4=1.0, c5=1.0)
    for lam in (0.4, 1.5, 6.0):
        f.add(GEN4, [lam, *one])
    near = c4(c1=2.0, c2=0.5, c3=0.0, c4=1.0, c5=1.0)
    f.add(GEN4, [1.0 + 2.0**-20, *near])  # a pole 2^-20 away (first term)
    f.add(GEN4, [1.0 - 2.0**-20, *near])
    second = c4(c1=2.0, c6=0.5, c7=1.0, c8=2.0, c9=2.0)
    f.add(GEN4, [2.0 + 2.0**-20, *second])  # a pole 2^-20 away (second term)
    f.add(GEN4, [1.2, *c4(c1=2.5)])  # only C1
    f.add(GEN4, [1.2, *c4(c1=2.5, c2=0.0, c3=1.0, c4=1.2, c5=1.0)])  # zero coefficient at a pole
    f.add(GEN4, [1.2, *c4(c1=2.5, c10=0.0, c11=1e30, c12=0.3, c13=2.0)])  # zero skips a power
    f.add(GEN4, [1.2, *c4(c1=-1.0, c2=0.5, c3=1.0, c4=0.2, c5=1.0)])  # n^2 < 0
    f.add(GEN4, [1.2, *c4(c1=0.0)])  # n^2 = 0
    f.add(GEN4, [2.0, *c4(c1=2.0, c2=1.0, c3=1.0, c4=2.0, c5=2.0)])  # a pole
    f.add(GEN4, [2.0, *c4(c1=2.0, c6=1.0, c7=1.0, c8=2.0, c9=2.0)])  # a pole, second term
    f.add(GEN4, [1e-20, *c4(c1=1.0, c10=1.0, c11=-1.0)])  # derivative overflows in f32
    for bad in (NAN, INF, 0.0, -1.0):
        f.add(GEN4, [bad, *both])
    for pos in (1, 2, 4, 5, 8, 17):
        for bad in (NAN, INF):
            row = [1.0, *both]
            row[pos] = bad
            f.add(GEN4, row)
    for pos in (4, 8):
        row = [1.0, *both]
        row[pos] = -1.0
        f.add(GEN4, row)


def header(ty: str, date: str, ks: dict[str, int]) -> list[str]:
    """Return the header lines of a file."""
    bits = TYPES[ty][0]
    eps = "2^-52" if bits == 53 else "2^-23"
    versions = (
        f"python {platform.python_version()}; mpmath {mpmath.__version__}; "
        f"numpy {np.__version__}; scipy {scipy.__version__}"
    )
    return [
        f"# generator: tools/oracle/gen_polynomial_derivatives.py 1.0; date {date}; {versions}",
        (
            f"# type: {'float64' if bits == 53 else 'float32'}; args: exact values of the type, "
            "comma-separated, in the order of the signature (slices flat)"
        ),
        "# outputs: o, scale and x are comma lists n, dn, d2n",
        (
            "# route O: the forms of the module doc at 200 bits, rounded to f64; route S: "
            f"mpmath.diff of the base model at 100 digits agrees within {S_TOL:g} of the scale"
        ),
        (
            f"# bound per output: |y - o| <= k * (eps * scale + tiny); eps = {eps}; tiny = the "
            "smallest normal value of the type; scale = the sum of the moduli of the terms "
            "(a pole term times the condition of its denominator)"
        ),
        (
            "# k: the smallest power of two at least 4 times the largest error of the method run at "
            "the precision of the type (mpmath rounds each operation), at least 16"
        ),
        "# route X: x = numpy float64, quotient rule, kept where within 1e-9 * scale of o",
        "# route P: in tests/polynomial_derivatives.rs (n bits equal the base; central difference)",
        "# error: NoValue or InvalidInput:<argument name>",
        "# k by function: " + ", ".join(f"{k} {v}" for k, v in ks.items()),
    ]


def main() -> int:
    """Write both data files."""
    p = argparse.ArgumentParser()
    p.add_argument("--date", required=True)
    date = p.parse_args().date
    OUT.mkdir(parents=True, exist_ok=True)
    for ty, name in (
        ("f64", "polynomial_derivatives.tsv"),
        ("f32", "polynomial_derivatives_f32.tsv"),
    ):
        f = Rows(ty)
        poly_rows(f)
        gen4_rows(f)
        rows, ks = f.lines()
        text = "\n".join([*header(ty, date, ks), COLUMNS, *rows]) + "\n"
        (OUT / name).write_text(text, encoding="utf-8")
        print(f"{name}: {len(rows)} rows")
    return 0


if __name__ == "__main__":
    sys.exit(main())
