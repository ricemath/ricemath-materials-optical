# Methods: sellmeier

## sellmeier

Calculates: refractiveindex.info formula 1, n^2 = 1 + a + sum B_i lambda^2 / (lambda^2 - C_i^2), over the terms [B_i, C_i]. `lambda` and `C_i` have one length unit.

Steps the code does: checks lambda > 0, a finite, each B finite and each C >= 0. s = 1 + a. For each term it forms u = lambda / (lambda - C) and v = lambda / (lambda + C) and adds B (u v). A term with lambda equal to C gives `NoValue` (resonance). Then n = sqrt(s) if s is finite and greater than 0, else `NoValue`.

Range and errors: `InvalidInput` with the argument name (`terms` for a row); `NoValue` at a resonance or when n^2 is not greater than 0.

Source: the formula is published in Dispersion formulas, Formulas 1 and 2, page 1. The formula and place were supplied by the planner on 2026-12-26 (`read = "via"`); this author compared that supplied expression with the code. Wavelengths are in micrometres for these database formulas; fitted coefficients specify a validity interval, which these scalar routines do not enforce.

## sellmeier2

Calculates: refractiveindex.info formula 2, n^2 = 1 + a + sum B_i lambda^2 / (lambda^2 - C_i), where C_i is already a squared wavelength.

Steps the code does: checks lambda > 0, a finite, each B and C finite. s = 1 + a. For each term d = fma(lambda, lambda, -C); if |d| is not greater than 0 the result is `NoValue`; it adds B (lambda^2 / d). Then n = sqrt(s) as in `sellmeier`.

Range and errors: as `sellmeier`.

Source: the formula is published in Dispersion formulas, Formulas 1 and 2, page 1. The formula and place were supplied by the planner on 2026-12-26 (`read = "via"`); this author compared that supplied expression with the code. Wavelengths are in micrometres for these database formulas; fitted coefficients specify a validity interval, which these scalar routines do not enforce.

## sellmeier_derivatives

Calculates: [n, dn/dlambda, d2n/dlambda2] of formula 1.

Equations: with s = n^2 and q_i = lambda^2 / (lambda^2 - C_i^2), s' = sum -2 B_i q_i w_i / lambda and s'' = sum 2 B_i w_i (3 q_i + w_i) q_i / lambda^2, where w_i = C_i^2 / (lambda^2 - C_i^2) (written in the code as (C/(lambda - C)) (C/(lambda + C))). Then n' = s' / (2 n) and n'' = (s'' - 2 n'^2) / (2 n).

Steps the code does: the same checks as `sellmeier`; it sums s, s' and s'' over the terms and then applies the two last equations; n' and n'' must be finite.

Range and errors: as `sellmeier`.

Source: the formula is published in Dispersion formulas, Formulas 1 and 2, page 1. The formula and place were supplied by the planner on 2026-12-26 (`read = "via"`); this author compared that supplied expression with the code. Wavelengths are in micrometres for these database formulas; fitted coefficients specify a validity interval, which these scalar routines do not enforce.
