# Methods: brendel_bormann

## brendel_bormann

Calculates: the Brendel-Bormann permittivity of a metal: a Drude term and Gaussian-broadened oscillators, with the complex error function w(z) (called `faddeeva` in the code).

Steps the code does: checks omega > 0, omega_p, f0, gamma0 >= 0 and each row [f, resonance, damping, sigma] (f finite, resonance and damping >= 0, sigma > 0). eps = 1; when f0 > 0 and omega_p > 0, eps = eps - f0 omega_p^2 / (omega^2 + i omega gamma0). For each row with f and omega_p not 0: a = sqrt(omega^2 + i omega damping) (principal root by the real-part form), width = sqrt(2) sigma, minus = (a - resonance)/width, plus = (a + resonance)/width, prefactor = i sqrt(pi) f omega_p^2 / (2 width a), and eps = eps + prefactor (w(minus) + w(plus)).

The helper w(z): returns 1 at z = 0. For |z| > 12 it evaluates a continued fraction of 24 levels, w = (i / sqrt(pi)) / (z - tail), tail = (n/2) / (z - tail) from n = 24 down to 1. Otherwise it sums 50 terms of a sum in the form of a rational expansion with shift 1.5 and step 0.2 and returns (step / pi) * i * sum-based value. Both parts of eps must be finite.

Range and errors: `InvalidInput` with the argument name; `NoValue` when a part is not finite. The papers of the model (Brendel and Bormann 1992, Rakic et al. 1998) and of the error function (Weideman 1994) were not read here, and it is not checked that the series of the helper is the method of that paper (see the gap list).
