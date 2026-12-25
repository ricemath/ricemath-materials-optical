# Methods: tabulated

## interpolate_nk

Calculates: n and k at a wavelength by linear interpolation of a table of rows [lambda, n, k].

Equation: for lambda0 <= lambda < lambda1 of two neighbour rows, t = (lambda - lambda0) / (lambda1 - lambda0), n = n0 + t (n1 - n0), k = k0 + t (k1 - k0). This is the definition of linear interpolation.

Steps the code does: checks lambda > 0 and the rows (lambda > 0, n >= 0, k >= 0); needs at least 2 rows with strictly increasing wavelengths; lambda outside [first, last] is `InvalidInput`; lambda equal to the last wavelength gives the last row; otherwise it searches the first row whose wavelength is greater than lambda and interpolates with a fused multiply-add for each output.

Range and errors: `InvalidInput` named `lambda` or `table`.

## kk_eps1

Calculates: the real part of the permittivity, eps1(E) = eps_inf + (2/pi) P integral of E' y(E') / (E'^2 - E^2) dE', from a table [E, y] of the imaginary part y = eps2 that is piecewise linear in E, y(E) = 0 outside the table.

Steps the code does: checks E > 0, eps_inf finite, rows E > 0, y >= 0, at least 2 rows with strictly increasing energies. An energy at the first or last row with y > 0 there gives `NoValue` (the integral diverges). A table with all y = 0 gives eps_inf. Otherwise it adds, for each node, a term from `kk_node` (logarithms of |x - E| and x + E with the slope jump at the node as coefficient) to y_last - y_first, and returns eps_inf + (2/pi) * sum.

Range and errors: `InvalidInput` named `energy`, `eps_inf` or `table`; `NoValue` at an endpoint or when the result is not finite. The full derivation of the closed form from the Kramers-Kronig integral is not written here (see the gap list).
