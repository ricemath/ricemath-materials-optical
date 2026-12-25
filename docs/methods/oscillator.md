# Methods: oscillator

## drude

Calculates: eps = eps_inf - omega_p^2 / (omega (omega + i gamma)).

Steps the code does: checks omega > 0, eps_inf finite, omega_p >= 0, gamma >= 0. z = ((omega_p / omega) omega_p) / (omega + i gamma), computed as a complex division; eps = eps_inf - z. Both parts must be finite.

Range and errors: `InvalidInput` with the argument name; `NoValue` when a part is not finite.

## lorentz

Calculates: eps = eps_inf + sum A_j / (w_j^2 - omega^2 - i g_j omega) over the rows [A_j, w_j, g_j].

Steps the code does: checks omega > 0, eps_inf finite and each row (A finite, w >= 0, g >= 0). For each row q = ((w - omega)(w + omega)) - i (g omega); `NoValue` when q is exactly 0 (an undamped resonance); eps = eps + A / q. Both parts must be finite.

Range and errors: as `drude`.

## drude_lorentz

Calculates: eps = 1 - f0 omega_p^2 / (omega (omega + i gamma0)) + sum f_j omega_p^2 / (w_j^2 - omega^2 - i omega g_j) over the rows [f_j, w_j, g_j].

Steps the code does: checks omega > 0, omega_p, f0, gamma0 >= 0 and each row. The Drude part is z = ((f0 (omega_p / omega)) omega_p) / (omega + i gamma0), eps = 1 - z. Each row adds (f omega_p^2) / q with q as in `lorentz`; `NoValue` at an undamped resonance. Both parts must be finite.

Range and errors: as `lorentz`.

## tauc_lorentz

Calculates: the Tauc-Lorentz permittivity of amorphous materials: eps2 from the Tauc-Lorentz form for energy > eg (0 below) and eps1 = eps_inf + (2/pi) P integral from the Kramers-Kronig relation, as a closed form.

Steps the code does: checks energy > 0, eps_inf finite, a >= 0, e0 > 0, c > 0, eg >= 0; `InvalidInput` named `c` when c/2 >= e0; a = 0 returns eps_inf. With e = energy/e0, g = eg/e0, width = c/e0, strength = (a/e0) width, delta = (1 - e)(1 + e) and den = delta^2 + width^2 e^2: eps2 = strength ((energy - eg)/e0)^2 / (den e) for energy > eg, else 0; eps1 = eps_inf + (2/pi) strength * tauc_integral(e, g, width, den). The helper `tauc_integral` evaluates logarithms and arctangents of the closed form of the integral.

Range and errors: `InvalidInput` named for the argument; `NoValue` when a part is not finite. The model source and the closed form were not read here (see the gap list).
