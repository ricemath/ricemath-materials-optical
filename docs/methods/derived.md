# Methods: derived

## group_index

Calculates: the group index n_g = n - lambda dn/dlambda. `lambda` and `dn_dlambda` use the same length unit (um and 1/um).

Derivation from stated equations: a pulse of angular frequency w travels at the group velocity v_g = dw/dk, with k = w n / c and w = 2 pi c / lambda. The group index is n_g = c / v_g = dk/dw * c = d(w n)/dw. Take lambda as the variable: dw = -(w / lambda) dlambda, so n_g = n + w dn/dw = n + w (dn/dlambda)(dlambda/dw) = n - lambda dn/dlambda.

Steps the code does: checks `lambda` > 0, `n` > 0, `dn_dlambda` finite; then one fused multiply-add fma(-lambda, dn_dlambda, n) (one rounding); the result must be finite.

Range and errors: `InvalidInput` with the argument name; `NoValue` when the result is not finite.

## group_velocity_dispersion

Calculates: beta2 = lambda^3 / (2 pi c^2) * d2n/dlambda2 in ps^2/km, with lambda in um and d2n/dlambda2 in 1/um^2.

Steps the code does: checks `lambda` > 0 and `d2n_dlambda2` finite; computes ((lambda*lambda)*lambda)*d2n times the constant K_GVD = 1770.837563524078 (= 1e9 / (2 pi c^2) with c = 299.792458 um/ps); the result must be finite.

Range and errors: as `group_index`. The source of c and of the constant is not read (see the gap list).

## dispersion_parameter

Calculates: D = -(lambda / c) * d2n/dlambda2 in ps/(nm km), with lambda in um and d2n/dlambda2 in 1/um^2.

Steps the code does: checks `lambda` > 0 and `d2n_dlambda2` finite; computes -((lambda*d2n)*K_D) with K_D = 3335.6409519815206 (= 1e6 / c with c = 299.792458 um/ps); the result must be finite.

Range and errors: as `group_index`. The source of c and of the constant is not read (see the gap list).

## abbe_number

Calculates: V = (n_d - 1) / (n_f - n_c), the definition of the Abbe number.

Steps the code does: checks that the three indices are finite and greater than 0; d = n_f - n_c; if |d| is not greater than 0 it returns `NoValue`; the result (n_d - 1) / d must be finite.

Range and errors: `InvalidInput` with the argument name; `NoValue` when n_f equals n_c or the result is not finite.
