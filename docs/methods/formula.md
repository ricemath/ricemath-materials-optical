# Methods: formula

## evaluate

Calculates: the refractive index of the formula number 1 to 9 of the refractiveindex.info database with up to 17 coefficients.

Steps the code does: a formula number outside 1 to 9 or more than 17 coefficients is `InvalidInput` (`formula` or `coefficients`). The coefficients are copied into an array of 17 zeros. Formula 4 calls `formula4`; 7 calls `herzberger`; 8 calls `retro`; 9 calls `exotic`. The other numbers read the first number as `a` and the next numbers as pairs [B, C], skip a pair with B = 0, and call the matching function for formulas 1, 2, 3, 5 and 6 (`sellmeier`, `sellmeier2`, `polynomial`, `cauchy`, `gas`).

Range and errors: the errors of the called function.
