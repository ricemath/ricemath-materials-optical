# Methods: cauchy

## cauchy

Calculates: refractiveindex.info formula 5, n = a + sum c_i lambda^p_i over the terms [c_i, p_i].

Steps the code does: checks lambda > 0, a, c and p finite. n = a; for each term in order n = n + c * lambda^p (`powf`). The result must be finite and greater than 0, else `NoValue`.

Range and errors: `InvalidInput` with the argument name; `NoValue` when n is not greater than 0.

## conrady

Calculates: n = a + b / lambda + c / lambda^3.5 (the Conrady form).

Steps the code does: checks lambda > 0, a, b, c finite; n = (a + b / lambda) + c / lambda^3.5 (`powf`); n must be finite and greater than 0.

Range and errors: as `cauchy`.

## herzberger

Calculates: refractiveindex.info formula 7, n = C1 + C2 L + C3 L^2 + C4 lambda^2 + C5 lambda^4 + C6 lambda^6, L = 1 / (lambda^2 - 0.028).

Steps the code does: checks lambda > 0 and the six numbers finite. d = fma(lambda, lambda, -0.028); `NoValue` when |d| is not greater than 0 (the pole). With recip = 1/d and l2 = lambda^2 it adds C1 + C2 recip, (C3 recip) recip, C4 l2, (C5 l2) l2 and ((C6 l2) l2) l2 in this order. n must be finite and greater than 0.

Range and errors: as `cauchy`; also `NoValue` at the pole.

## cauchy_derivatives

Calculates: [n, dn/dlambda, d2n/dlambda2] of `cauchy`: n' = sum c p lambda^(p-1), n'' = sum c p (p-1) lambda^(p-2).

Steps the code does: n from `cauchy`; the two sums from the helper `power_derivatives`; both must be finite.

Range and errors: as `cauchy`.

## conrady_derivatives

Calculates: [n, dn/dlambda, d2n/dlambda2] of `conrady`, as `cauchy_derivatives` with the terms [b, -1] and [c, -3.5].

Steps the code does: n from `conrady`; the two sums from `power_derivatives`.

Range and errors: as `cauchy`.

## herzberger_derivatives

Calculates: [n, dn/dlambda, d2n/dlambda2] of `herzberger`.

Equations: with L = 1/(lambda^2 - 0.028): L' = -2 lambda L^2, L'' = 8 lambda^2 L^3 - 2 L^2; n' = C2 L' + 2 C3 L L' + 2 C4 lambda + 4 C5 lambda^3 + 6 C6 lambda^5; n'' = C2 L'' + 2 C3 (L'^2 + L L'') + 2 C4 + 12 C5 lambda^2 + 30 C6 lambda^4.

Steps the code does: n from `herzberger`, then the two equations; both results must be finite.

Range and errors: as `herzberger`.
