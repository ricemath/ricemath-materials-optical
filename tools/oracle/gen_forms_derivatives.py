"""Generate formula 6, 8, 9 derivative fixtures with O, S, X and float mirrors."""
from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import sys
from functools import partial

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fo = importlib.import_module("formulas")
gen = importlib.import_module("gen_fixtures")
mp = fo.mpmath


def method(name: str, ctx: fo.Ctx, a: list) -> list:
    """Compute closed forms at 200 bits or mirror Rust operations at type precision."""
    n = fo.FUNCS[name].method(ctx, a)[0]
    lam = a[0]
    if name == "gas":
        u = 1 / (lam * lam)
        up, upp = -2 * u / lam, 6 * (u / lam) / lam
        dn, d2n = mp.mpf(0), mp.mpf(0)
        for b, c in fo.pairs(a, 2):
            if b == 0:
                continue
            d = c - u
            q = (b / d) / d
            dn = dn + q * up
            d2n = d2n + q * (upp + 2 * up * (up / d))
        return [n, dn, d2n]
    if name == "retro":
        _, c1, c2, c3, c4 = a
        l2 = lam * lam
        d = fo.fma(lam, lam, -c3)
        r = (c1 + (c2 * l2) / d) + c4 * l2
        q = (c2 / d) * (c3 / d)
        rp = -2 * q * lam + 2 * c4 * lam
        rpp = q * (8 * (l2 / d) - 2) + 2 * c4
        sp = 3 * (rp / (1-r)) / (1-r)
        spp = (3 / (1-r)) * ((rpp + 2 * rp * (rp / (1-r))) / (1-r))
    else:
        _, _, c2, c3, c4, c5, c6 = a
        d = fo.fma(lam, lam, -c3)
        e = lam - c5
        g = e * e + c6
        q, t = (c2 / d) / d, (c4 / g) / g
        sp = -2 * q * lam + t * (c6 - e * e)
        spp = q * (8 * ((lam * lam) / d) - 2) + 2 * t * (e / g) * (e * e - 3 * c6)
    dn = sp / (2*n)
    return [n, dn, (spp - 2*dn*dn) / (2*n)]


def alternate(name: str, a: list) -> list:
    """Route S differentiates the independent base expression at 100 digits."""
    def base(lam: mp.mpf) -> mp.mpf:
        return fo.FUNCS[name].alt([lam, *a[1:]])[0]
    return [base(a[0]), mp.diff(base, a[0]), mp.diff(base, a[0], 2)]


def scale(name: str, a: list, o: list) -> list:
    """Propagate base conditioning; retain scale even at derivative cancellation."""
    ns = fo.FUNCS[name].scale(a, o[:1])[0]
    lam = a[0]
    if name == "gas":
        u, first, second = 1/lam**2, mp.mpf(0), mp.mpf(0)
        for b, c in fo.pairs(a, 2):
            d = abs(c-u)
            first += abs(b)/d**2 * (2*u/lam) * (1+4*u/d)
            second += abs(b)/d**2 * (6*u/lam**2+8*u**2/lam**2/d) * (1+6*u/d)
        return [ns, first, second]
    # Propagate moduli through n=sqrt(s), including rational denominator conditioning.
    if name == "retro":
        _, c1, c2, c3, c4 = a
        d = lam**2-c3
        r = c1+c2*lam**2/d+c4*lam**2
        q = abs(c2*c3/d**2)
        h = abs(1-r)
        p = 2*q*lam+2*abs(c4)*lam
        pp = q*(8*lam**2/abs(d)+2)+2*abs(c4)
        sp, spp = 3*p/h**2, 3*(pp+2*p*p/h)/h**2
        condition = 1+6*lam**2/abs(d)+6*ns/o[0]
    else:
        _, _, c2, c3, c4, c5, c6 = a
        d, e = lam**2-c3, lam-c5
        g = e*e+c6
        q, t = abs(c2/d**2), abs(c4/g**2)
        sp = 2*q*lam+t*(abs(c6)+e*e)
        spp = q*(8*lam**2/abs(d)+2)+2*t*abs(e/g)*(e*e+3*abs(c6))
        condition = 1+6*lam**2/abs(d)+6*(e*e+abs(c6))/abs(g)+6*ns/o[0]
    first = sp/(2*o[0])
    second = (spp+2*first**2)/(2*o[0])
    return [ns, first*condition, second*condition]


