# Methods: optical

## nk_from_permittivity

Calculates: the complex index n + i k from the relative permittivity eps = e1 + i e2 with e2 >= 0.

Derivation from stated equations: the definition is eps = (n + i k)^2 = n^2 - k^2 + 2 i n k. So e1 = n^2 - k^2 and e2 = 2 n k. Let m = |eps| = hypot(e1, e2). Then n^2 + k^2 = m, so n^2 = (m + e1)/2 and k^2 = (m - e1)/2, with n and k >= 0 when e2 >= 0.

Steps the code does: checks e1 finite and e2 >= 0; m = hypot(e1, e2); if m is 0 the result is (0, 0). If e1 >= 0: n = sqrt((m + e1)/2), k = e2 / (2 n). Otherwise: k = sqrt((m - e1)/2), n = e2 / (2 k). The branch avoids the loss of digits of m - e1 (or m + e1) when the two are close. Both outputs must be finite.

Range and errors: `InvalidInput` named `eps`; `NoValue` when an output is not finite.

## permittivity_from_nk

Calculates: eps = (n + i k)^2, that is e1 = n^2 - k^2 and e2 = 2 n k.

Derivation: expand the square of n + i k and use i^2 = -1.

Steps the code does: checks n >= 0 and k >= 0; e1 = (n - k)(n + k); e2 = (2n) k; both must be finite.

Range and errors: `InvalidInput` named `n` or `k`; `NoValue` when a part is not finite.

## absorption_coefficient

Calculates: alpha = 4 pi k / lambda, the absorption coefficient for the intensity, in the inverse unit of `lambda`.

Derivation from stated equations: a plane wave in a medium of complex index n + i k is E = E0 exp(i 2 pi (n + i k) z / lambda) (time factor left out). The amplitude falls as exp(-2 pi k z / lambda). The intensity is proportional to |E|^2, so it falls as exp(-4 pi k z / lambda). The Beer-Lambert form is I = I0 exp(-alpha z), so alpha = 4 pi k / lambda.

Steps the code does: checks k >= 0 and lambda > 0; computes 4 * pi * k / lambda; the result must be finite.

Range and errors: `InvalidInput` named `k` or `lambda`; `NoValue` when the result is not finite.

## extinction_coefficient

Calculates: k = alpha lambda / (4 pi), the inverse of `absorption_coefficient`.

Derivation: solve alpha = 4 pi k / lambda for k.

Steps the code does: checks alpha >= 0 and lambda > 0; computes (alpha * lambda) / (4 pi); the result must be finite.

Range and errors: as `absorption_coefficient`.

## photon_energy_ev

Calculates: E = h c / lambda in eV, with lambda in um. The code multiplies by the constant HC = 1.2398419843320025 (eV um) and divides by lambda.

Steps the code does: checks lambda_um > 0; computes HC / lambda_um; the result must be finite.

Range and errors: `InvalidInput` named `lambda_um`; `NoValue` when the result is not finite.

Derivation: start with the supplied exact SI definitions h = 6.62607015e-34 J s,
c = 299792458 m/s and e = 1.602176634e-19 C. A photon has energy h nu
and nu = c/lambda_m. One electron volt is e joules and lambda_m =
10^-6 lambda_um, hence E_eV = (h c/e) 10^6 / lambda_um.
The exact decimal constants give HC = 1.23984198433200262237752744557876...
eV um. Both the supplied rounded decimal 1.2398419843320026 and the code's
1.2398419843320025 round to the same binary64 value
`0x1.3d6648c6e9e7fp+0`. The final printed digit therefore changes no result bit.
The code converts that binary64 constant to T and divides; there is no fitted constant.

## wavelength_um

Calculates: lambda = h c / E in um, with E in eV. The inverse of `photon_energy_ev`, with the same constant HC.

Steps the code does: checks energy_ev > 0; computes HC / energy_ev; the result must be finite.

Range and errors: `InvalidInput` named `energy_ev`; `NoValue` when the result is not finite.

Derivation: start with the supplied exact SI definitions h = 6.62607015e-34 J s,
c = 299792458 m/s and e = 1.602176634e-19 C. A photon has energy h nu
and nu = c/lambda_m. One electron volt is e joules and lambda_m =
10^-6 lambda_um, hence E_eV = (h c/e) 10^6 / lambda_um.
The exact decimal constants give HC = 1.23984198433200262237752744557876...
eV um. Both the supplied rounded decimal 1.2398419843320026 and the code's
1.2398419843320025 round to the same binary64 value
`0x1.3d6648c6e9e7fp+0`. The final printed digit therefore changes no result bit.
The code converts that binary64 constant to T and divides; there is no fitted constant.
Solving E_eV lambda_um = HC for lambda_um gives HC/energy_ev, exactly the
implemented inverse. A nonpositive or nonfinite input is invalid; a nonfinite
quotient gives NoValue in both directions.

## wavenumber_per_cm

Calculates: the wavenumber 1/lambda in 1/cm from lambda in um. The definition of the wavenumber is 1 / lambda, and 1 cm = 10 000 um, so the value is 10 000 / lambda_um.

Steps the code does: checks lambda_um > 0; computes 10000 / lambda_um; the result must be finite.

Range and errors: `InvalidInput` named `lambda_um`; `NoValue` when the result is not finite.

## wavelength_from_wavenumber_um

Calculates: lambda in um from the wavenumber in 1/cm, 10 000 / wavenumber. The inverse of `wavenumber_per_cm`.

Steps the code does: checks wavenumber_per_cm > 0; computes 10000 / value; the result must be finite.

Range and errors: `InvalidInput` named `wavenumber_per_cm`; `NoValue` when the result is not finite.

## frequency_thz

Calculates: nu = c / lambda in THz with lambda in um. The code divides the constant C_UM_THZ = 299.792458 (um THz) by lambda.

Steps the code does: checks lambda_um > 0; computes C_UM_THZ / lambda_um; the result must be finite.

Range and errors: `InvalidInput` named `lambda_um`; `NoValue` when the result is not finite.

Derivation: start with nu_Hz lambda_m = c = 299792458 m/s, supplied as an
exact SI definition. Substitute nu_Hz = 10^12 nu_THz and lambda_m =
10^-6 lambda_um to obtain nu_THz lambda_um = c 10^-6 = 299.792458.
Thus frequency_thz divides 299.792458 by lambda_um; solving the same equation
for lambda_um gives wavelength_from_frequency_um. Both arguments must be finite
and positive, and a nonfinite quotient gives NoValue. The stored binary64 decimal
and its conversion to T are the floating-point approximation of this exact product.

## wavelength_from_frequency_um

Calculates: lambda = c / nu in um with nu in THz. The inverse of `frequency_thz`, with the same constant.

Steps the code does: checks frequency_thz > 0; computes C_UM_THZ / value; the result must be finite.

Range and errors: `InvalidInput` named `frequency_thz`; `NoValue` when the result is not finite.

Derivation: start with nu_Hz lambda_m = c = 299792458 m/s, supplied as an
exact SI definition. Substitute nu_Hz = 10^12 nu_THz and lambda_m =
10^-6 lambda_um to obtain nu_THz lambda_um = c 10^-6 = 299.792458.
Thus frequency_thz divides 299.792458 by lambda_um; solving the same equation
for lambda_um gives wavelength_from_frequency_um. Both arguments must be finite
and positive, and a nonfinite quotient gives NoValue. The stored binary64 decimal
and its conversion to T are the floating-point approximation of this exact product.
