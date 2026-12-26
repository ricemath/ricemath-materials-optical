# Methods: tabulated

## interpolate_nk

Calculates: n and k at a wavelength by linear interpolation of a table of rows [lambda, n, k].

Equation: for lambda0 <= lambda < lambda1 of two neighbour rows, t = (lambda - lambda0) / (lambda1 - lambda0), n = n0 + t (n1 - n0), k = k0 + t (k1 - k0). This is the definition of linear interpolation.

Steps the code does: checks lambda > 0 and the rows (lambda > 0, n >= 0, k >= 0); needs at least 2 rows with strictly increasing wavelengths; lambda outside [first, last] is `InvalidInput`; lambda equal to the last wavelength gives the last row; otherwise it searches the first row whose wavelength is greater than lambda and interpolates with a fused multiply-add for each output.

Range and errors: `InvalidInput` named `lambda` or `table`.

## kk_eps1

Calculates: the real part of the permittivity, eps1(E) = eps_inf + (2/pi) P integral of E' y(E') / (E'^2 - E^2) dE', from a table [E, y] of the imaginary part y = eps2 that is piecewise linear in E, y(E) = 0 outside the table.

Steps the code does: checks E > 0, eps_inf finite, rows E > 0, y >= 0, at least 2 rows with strictly increasing energies. An energy at the first or last row with y > 0 there gives `NoValue` (the integral diverges). A table with all y = 0 gives eps_inf. Otherwise it adds, for each node, a term from `kk_node` (logarithms of |x - E| and x + E with the slope jump at the node as coefficient) to y_last - y_first, and returns eps_inf + (2/pi) * sum.

Range and errors: `InvalidInput` named `energy`, `eps_inf` or `table`; `NoValue` at an endpoint or when the result is not finite.

Derivation: assume the supplied causal response F(z) = eps(z) - eps_inf
is analytic in the upper half-plane, decays sufficiently fast on the large
semicircle, and has boundary values on the real axis. Cauchy's contour with
a small indentation about E yields F(E) = (1/(i pi)) P integral
F(x)/(x-E) dx. Taking real parts gives eps1(E)-eps_inf =
(1/pi) P integral eps2(x)/(x-E) dx over the whole real axis.
For a real time response eps2(-x) = -eps2(x). Change variable on the negative
half-axis: its contribution is eps2(x)/(x+E), so the combined kernel is
[1/(x-E)+1/(x+E)] eps2(x) = 2x eps2(x)/(x^2-E^2).
This proves the positive-axis integral stated above, with positive prefactor.

For the table model set y = 0 outside [first,last]. On one segment [a,b],
write y(x) = m x + q, m = (yb-ya)/(b-a), q = ya-m a.
Polynomial division and partial fractions give
x y(x)/(x^2-E^2) = m + (q+m E)/(2(x-E)) + (q-m E)/(2(x+E)).
An antiderivative is
H(x) = m x + (q+m E) ln|x-E|/2 + (q-m E) ln|x+E|/2.
The segment contributes H(b)-H(a). Summing m(b-a) telescopes to y_last-y_first,
which initializes sum in the code. At an interior node x, let s be the left
slope minus the right slope. Continuity cancels the endpoint y terms; the
remaining log coefficients are s(E-x)/2 and -s(x+E)/2.
At the first endpoint the signed loss is -y_first and s is minus the first
slope; at the last it is y_last and s is the last slope. In all three cases
these coefficients are exactly kk_node's
minus = (loss + s(E-x))/2 and plus = (loss - s(x+E))/2.
Multiplying the accumulated sum by 2/pi and adding eps_inf finishes the proof.

If E is inside a segment, remove (E-delta,E+delta) before integration.
The matching log|delta| terms cancel in the limit. At an interior table node,
continuity makes the combined coefficient of ln|x-E| zero even when the
slope changes. The code evaluates a zero coefficient as zero without taking
ln(0). At a support endpoint with positive y the one-sided log diverges and
the function returns NoValue; with y = 0 the limit is finite. An all-zero table
returns eps_inf. This is the transform of the specified truncated linear model,
not an assumption about unmeasured physical absorption outside its support.