def route_x(name: str, a: list[float]) -> list[float]:
    """Independent numpy float64 rational derivatives in plain powers."""
    v = np.array(a, dtype=np.float64)
    lam = v[0]
    n = fo.FUNCS[name].x(a)[0]
    if name == "gas":
        t = v[2:].reshape(-1, 2)
        b, c = t[:, 0], t[:, 1]
        return [n, float(np.sum(-2*b*lam/(c*lam**2-1)**2)),
                float(np.sum(2*b*(3*c*lam**2+1)/(c*lam**2-1)**3))]
    if name == "retro":
        _, c1, c2, c3, c4 = v
        r = c1+c2*lam**2/(lam**2-c3)+c4*lam**2
        rp = -2*c2*c3*lam/(lam**2-c3)**2+2*c4*lam
        rpp = 2*c2*c3*(3*lam**2+c3)/(lam**2-c3)**3+2*c4
        sp = 3*rp/(1-r)**2
        spp = 3*rpp/(1-r)**2+6*rp**2/(1-r)**3
    else:
        _, _, b, c, h, j, k = v
        e = lam-j
        sp = -2*b*lam/(lam**2-c)**2+h*(k-e**2)/(e**2+k)**2
        spp = 2*b*(3*lam**2+c)/(lam**2-c)**3+2*h*e*(e**2-3*k)/(e**2+k)**3
    return [n, float(sp/(2*n)), float(spp/(2*n)-sp**2/(4*n**3))]


def main() -> None:
    """Write only the two new data files; reuse fixture validation and tolerance rules."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    rests = {"gas": [0.1, 0.01, 100.0], "retro": [0.1, 0.01, 0.01, 0.0001],
             "exotic": [2.25, 0.001, 0.01, 0.002, 0.1, 0.02]}
    for name in rests:
        fo.FUNCS[name+"_derivatives"] = fo.Func(
            fo.FUNCS[name].sig, partial(method, name), partial(alternate, name),
            partial(scale, name), partial(route_x, name), outputs=3, alt_tol=1e-30)
    for ty, suffix in (("f64", ""), ("f32", "_f32")):
        f = gen.FloatFile(ty)
        for name, rest in rests.items():
            key = name+"_derivatives"
            for lam in (0.2, 1.0, 20.0):
                f.row(key, [lam, *rest])
            near = {"gas": [0.0, 0.001, 1.0], "retro": [0.0, -0.00000001, 1.0, 0.0],
                    "exotic": [2.25, 0.001, 1.0, 0.0, 0.0, 1.0]}[name]
            f.row(key, [1+2**-20, *near])
            constant = {"gas": [0.25], "retro": [0.0]*4,
                        "exotic": [2.25, 0.0, 0.0, 0.0, 0.0, 1.0]}[name]
            f.row(key, [1.0, *constant])
            f.row(key, [1.0, *near])
            f.row(key, [0.0, *rest])
            f.row(key, [1.0, *rest[:-1], math.nan])
        rows, ks, _ = f.finish()
        header = [(f"# generator: tools/oracle/gen_forms_derivatives.py 1.0; {date}; "
                  f"{gen.versions()}"),
                  "# O: 200 bits; S: diff at 100 digits <=1e-30 scale; X: numpy <=1e-9 scale.",
                  f"# {ty}; rounded arguments; k >=16, power of two >=4x float mirror error: {ks}"]
        gen.write(gen.ROOT / "tests" / "data" / f"forms_derivatives{suffix}.tsv",
                  header, gen.COLUMNS, rows)


if __name__ == "__main__":
    main()
