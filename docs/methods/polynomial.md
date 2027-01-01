# Methods: polynomial

## polynomial

Calculates: refractiveindex.info formula 3, n^2 = a + sum c_i lambda^p_i over the terms [c_i, p_i].

Steps the code does: checks lambda > 0, a finite, each c and p finite. s = a. A term with c = 0 is skipped; otherwise it adds c * lambda^p (`powf`). Then n = sqrt(s) if s is finite and greater than 0, else `NoValue`.

Range and errors: `InvalidInput` with the argument name; `NoValue` when n^2 is not greater than 0.

Source: the formula is published in Dispersion formulas, Formulas 3 and 4, page 1. The formula and place were supplied by the planner on 2026-12-26 (`read = "via"`); this author compared that supplied expression with the code. Wavelengths are in micrometres for these database formulas; fitted coefficients specify a validity interval, which these scalar routines do not enforce.

## formula4

Calculates: refractiveindex.info formula 4 with 17 numbers c[0..16]: n^2 = c0 + c1 lambda^c2 / (lambda^2 - c3^c4) + c5 lambda^c6 / (lambda^2 - c7^c8) + c9 lambda^c10 + c11 lambda^c12 + c13 lambda^c14 + c15 lambda^c16.

Steps the code does: checks lambda > 0, c3 and c7 >= 0, every other number finite. s = c0. For the two resonance triples with k = 0 it does nothing; otherwise d = fma(lambda, lambda, -r^f) and `NoValue` when |d| is not greater than 0, else it adds k lambda^e / d. For the four power terms with k not 0 it adds k lambda^e. Then n = sqrt(s) as in `polynomial`.

Range and errors: as `polynomial`; also `NoValue` at a resonance.

Source: the formula is published in Dispersion formulas, Formulas 3 and 4, page 1. The formula and place were supplied by the planner on 2026-12-26 (`read = "via"`); this author compared that supplied expression with the code. Wavelengths are in micrometres for these database formulas; fitted coefficients specify a validity interval, which these scalar routines do not enforce.

## polynomial_derivatives

Calculates: [n, dn/dlambda, d2n/dlambda2] of formula 3.

Equations: s' = sum c p lambda^(p-1), s'' = sum c p (p - 1) lambda^(p-2); n' = s' / (2 n), n'' = (s'' - 2 n'^2) / (2 n). A power with p = 0 adds nothing to s' and s''; p = 1 adds nothing to s''.

Steps the code does: the checks of `polynomial`; sums s, s', s'' term by term; applies the two equations; n' and n'' must be finite.

Range and errors: as `polynomial`.

Source: the formula is published in Dispersion formulas, Formulas 3 and 4, page 1. The formula and place were supplied by the planner on 2026-12-26 (`read = "via"`); this author compared that supplied expression with the code. Wavelengths are in micrometres for these database formulas; fitted coefficients specify a validity interval, which these scalar routines do not enforce.

## formula4_derivatives

Calculates: [n, dn/dlambda, d2n/dlambda2] of formula 4.

Equations: for a resonance term t = k lambda^e / d with d = lambda^2 - r^f: t' = t u with u = e / lambda - 2 lambda / d, and t'' = t q with q = u^2 - e / lambda^2 - 2 / d + 4 lambda^2 / d^2. Power terms use the sums of `polynomial_derivatives`. Then n' = s' / (2 n), n'' = (s'' - 2 n'^2) / (2 n).

Steps the code does: the checks of `formula4`; sums the terms; applies the two last equations.

Range and errors: as `formula4`.

Source: the formula is published in Dispersion formulas, Formulas 3 and 4, page 1. The formula and place were supplied by the planner on 2026-12-26 (`read = "via"`); this author compared that supplied expression with the code. Wavelengths are in micrometres for these database formulas; fitted coefficients specify a validity interval, which these scalar routines do not enforce.


### Measured coefficient forms

The `_u` forms preserve the plain nominal bits. Independent inputs use the
first-order rule `variance = sum (partial * std_dev)^2`. Fixed arrays use
agreeing central differences; Cauchy and gas sums use analytic term partials
and the wavelength derivative. Zero deviations do not require a slope.
