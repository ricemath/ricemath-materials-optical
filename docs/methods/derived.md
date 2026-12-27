# Methods: derived

## group_index

Calculates: the group index n_g = n - lambda dn/dlambda. `lambda` and `dn_dlambda` use the same length unit (um and 1/um).

Derivation from stated equations: a pulse of angular frequency w travels at the group velocity v_g = dw/dk, with k = w n / c and w = 2 pi c / lambda. The group index is n_g = c / v_g = dk/dw * c = d(w n)/dw. Take lambda as the variable: dw = -(w / lambda) dlambda, so n_g = n + w dn/dw = n + w (dn/dlambda)(dlambda/dw) = n - lambda dn/dlambda.

Steps the code does: checks `lambda` > 0, `n` > 0, `dn_dlambda` finite; then one fused multiply-add fma(-lambda, dn_dlambda, n) (one rounding); the result must be finite.

Range and errors: `InvalidInput` with the argument name; `NoValue` when the result is not finite.

## group_velocity_dispersion

Calculates: beta2 = lambda^3 / (2 pi c^2) * d2n/dlambda2 in ps^2/km, with lambda in um and d2n/dlambda2 in 1/um^2.

Steps the code does: checks `lambda` > 0 and `d2n_dlambda2` finite; computes ((lambda*lambda)*lambda)*d2n times the constant K_GVD = 1770.837563524078 (= 1e9 / (2 pi c^2) with c = 299.792458 um/ps); the result must be finite.

Range and errors: as `group_index`.

Derivation: start with k = n(w) w/c and lambda = 2 pi c/w in metres.
Then d lambda/dw = -lambda/w and dk/dw = (n - lambda n_lambda)/c.
Differentiating n - lambda n_lambda with respect to lambda cancels n_lambda,
leaving -lambda n_lambdalambda. Consequently beta2 = d2k/dw2 =
lambda^2 n_lambdalambda/(c w) = lambda^3 n_lambdalambda/(2 pi c^2).
Use the supplied exact c = 299792458 m/s. For lambda in um and the second
derivative in um^-2, lambda_m^3 n_mm = 10^-18 10^12 lambda_um^3 n_uu
= 10^-6 lambda_um^3 n_uu. One s^2/m is 10^24 10^3 ps^2/km.
The total coefficient is therefore 10^21/(2 pi c_m^2), equivalently
10^9/(2 pi (299.792458)^2) = 1770.837563524078... . This is K_GVD
to binary64 precision, with c in um/ps in the latter expression.

## dispersion_parameter

Calculates: D = -(lambda / c) * d2n/dlambda2 in ps/(nm km), with lambda in um and d2n/dlambda2 in 1/um^2.

Steps the code does: checks `lambda` > 0 and `d2n_dlambda2` finite; computes -((lambda*d2n)*K_D) with K_D = 3335.6409519815206 (= 1e6 / c with c = 299.792458 um/ps); the result must be finite.

Range and errors: as `group_index`.

Derivation: start with k = n(w) w/c and lambda = 2 pi c/w in metres.
Then d lambda/dw = -lambda/w and dk/dw = (n - lambda n_lambda)/c.
Differentiating n - lambda n_lambda with respect to lambda cancels n_lambda,
leaving -lambda n_lambdalambda. Consequently beta2 = d2k/dw2 =
lambda^2 n_lambdalambda/(c w) = lambda^3 n_lambdalambda/(2 pi c^2).
Use the supplied exact c = 299792458 m/s. For lambda in um and the second
derivative in um^-2, lambda_m^3 n_mm = 10^-18 10^12 lambda_um^3 n_uu
= 10^-6 lambda_um^3 n_uu. One s^2/m is 10^24 10^3 ps^2/km.
The total coefficient is therefore 10^21/(2 pi c_m^2), equivalently
10^9/(2 pi (299.792458)^2) = 1770.837563524078... . This is K_GVD
to binary64 precision, with c in um/ps in the latter expression.
Since 1/v_g = dk/dw, D = d(1/v_g)/d lambda_m = beta2 dw/d lambda_m.
With dw/d lambda_m = -2 pi c/lambda_m^2, substitute beta2 to obtain
D = -lambda_m n_mm/c. For the supplied um arguments, lambda_m n_mm
= 10^-6 10^12 lambda_um n_uu = 10^6 lambda_um n_uu.
One ps/(nm km) is 10^-12/(10^-9 10^3) = 10^-6 s/m^2,
so multiply the SI value by another 10^6. The coefficient is 10^12/c_m
= 10^6/299.792458 = 3335.6409519815206... = K_D. The minus sign
is retained even when n_uu is negative; no sign constraint is imposed on it.

## abbe_number

Calculates: V = (n_d - 1) / (n_f - n_c), the definition of the Abbe number.

Steps the code does: checks that the three indices are finite and greater than 0; d = n_f - n_c; if |d| is not greater than 0 it returns `NoValue`; the result (n_d - 1) / d must be finite.

Range and errors: `InvalidInput` with the argument name; `NoValue` when n_f equals n_c or the result is not finite.
