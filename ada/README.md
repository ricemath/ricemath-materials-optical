# Ada optical models

The generic `Ricemath_Materials_Optical` package supports `Float` and `Long_Float`.
Instantiate its `Oscillator` child package for metal permittivity models.

| C function | Ada function | Result |
| --- | --- | --- |
| `drude` | `Oscillator.Drude (Omega, Eps_Inf, Omega_P, Gamma)` with real inputs | `Complex_Result` |
| `drude_u` | `Oscillator.Drude` with four `Measured` inputs | `Pair_4_Result` |
| `drude_propagate` | `Oscillator.Drude` with four `Measured` inputs and `Corr` | `Pair_4_Result` |

The measured result contains real and imaginary fields, each with nominal value,
standard deviation, four partial derivatives and a boundary note. Correlation
is the identity by default. All frequencies use one unit. Omega must be positive;
plasma frequency and damping must be nonnegative. Eps_Inf must be finite.
Invalid deviations or correlation return an error naming `std_dev` or `corr`.

The AUnit reference test in `tests/uncertain_tests.adb` replays the shared
`tests/data/uncertain_reference.tsv` rows, including both complex components,
independent inputs and correlated inputs. The edge tests cover exact inputs,
zero damping, invalid input order, correlation validity and boundary warnings.
See [the Ada guide](../docs/ada.md) for building and the remaining API.
