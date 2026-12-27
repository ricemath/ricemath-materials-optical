# Methods: formula

## evaluate

Calculates: the refractive index of the formula number 1 to 9 of the refractiveindex.info database with up to 17 coefficients.

Steps the code does: a formula number outside 1 to 9 or more than 17 coefficients is `InvalidInput` (`formula` or `coefficients`). The coefficients are copied into an array of 17 zeros. Formula 4 calls `formula4`; 7 calls `herzberger`; 8 calls `retro`; 9 calls `exotic`. The other numbers read the first number as `a` and the next numbers as pairs [B, C], skip a pair with B = 0, and call the matching function for formulas 1, 2, 3, 5 and 6 (`sellmeier`, `sellmeier2`, `polynomial`, `cauchy`, `gas`).

Range and errors: the errors of the called function.

Source: the formula is published in Dispersion formulas, Formulas 8 and 9, page 1. The formula and place were supplied by the planner on 2026-12-26 (`read = "via"`); this author compared that supplied expression with the code. The other dispatch branches use Formulas 1 through 7 on the same page; selection, zero padding and omitted zero pairs are API definitions. Wavelengths are in micrometres for these database formulas; fitted coefficients specify a validity interval, which these scalar routines do not enforce.
