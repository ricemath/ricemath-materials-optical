# Methods: forms

## gas

Calculates: refractiveindex.info formula 6, n = 1 + a + sum B_i / (C_i - 1 / lambda^2).

Steps the code does: checks lambda > 0, a, B, C finite. u = 1 / lambda^2; m = a; for each term d = C - u (`NoValue` when |d| is not greater than 0, a pole) and m = m + B / d. n = 1 + m must be finite and greater than 0.

Range and errors: `InvalidInput` with the argument name; `NoValue` at a pole or when n is not greater than 0.

Source: the formula is published in Dispersion formulas, Formulas 6 and 7, page 1. The formula and place were supplied by the planner on 2026-12-26 (`read = "via"`); this author compared that supplied expression with the code. Wavelengths are in micrometres for these database formulas; fitted coefficients specify a validity interval, which these scalar routines do not enforce.

## retro

Calculates: refractiveindex.info formula 8 (Lorentz-Lorenz form): r = c1 + c2 lambda^2 / (lambda^2 - c3) + c4 lambda^2 and n^2 = (1 + 2 r) / (1 - r).

Steps the code does: checks lambda > 0 and four finite numbers. d = fma(lambda, lambda, -c3), `NoValue` at |d| not greater than 0. r as above; `NoValue` when r >= 1. s = (1 + 2 r) / (1 - r); n = sqrt(s) when s is finite and greater than 0.

Range and errors: as `gas`.

Source: the formula is published in Dispersion formulas, Formulas 8 and 9, page 1. The formula and place were supplied by the planner on 2026-12-26 (`read = "via"`); this author compared that supplied expression with the code. Wavelengths are in micrometres for these database formulas; fitted coefficients specify a validity interval, which these scalar routines do not enforce.

## exotic

Calculates: refractiveindex.info formula 9, n^2 = c1 + c2 / (lambda^2 - c3) + c4 (lambda - c5) / ((lambda - c5)^2 + c6).

Steps the code does: checks lambda > 0 and six finite numbers. d = fma(lambda, lambda, -c3) and g = (lambda - c5)^2 + c6; `NoValue` when either is zero. s = (c1 + c2/d) + (c4 (lambda - c5)) / g; n = sqrt(s) when s is finite and greater than 0.

Range and errors: as `gas`.

Source: the formula is published in Dispersion formulas, Formulas 8 and 9, page 1. The formula and place were supplied by the planner on 2026-12-26 (`read = "via"`); this author compared that supplied expression with the code. Wavelengths are in micrometres for these database formulas; fitted coefficients specify a validity interval, which these scalar routines do not enforce.

## gas_derivatives

Calculates: [n, dn/dlambda, d2n/dlambda2] of `gas`.

Equations: with u = lambda^-2, u' = -2 u / lambda, u'' = 6 u / lambda^2 and q = B / (C - u)^2: n' = sum q u', n'' = sum q (u'' + 2 u'^2 / (C - u)). A term with B = 0 is skipped.

Steps the code does: n from `gas`, then the sums; both must be finite.

Range and errors: as `gas`.

Source: the formula is published in Dispersion formulas, Formulas 6 and 7, page 1. The formula and place were supplied by the planner on 2026-12-26 (`read = "via"`); this author compared that supplied expression with the code. Wavelengths are in micrometres for these database formulas; fitted coefficients specify a validity interval, which these scalar routines do not enforce.

## retro_derivatives

Calculates: [n, dn/dlambda, d2n/dlambda2] of `retro`.

Equations: with r as in `retro`, q = (c2/d)(c3/d), r' = -2 q lambda + 2 c4 lambda, r'' = q (8 lambda^2 / d - 2) + 2 c4, h = 1 - r: (n^2)' = 3 r' / h^2, (n^2)'' = (3 / h)(r'' + 2 r'^2 / h) / h; n' = (n^2)' / (2 n), n'' = ((n^2)'' - 2 n'^2) / (2 n).

Steps the code does: n from `retro`, then the equations; both results must be finite.

Range and errors: as `retro`.

Source: the formula is published in Dispersion formulas, Formulas 8 and 9, page 1. The formula and place were supplied by the planner on 2026-12-26 (`read = "via"`); this author compared that supplied expression with the code. Wavelengths are in micrometres for these database formulas; fitted coefficients specify a validity interval, which these scalar routines do not enforce.

## exotic_derivatives

Calculates: [n, dn/dlambda, d2n/dlambda2] of `exotic`.

Equations: with d, e = lambda - c5, g = e^2 + c6, q = c2 / d^2, t = c4 / g^2: (n^2)' = -2 q lambda + t (c6 - e^2), (n^2)'' = q (8 lambda^2 / d - 2) + 2 t (e / g)(e^2 - 3 c6); n' = (n^2)' / (2 n), n'' = ((n^2)'' - 2 n'^2) / (2 n).

Steps the code does: n from `exotic`, then the equations; both results must be finite.

Range and errors: as `exotic`.

Source: the formula is published in Dispersion formulas, Formulas 8 and 9, page 1. The formula and place were supplied by the planner on 2026-12-26 (`read = "via"`); this author compared that supplied expression with the code. Wavelengths are in micrometres for these database formulas; fitted coefficients specify a validity interval, which these scalar routines do not enforce.


### Measured coefficient forms

The `_u` forms preserve the plain nominal bits. Independent inputs use the
first-order rule `variance = sum (partial * std_dev)^2`. Fixed arrays use
agreeing central differences; Cauchy and gas sums use analytic term partials
and the wavelength derivative. Zero deviations do not require a slope.
