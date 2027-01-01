# pyrmathmaterialsoptical

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-materials-optical/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-materials-optical/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-materials-optical/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-materials-optical/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-materials-optical/blob/main/vb/README.md)

This library calculates how light moves through glass, crystal, gas and metal. It answers one question: how much does a material bend, slow down and absorb light of a given colour? An optical engineer needs this answer to design a lens, a coating or a fibre. A materials scientist needs it to compare a new material with a known one. You give the library a wavelength, which is the colour of the light, and the data of a material. The library gives back the refractive index, the number that tells how much the material bends light. For example, you can ask for the index of a built-in glass at 0.55 micrometres, which is green light. The library has 13 built-in materials, and it reads data files from the open refractiveindex.info database.

This page is for people who write Python. You need no knowledge of Rust.

## Install

```sh
pip install pyrmathmaterialsoptical
```

- Python: 3.11 and later (one `cp311-abi3` wheel for each platform).
- Platforms: Linux x86_64 and aarch64, macOS x86_64 and arm64, Windows x64.
- The wheel has no runtime dependency. It holds the compiled library, so you need no compiler.
- Import line: `import pyrmathmaterialsoptical as optical`

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (Python 3.11 and later) | wheel `cp311-abi3` | on PyPI |
| Any other system that has Rust | source package (`.tar.gz`) | not on PyPI yet |
| Free-threaded Python 3.14t | wheel for 3.14t (no abi3) | built by CI, not on PyPI yet |

For more information, read the [install guide](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/python-notes.md).

## Quick start

A program that gets a result:

```python
import pyrmathmaterialsoptical as optical

silica = optical.find("fused_silica")
print(silica.name, silica.range_um)
print(f"n(0.5876 um) = {optical.refractive_index(silica, 0.5876):.6f}")
print(f"photon energy = {optical.photon_energy_ev(0.5876):.4f} eV")
```

Output:

```text
fused_silica (0.21, 6.7)
n(0.5876 um) = 1.458462
photon energy = 2.1100 eV
```

A program that shows an error:

```python
import pyrmathmaterialsoptical as optical

silica = optical.find("fused_silica")
try:
    optical.refractive_index(silica, -1.0)
except optical.InvalidInputError as error:
    print("InvalidInputError:", error.name, error.reason)
```

Output:

```text
InvalidInputError: lambda_um must be inside the material wavelength range
```

## Functions

Each function has a section below. Each function also has an `_f32` form that calculates in 32-bit floats. Wavelengths use micrometres (um) for the built-in records. Photon energies use eV. Frequencies use THz. Wavenumbers use inverse centimetres (1/cm).

**Refractive index from a dispersion formula:** [`sellmeier`](#sellmeier), [`sellmeier2`](#sellmeier2), [`sellmeier_derivatives`](#sellmeier_derivatives), [`polynomial`](#polynomial), [`polynomial_derivatives`](#polynomial_derivatives), [`formula4`](#formula4), [`formula4_derivatives`](#formula4_derivatives), [`cauchy`](#cauchy), [`cauchy_derivatives`](#cauchy_derivatives), [`conrady`](#conrady), [`conrady_derivatives`](#conrady_derivatives), [`herzberger`](#herzberger), [`herzberger_derivatives`](#herzberger_derivatives), [`gas`](#gas), [`gas_derivatives`](#gas_derivatives), [`retro`](#retro), [`retro_derivatives`](#retro_derivatives), [`exotic`](#exotic), [`exotic_derivatives`](#exotic_derivatives), [`evaluate`](#evaluate)

**Built-in materials, data files and tables:** [`material`](#material), [`find`](#find), [`refractive_index`](#refractive_index), [`interpolate_nk`](#interpolate_nk), [`parse_formula`](#parse_formula), [`parse_tabulated`](#parse_tabulated), [`kk_eps1`](#kk_eps1)

**Models of light and electrons:** [`drude`](#drude), [`lorentz`](#lorentz), [`drude_lorentz`](#drude_lorentz), [`brendel_bormann`](#brendel_bormann), [`tauc_lorentz`](#tauc_lorentz)

**Conversions of optical numbers:** [`nk_from_permittivity`](#nk_from_permittivity), [`permittivity_from_nk`](#permittivity_from_nk), [`absorption_coefficient`](#absorption_coefficient), [`extinction_coefficient`](#extinction_coefficient), [`photon_energy_ev`](#photon_energy_ev), [`wavelength_um`](#wavelength_um), [`wavenumber_per_cm`](#wavenumber_per_cm), [`wavelength_from_wavenumber_um`](#wavelength_from_wavenumber_um), [`frequency_thz`](#frequency_thz), [`wavelength_from_frequency_um`](#wavelength_from_frequency_um)

**Derived numbers:** [`group_index`](#group_index), [`group_velocity_dispersion`](#group_velocity_dispersion), [`dispersion_parameter`](#dispersion_parameter), [`abbe_number`](#abbe_number)


#### Refractive index from a dispersion formula

These functions give the refractive index from a set of fitted numbers. The numbers come from a data file or a paper.

### `sellmeier`

- **In plain words:** Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. Use it for materials that publish Sellmeier fits.

- **Call:**

  ```python
  def sellmeier(lambda_: float, a: float, terms: Sequence[Sequence[float]]) -> float
  ```

  The 32-bit form is `sellmeier_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | um | Wavelength of the light. | Finite, greater than 0. |
  | `a` | `float` | none | Constant term. | Finite. |
  | `terms` | `Sequence[Sequence[float]]` | none; resonance in um squared | Rows of `[b, c]`: strength and resonance. | `b` finite. `c` finite, not negative. |

- **Result:** `float`: the refractive index. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; or the sum has no real square root. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.sellmeier(0.5, 1.0, [[1.0, 0.01]]))
  ```

  Output:

  ```text
  1.7321663199773933
  ```

- **Method:** It adds one strength-over-resonance term for each pair and takes the square root.

### `sellmeier2`

- **In plain words:** Tells you the refractive index at one wavelength for the second Sellmeier form. Use it when the database lists formula 2 for the material.

- **Call:**

  ```python
  def sellmeier2(lambda_: float, a: float, terms: Sequence[Sequence[float]]) -> float
  ```

  The 32-bit form is `sellmeier2_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | um | Wavelength of the light. | Finite, greater than 0. |
  | `a` | `float` | none | Constant term. | Finite. |
  | `terms` | `Sequence[Sequence[float]]` | none; resonance in um squared | Rows of `[b, c]`. | Both finite. A negative `c` is allowed. |

- **Result:** `float`: the refractive index. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: A wavelength is not finite or not above 0; a coefficient is not finite; a term has a zero denominator; or the sum has no real square root. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.sellmeier2(0.5, 1.0, [[1.0, 0.01]]))
  ```

  Output:

  ```text
  1.7440374613713625
  ```

- **Method:** It adds one term for each pair and takes the square root.

### `sellmeier_derivatives`

- **In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

- **Call:**

  ```python
  def sellmeier_derivatives(lambda_: float, a: float, terms: Sequence[Sequence[float]]) -> tuple[float, float, float]
  ```

  The 32-bit form is `sellmeier_derivatives_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | um | Wavelength of the light. | Finite, greater than 0. |
  | `a` | `float` | none | Constant term. | Finite. |
  | `terms` | `Sequence[Sequence[float]]` | none; resonance in um squared | Rows of `[b, c]`. | `b` finite. `c` finite, not negative. |

- **Result:** `tuple[float, float, float]`: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit (1/um).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; the sum has no real square root; or a derivative is not finite. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.sellmeier_derivatives(0.5, 1.0, [[1.0, 0.01]]))
  ```

  Output:

  ```text
  (1.7321663199773933, -0.00046221911543422206, 0.002774671045007218)
  ```

- **Method:** It differentiates the Sellmeier sum term by term.

### `polynomial`

- **In plain words:** Tells you the refractive index when the material is given as a power series. Use it for formula 3 of the database.

- **Call:**

  ```python
  def polynomial(lambda_: float, a: float, terms: Sequence[Sequence[float]]) -> float
  ```

  The 32-bit form is `polynomial_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | um | Wavelength of the light. | Finite, greater than 0. |
  | `a` | `float` | none | Constant term. | Finite. |
  | `terms` | `Sequence[Sequence[float]]` | none | Rows of `[coefficient, power]`. | Both finite. |

- **Result:** `float`: the refractive index. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: A wavelength is not finite or not above 0; a coefficient is not finite; or the sum is not above 0. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.polynomial(0.5, 2.25, [[0.01, 2.0]]))
  ```

  Output:

  ```text
  1.5008331019803633
  ```

- **Method:** It adds each coefficient times the wavelength to its power, and takes the square root.

### `polynomial_derivatives`

- **In plain words:** Tells you the refractive index of the polynomial formula and how fast it changes with the wavelength, in one call. Use it when you need the index and its slopes, for example for the group index.

- **Call:**

  ```python
  def polynomial_derivatives(lambda_: float, a: float, terms: Sequence[Sequence[float]]) -> tuple[float, float, float]
  ```

  The 32-bit form is `polynomial_derivatives_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | um | Wavelength of the light. | Finite, greater than 0. |
  | `a` | `float` | none | Constant term. | Finite. |
  | `terms` | `Sequence[Sequence[float]]` | none | Rows of `[coefficient, power]`. | Both finite. |

- **Result:** `tuple[float, float, float]`: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit (1/um).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: A wavelength is not finite or not above 0; a coefficient is not finite; or the sum is not above 0. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.polynomial_derivatives(0.5, 2.25, [[0.01, 2.0]]))
  ```

  Output:

  ```text
  (1.5008331019803633, 0.003331483023263848, 0.006655570967674725)
  ```

- **Method:** It differentiates the polynomial formula.

### `formula4`

- **In plain words:** Tells you the refractive index for formula 4 of the database. Use it when a material lists 17 numbers for that formula.

- **Call:**

  ```python
  def formula4(lambda_: float, c: Sequence[float]) -> float
  ```

  The 32-bit form is `formula4_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | um | Wavelength of the light. | Finite, greater than 0. |
  | `c` | `Sequence[float]` | none | The 17 coefficients of formula 4. | 17 values, all finite. The 4th and the 8th are not negative. |

- **Result:** `float`: the refractive index. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: A wavelength is not finite or not above 0; a coefficient breaks its rule; a term is at a pole; or the sum is not above 0. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.formula4(0.5, [2.25] + [0.0] * 16))
  ```

  Output:

  ```text
  1.5
  ```

- **Method:** It adds two rational terms and a power series, and takes the square root.

### `formula4_derivatives`

- **In plain words:** Tells you the refractive index of the formula4 formula and how fast it changes with the wavelength, in one call. Use it when you need the index and its slopes, for example for the group index.

- **Call:**

  ```python
  def formula4_derivatives(lambda_: float, c: Sequence[float]) -> tuple[float, float, float]
  ```

  The 32-bit form is `formula4_derivatives_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | um | Wavelength of the light. | Finite, greater than 0. |
  | `c` | `Sequence[float]` | none | The 17 coefficients of formula 4. | 17 values, all finite. The 4th and the 8th are not negative. |

- **Result:** `tuple[float, float, float]`: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit (1/um).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: A wavelength is not finite or not above 0; a coefficient breaks its rule; a term is at a pole; or the sum is not above 0. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.formula4_derivatives(0.5, [2.25] + [0.0] * 16))
  ```

  Output:

  ```text
  (1.5, 0.0, 0.0)
  ```

- **Method:** It differentiates the formula4 formula.

### `cauchy`

- **In plain words:** Tells you the refractive index from a Cauchy power series. Use it for formula 5 of the database.

- **Call:**

  ```python
  def cauchy(lambda_: float, a: float, terms: Sequence[Sequence[float]]) -> float
  ```

  The 32-bit form is `cauchy_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | um | Wavelength of the light. | Finite, greater than 0. |
  | `a` | `float` | none | Constant term. | Finite. |
  | `terms` | `Sequence[Sequence[float]]` | none | Rows of `[coefficient, power]`. | Both finite. |

- **Result:** `float`: the refractive index. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: A wavelength is not finite or not above 0; a coefficient is not finite; or the index is not finite or not above 0. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.cauchy(0.5, 1.5, [[0.004, -2.0]]))
  ```

  Output:

  ```text
  1.516
  ```

- **Method:** It adds each coefficient times the wavelength to its power.

### `cauchy_derivatives`

- **In plain words:** Tells you the refractive index of the cauchy formula and how fast it changes with the wavelength, in one call. Use it when you need the index and its slopes, for example for the group index.

- **Call:**

  ```python
  def cauchy_derivatives(lambda_: float, a: float, terms: Sequence[Sequence[float]]) -> tuple[float, float, float]
  ```

  The 32-bit form is `cauchy_derivatives_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | um | Wavelength of the light. | Finite, greater than 0. |
  | `a` | `float` | none | Constant term. | Finite. |
  | `terms` | `Sequence[Sequence[float]]` | none | Rows of `[coefficient, power]`. | Both finite. |

- **Result:** `tuple[float, float, float]`: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit (1/um).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: A wavelength is not finite or not above 0; a coefficient is not finite; or the index is not finite or not above 0. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.cauchy_derivatives(0.5, 1.5, [[0.004, -2.0]]))
  ```

  Output:

  ```text
  (1.516, -0.064, 0.384)
  ```

- **Method:** It differentiates the cauchy formula.

### `conrady`

- **In plain words:** Tells you the refractive index from the three Conrady numbers of a glass.

- **Call:**

  ```python
  def conrady(lambda_: float, a: float, b: float, c: float) -> float
  ```

  The 32-bit form is `conrady_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | um | Wavelength of the light. | Finite, greater than 0. |
  | `a` | `float` | none | Conrady number `a`. | Finite. |
  | `b` | `float` | none | Conrady number `b`. | Finite. |
  | `c` | `float` | none | Conrady number `c`. | Finite. |

- **Result:** `float`: the refractive index. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: A wavelength is not finite or not above 0; a number is not finite; or the index is not finite or not above 0. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.conrady(0.5, 1.5, 0.004, 0.0001))
  ```

  Output:

  ```text
  1.5091313708498986
  ```

- **Method:** It adds a constant, a term in 1/lambda and a term in 1/lambda to the power 3.5.

### `conrady_derivatives`

- **In plain words:** Tells you the refractive index of the conrady formula and how fast it changes with the wavelength, in one call. Use it when you need the index and its slopes, for example for the group index.

- **Call:**

  ```python
  def conrady_derivatives(lambda_: float, a: float, b: float, c: float) -> tuple[float, float, float]
  ```

  The 32-bit form is `conrady_derivatives_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | um | Wavelength of the light. | Finite, greater than 0. |
  | `a` | `float` | none | Conrady number `a`. | Finite. |
  | `b` | `float` | none | Conrady number `b`. | Finite. |
  | `c` | `float` | none | Conrady number `c`. | Finite. |

- **Result:** `tuple[float, float, float]`: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit (1/um).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: A wavelength is not finite or not above 0; a number is not finite; or the index is not finite or not above 0. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.conrady_derivatives(0.5, 1.5, 0.004, 0.0001))
  ```

  Output:

  ```text
  (1.5091313708498986, -0.02391959594928933, 0.135276363543604)
  ```

- **Method:** It differentiates the conrady formula.

### `herzberger`

- **In plain words:** Tells you the refractive index from the six Herzberger numbers. Use it for formula 7 of the database.

- **Call:**

  ```python
  def herzberger(lambda_: float, c: Sequence[float]) -> float
  ```

  The 32-bit form is `herzberger_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | um | Wavelength of the light. | Finite, greater than 0. |
  | `c` | `Sequence[float]` | none | The 6 Herzberger numbers. | 6 values, all finite. |

- **Result:** `float`: the refractive index. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: A wavelength is not finite or not above 0; a coefficient is not finite; the denominator is 0; or the index is not finite or not above 0. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.herzberger(0.5, [1.5, 0.004, 0.0, 0.0, 0.0, 0.0]))
  ```

  Output:

  ```text
  1.518018018018018
  ```

- **Method:** It adds two rational terms and three power terms.

### `herzberger_derivatives`

- **In plain words:** Tells you the refractive index of the herzberger formula and how fast it changes with the wavelength, in one call. Use it when you need the index and its slopes, for example for the group index.

- **Call:**

  ```python
  def herzberger_derivatives(lambda_: float, c: Sequence[float]) -> tuple[float, float, float]
  ```

  The 32-bit form is `herzberger_derivatives_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | um | Wavelength of the light. | Finite, greater than 0. |
  | `c` | `Sequence[float]` | none | The 6 Herzberger numbers. | 6 values, all finite. |

- **Result:** `tuple[float, float, float]`: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit (1/um).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: A wavelength is not finite or not above 0; a coefficient is not finite; the denominator is 0; or the index is not finite or not above 0. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.herzberger_derivatives(0.5, [1.5, 0.004, 0.0, 0.0, 0.0, 0.0]))
  ```

  Output:

  ```text
  (1.518018018018018, -0.0811622433244055, 0.5688668946521395)
  ```

- **Method:** It differentiates the herzberger formula.

### `gas`

- **In plain words:** Tells you the refractive index of a gas at one wavelength. Use it for formula 6 of the database.

- **Call:**

  ```python
  def gas(lambda_: float, a: float, terms: Sequence[Sequence[float]]) -> float
  ```

  The 32-bit form is `gas_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | um | Wavelength of the light. | Finite, greater than 0. |
  | `a` | `float` | none | Constant term. | Finite. |
  | `terms` | `Sequence[Sequence[float]]` | none | Rows of `[strength, resonance]`. | Both finite. |

- **Result:** `float`: the refractive index. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the index is not finite or not above 0. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.gas(0.5, 0.0, [[0.0006, 0.01]]))
  ```

  Output:

  ```text
  0.9998496240601503
  ```

- **Method:** It adds one resonance term for each pair to the constant.

### `gas_derivatives`

- **In plain words:** Tells you the refractive index of the gas formula and how fast it changes with the wavelength, in one call. Use it when you need the index and its slopes, for example for the group index.

- **Call:**

  ```python
  def gas_derivatives(lambda_: float, a: float, terms: Sequence[Sequence[float]]) -> tuple[float, float, float]
  ```

  The 32-bit form is `gas_derivatives_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | um | Wavelength of the light. | Finite, greater than 0. |
  | `a` | `float` | none | Constant term. | Finite. |
  | `terms` | `Sequence[Sequence[float]]` | none | Rows of `[strength, resonance]`. | Both finite. |

- **Result:** `tuple[float, float, float]`: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit (1/um).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the index is not finite or not above 0. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.gas_derivatives(0.5, 0.0, [[0.0006, 0.01]]))
  ```

  Output:

  ```text
  (0.9998496240601503, -0.0006030112876175399, -0.0012181130271171354)
  ```

- **Method:** It differentiates the gas formula.

### `retro`

- **In plain words:** Tells you the refractive index for formula 8 of the database. Use it when a material lists four numbers for that formula.

- **Call:**

  ```python
  def retro(lambda_: float, c: Sequence[float]) -> float
  ```

  The 32-bit form is `retro_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | um | Wavelength of the light. | Finite, greater than 0. |
  | `c` | `Sequence[float]` | none | The 4 coefficients of formula 8. | 4 values, all finite. |

- **Result:** `float`: the refractive index. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; the right-hand side is 1 or more; or the result is not finite or not above 0. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.retro(0.5, [0.3, 0.01, 0.05, 0.01]))
  ```

  Output:

  ```text
  1.5425829131024433
  ```

- **Method:** It solves the Lorentz-Lorenz form for the index.

### `retro_derivatives`

- **In plain words:** Tells you the refractive index of the retro formula and how fast it changes with the wavelength, in one call. Use it when you need the index and its slopes, for example for the group index.

- **Call:**

  ```python
  def retro_derivatives(lambda_: float, c: Sequence[float]) -> tuple[float, float, float]
  ```

  The 32-bit form is `retro_derivatives_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | um | Wavelength of the light. | Finite, greater than 0. |
  | `c` | `Sequence[float]` | none | The 4 coefficients of formula 8. | 4 values, all finite. |

- **Result:** `tuple[float, float, float]`: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit (1/um).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; the right-hand side is 1 or more; or the result is not finite or not above 0. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.retro_derivatives(0.5, [0.3, 0.01, 0.05, 0.01]))
  ```

  Output:

  ```text
  (1.5425829131024433, -0.0051808570365269434, 0.24870155400958358)
  ```

- **Method:** It differentiates the retro formula.

### `exotic`

- **In plain words:** Tells you the refractive index for formula 9 of the database. Use it when a material lists six numbers for that formula.

- **Call:**

  ```python
  def exotic(lambda_: float, c: Sequence[float]) -> float
  ```

  The 32-bit form is `exotic_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | um | Wavelength of the light. | Finite, greater than 0. |
  | `c` | `Sequence[float]` | none | The 6 coefficients of formula 9. | 6 values, all finite. |

- **Result:** `float`: the refractive index. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the result is not finite or not above 0. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.exotic(0.5, [2.0, 0.01, 0.1, 0.3, 0.4, 0.5]))
  ```

  Output:

  ```text
  1.4579060998838134
  ```

- **Method:** It adds a constant, a resonance term and a ratio term, and takes the square root.

### `exotic_derivatives`

- **In plain words:** Tells you the refractive index of the exotic formula and how fast it changes with the wavelength, in one call. Use it when you need the index and its slopes, for example for the group index.

- **Call:**

  ```python
  def exotic_derivatives(lambda_: float, c: Sequence[float]) -> tuple[float, float, float]
  ```

  The 32-bit form is `exotic_derivatives_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | um | Wavelength of the light. | Finite, greater than 0. |
  | `c` | `Sequence[float]` | none | The 6 coefficients of formula 9. | 6 values, all finite. |

- **Result:** `tuple[float, float, float]`: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit (1/um).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the result is not finite or not above 0. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.exotic_derivatives(0.5, [2.0, 0.01, 0.1, 0.3, 0.4, 0.5]))
  ```

  Output:

  ```text
  (1.4579060998838134, 0.0414028032851745, 1.4951785027433144)
  ```

- **Method:** It differentiates the exotic formula.

### `evaluate`

- **In plain words:** Tells you the refractive index for any of the nine database formulas, when you know the formula number. Use it when you read the formula type from a data file.

- **Call:**

  ```python
  def evaluate(formula: int, coefficients: Sequence[float], lambda_: float) -> float
  ```

  The 32-bit form is `evaluate_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `formula` | `int` | none | Formula number. | 1 to 9. |
  | `coefficients` | `Sequence[float]` | none | The coefficients `C1`, `C2` and so on. | At most 17 values. A missing value counts as 0. |
  | `lambda_` | `float` | um | Wavelength of the light. | Finite, greater than 0. |

- **Result:** `float`: the refractive index. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): the formula number is not 1 to 9, or there are more than 17 coefficients. Give a formula number from 1 to 9 and at most 17 coefficients.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: The formula number is not 1 to 9; there are more than 17 coefficients; or the chosen formula fails for its own reasons. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.evaluate(1, [0.0, 1.0, 0.01], 0.5))
  ```

  Output:

  ```text
  1.4143550332444912
  ```

- **Method:** It sends the numbers to the function for that formula.

#### Built-in materials, data files and tables

These functions work with the 13 built-in material records, with text files that you load, and with tables.

### `material`

- **In plain words:** Gives you one of the 13 built-in material records by its place in the list. Use it to step through all records.

- **Call:**

  ```python
  def material(index: int) -> MaterialRecord | None
  ```

  The 32-bit form is `material_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `index` | `int` | none | Place in the list of built-in records. | 0 to 12. |

- **Result:** `MaterialRecord`, or `None` when no record fits. No exception is raised for that.

  **The `MaterialRecord` class** is a frozen (read-only) object. Its fields: `name` (`str`), `formula` (`int`, the formula number 1 to 9), `coefficients` (`tuple[float, ...]`, the formula numbers), `range_um` (`tuple[float, ...]`, the first and last wavelength in um) and `references` (`str`, where the data comes from).
- **Errors:**
  - None. This function never raises an error. It returns `None` for an unknown index or name.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  record = optical.material(0)
  print(record.name, record.formula, record.range_um)
  ```

  Output:

  ```text
  fused_silica 1 (0.21, 6.7)
  ```

- **Method:** It reads one place in the table of records.

### `find`

- **In plain words:** Gives you a built-in material record by its name. Use it when you know the name.

- **Call:**

  ```python
  def find(name: str) -> MaterialRecord | None
  ```

  The 32-bit form is `find_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `name` | `str` | none | Exact name of the record. | Capital letters and spaces count. |

- **Result:** `MaterialRecord`, or `None` when no record fits. No exception is raised for that.
- **Errors:**
  - None. This function never raises an error. It returns `None` for an unknown index or name.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  record = optical.find("fused_silica")
  print(record.name, record.range_um)
  print(optical.find("no such glass"))
  ```

  Output:

  ```text
  fused_silica (0.21, 6.7)
  None
  ```

- **Method:** It compares the name with the name of each record.

### `refractive_index`

- **In plain words:** Tells you the refractive index of a built-in material at one wavelength. Use it when you want a number for a known material and no setup.

- **Call:**

  ```python
  def refractive_index(material: MaterialRecord, lambda_um: float) -> float
  ```

  The 32-bit form is `refractive_index_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `material` | `MaterialRecord` | none | A record from `find` or `material`. | Not `None`. |
  | `lambda_um` | `float` | um | Wavelength of the light in vacuum. | Finite, greater than 0. |

- **Result:** `float`: the refractive index. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): the wavelength is not finite or is outside `material.range_um`. Give a wavelength inside the range of the record.
  - `NoValueError` (also an `ArithmeticError`): the formula of the record has no real value at this wavelength. Try another wavelength.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  silica = optical.find("fused_silica")
  print(f"{optical.refractive_index(silica, 0.5876):.6f}")
  ```

  Output:

  ```text
  1.458462
  ```

- **Method:** It checks the range and then runs the formula of the record.

### `interpolate_nk`

- **In plain words:** Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. Use it for measured data.

- **Call:**

  ```python
  def interpolate_nk(lambda_: float, table: Sequence[Sequence[float]]) -> Complex
  ```

  The 32-bit form is `interpolate_nk_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | um | Wavelength of the light. | Finite, greater than 0. |
  | `table` | `Sequence[Sequence[float]]` | wavelength in um | Rows of `[wavelength, n, k]`. | At least 2 rows. Wavelength above 0 and rising. `n` and `k` finite, not negative. |

- **Result:** `Complex`: `re` is `n`, `im` is `k`.

  **The `Complex` class** is a frozen object with two fields: `re` (`float`, real part) and `im` (`float`, imaginary part). Here `re` is `n` and `im` is `k`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: The wavelength is outside the table; a row breaks its rule; the table has fewer than 2 rows; or the wavelengths do not rise. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.interpolate_nk(0.5, [[0.4, 1.5, 0.0], [0.6, 1.6, 0.1]]))
  ```

  Output:

  ```text
  Complex(re=1.55, im=0.05)
  ```

- **Method:** It draws a straight line between the two rows that surround the wavelength.

### `parse_formula`

- **In plain words:** Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. Use it to load a material that is not built in.

- **Call:**

  ```python
  def parse_formula(text: str) -> FormulaEntry
  ```

  The 32-bit form is `parse_formula_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `text` | `str` | none | Text of a refractiveindex.info data file. | Formula type 1 to 9, rising wavelength range, 1 to 17 numbers. |

- **Result:** `FormulaEntry` (fields below).

  **The `FormulaEntry` class** is a frozen object. Its fields: `formula` (`int`, 1 to 9), `range_um` (`tuple[float, ...]`, first and last wavelength in um), `coefficients` (`tuple[float, ...]`, 17 values), `count` (`int`, how many are in use) and `references` (`str`).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): the text is not in the expected form or a field is missing. Correct the text of the file.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: The text is not in the expected form; a field is missing; or a number is not finite. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  text = "DATA:\n  - type: formula 1\n    wavelength_range: 0.2 2.0\n    coefficients: 0 0.7 0.01\n"
  entry = optical.parse_formula(text)
  print(entry.formula, entry.range_um, entry.count)
  ```

  Output:

  ```text
  1 (0.2, 2.0) 3
  ```

- **Method:** It reads the first formula entry with a small reader for the YAML subset of the database.

### `parse_tabulated`

- **In plain words:** Reads the text of a data file that holds a table of wavelength, `n` and `k`. Use it to load measured data for `interpolate_nk`.

- **Call:**

  ```python
  def parse_tabulated(text: str, out: MutableSequence[tuple[float, ...]]) -> int
  ```

  The 32-bit form is `parse_tabulated_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `text` | `str` | none | Text of a data file with rows of three numbers. | Rows of wavelength, `n`, `k`. Wavelengths rise. |
  | `out` | `MutableSequence[tuple[float, ...]]` | none | A list that the function fills with rows. | A list that you can change. The function adds the rows to it. |

- **Result:** `int`: the number of rows that it added to `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): the text is not in the expected form, rows are missing, wavelengths do not rise, or `out` is too small. Correct the text or the list.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  text = "DATA:\n- type: tabulated nk\n  data: |\n    0.4 1.5 0.0\n    0.6 1.6 0.1\n"
  rows = [(0.0, 0.0, 0.0)] * 4
  count = optical.parse_tabulated(text, rows)
  print(count, rows[:count])
  ```

  Output:

  ```text
  2 [(0.4, 1.5, 0.0), (0.6, 1.6, 0.1)]
  ```

- **Method:** It reads the rows in order and writes them into the space that you give.

### `kk_eps1`

- **In plain words:** Tells you the real part of the permittivity at one energy, when you have a table of the loss (the imaginary part). It uses the Kramers-Kronig relation, a link between the two parts.

- **Call:**

  ```python
  def kk_eps1(energy: float, eps_inf: float, table: Sequence[Sequence[float]]) -> float
  ```

  The 32-bit form is `kk_eps1_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `energy` | `float` | eV | Energy where you want the real permittivity. | Finite, greater than 0. |
  | `eps_inf` | `float` | none | Permittivity at very high frequency. | Finite. |
  | `table` | `Sequence[Sequence[float]]` | energy in the same unit as `energy` | Rows of `[energy, loss]`: the imaginary permittivity. | At least 2 rows. Energy above 0 and rising. Loss finite, not negative. |

- **Result:** `float`: the real part of the relative permittivity. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.kk_eps1(0.5, 1.0, [[1.0, 0.0], [2.0, 1.0], [3.0, 0.0]]))
  ```

  Output:

  ```text
  1.3626098075778499
  ```

- **Method:** It integrates the straight-line loss table with the Kramers-Kronig formula and adds `eps_inf`.

#### Models of light and electrons

These functions give the relative permittivity of a material. It is a complex number: the real part tells how much light bends, and the imaginary part tells how much light the material absorbs.

### `drude`

- **In plain words:** Tells you how a metal answers light of one frequency, in the Drude model. Use it for metals.

- **Call:**

  ```python
  def drude(omega: float, eps_inf: float, omega_p: float, gamma: float) -> Complex
  ```

  The 32-bit form is `drude_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `omega` | `float` | any one frequency unit | Frequency of the light. | Finite, greater than 0. |
  | `eps_inf` | `float` | none | Permittivity at very high frequency. | Finite. |
  | `omega_p` | `float` | same as omega | Plasma frequency. | Finite, not negative. |
  | `gamma` | `float` | same as omega | Damping. | Finite, not negative. |

- **Result:** `Complex`: the relative permittivity. `re` is the real part. `im` is the imaginary part.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: An input breaks its rule; or a result is not finite. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.drude(2.0, 1.0, 5.0, 0.1))
  ```

  Output:

  ```text
  Complex(re=-5.234413965087282, im=0.3117206982543641)
  ```

- **Method:** It subtracts the free-electron term from the high-frequency value.

### `lorentz`

- **In plain words:** Tells you how a material with bound electrons answers light of one frequency. Use it for glasses and crystals that have absorption bands.

- **Call:**

  ```python
  def lorentz(omega: float, eps_inf: float, oscillators: Sequence[Sequence[float]]) -> Complex
  ```

  The 32-bit form is `lorentz_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `omega` | `float` | any one frequency unit | Frequency of the light. | Finite, greater than 0. |
  | `eps_inf` | `float` | none | Permittivity at very high frequency. | Finite. |
  | `oscillators` | `Sequence[Sequence[float]]` | same as omega | Rows of `[strength, resonance frequency, damping]`. | Strength finite. The other two finite, not negative. |

- **Result:** `Complex`: the relative permittivity. `re` is the real part. `im` is the imaginary part.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.lorentz(2.0, 1.0, [[1.0, 3.0, 0.1]]))
  ```

  Output:

  ```text
  Complex(re=1.1996805111821087, im=0.007987220447284345)
  ```

- **Method:** It adds one resonance term for each row to the high-frequency value.

### `drude_lorentz`

- **In plain words:** Tells you how a metal answers light of one frequency, with free electrons and bound electrons together. Use it for metals with absorption bands.

- **Call:**

  ```python
  def drude_lorentz(omega: float, omega_p: float, f0: float, gamma0: float, oscillators: Sequence[Sequence[float]]) -> Complex
  ```

  The 32-bit form is `drude_lorentz_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `omega` | `float` | any one frequency unit | Frequency of the light. | Finite, greater than 0. |
  | `omega_p` | `float` | same as omega | Plasma frequency. | Finite, not negative. |
  | `f0` | `float` | none | Strength of the free-electron term. | Finite, not negative. |
  | `gamma0` | `float` | same as omega | Damping of the free-electron term. | Finite, not negative. |
  | `oscillators` | `Sequence[Sequence[float]]` | same as omega | Rows of `[strength, resonance frequency, damping]`. | Strength finite. The other two finite, not negative. |

- **Result:** `Complex`: the relative permittivity. `re` is the real part. `im` is the imaginary part.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.drude_lorentz(2.0, 5.0, 0.8, 0.1, [[1.0, 3.0, 0.1]]))
  ```

  Output:

  ```text
  Complex(re=1.00448160748289, im=0.4490570697855999)
  ```

- **Method:** It follows the model of Rakic and others: a free-electron term plus one bound term for each row.

### `brendel_bormann`

- **In plain words:** Tells you how a metal answers light of one frequency, when its absorption bands are wide and smooth. Use it when narrow Lorentz bands fit badly.

- **Call:**

  ```python
  def brendel_bormann(omega: float, omega_p: float, f0: float, gamma0: float, oscillators: Sequence[Sequence[float]]) -> Complex
  ```

  The 32-bit form is `brendel_bormann_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `omega` | `float` | any one frequency unit | Frequency of the light. | Finite, greater than 0. |
  | `omega_p` | `float` | same as omega | Plasma frequency. | Finite, not negative. |
  | `f0` | `float` | none | Strength of the free-electron term. | Finite, not negative. |
  | `gamma0` | `float` | same as omega | Damping of the free-electron term. | Finite, not negative. |
  | `oscillators` | `Sequence[Sequence[float]]` | same as omega | Rows of `[strength, resonance frequency, damping, width]`. | Strength finite. Resonance and damping not negative. Width greater than 0. |

- **Result:** `Complex`: the relative permittivity. `re` is the real part. `im` is the imaginary part.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: An input breaks its rule; or a part of the result is not finite. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.brendel_bormann(2.0, 5.0, 0.8, 0.1, [[1.0, 3.0, 0.1, 0.5]]))
  ```

  Output:

  ```text
  Complex(re=2.390514965136288, im=2.5470492800317936)
  ```

- **Method:** It averages many Lorentz bands with a Gaussian spread, using the Faddeeva function.

### `tauc_lorentz`

- **In plain words:** Tells you how a gapped material, such as an amorphous semiconductor, answers light of one photon energy. The material does not absorb at or below its band gap.

- **Call:**

  ```python
  def tauc_lorentz(energy: float, eps_inf: float, a: float, e0: float, c: float, eg: float) -> Complex
  ```

  The 32-bit form is `tauc_lorentz_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `energy` | `float` | eV | Photon energy. | Finite, greater than 0. |
  | `eps_inf` | `float` | none | Permittivity at very high frequency. | Finite. |
  | `a` | `float` | eV | Strength of the absorption. | Finite, not negative. |
  | `e0` | `float` | eV | Peak energy. | Finite, greater than 0. |
  | `c` | `float` | eV | Width of the peak. | Finite, greater than 0, less than 2 * `e0`. |
  | `eg` | `float` | eV | Band gap. There is no absorption at or below it. | Finite, not negative. |

- **Result:** `Complex` with the fields `re` (real part, `float`) and `im` (imaginary part, `float`).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.tauc_lorentz(3.0, 1.0, 100.0, 4.0, 1.0, 1.5))
  ```

  Output:

  ```text
  Complex(re=20.25443102734679, im=5.172413793103448)
  ```

- **Method:** It uses the Tauc-Lorentz model of Jellison and Modine.

#### Conversions of optical numbers

These functions change one optical quantity into another.

### `nk_from_permittivity`

- **In plain words:** Turns a relative permittivity into the refractive index `n` and the absorption number `k`. Use it after a model of light and electrons.

- **Call:**

  ```python
  def nk_from_permittivity(eps: Complex) -> Complex
  ```

  The 32-bit form is `nk_from_permittivity_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `eps` | `Complex` | none | Relative permittivity. | Real part finite. Imaginary part finite, not negative. |

- **Result:** `Complex`: `re` is `n`, `im` is `k`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: A part of the input breaks its rule; or a part of the result is not finite. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  eps = optical.Complex(2.0, 0.5)
  print(optical.nk_from_permittivity(eps))
  ```

  Output:

  ```text
  Complex(re=1.425053124063947, im=0.17543205637629383)
  ```

- **Method:** It takes the complex square root of the permittivity.

### `permittivity_from_nk`

- **In plain words:** Turns a refractive index `n` and an absorption number `k` into a relative permittivity. Use it to go from measured data to a model.

- **Call:**

  ```python
  def permittivity_from_nk(n: float, k: float) -> Complex
  ```

  The 32-bit form is `permittivity_from_nk_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `float` | none | Refractive index. | Finite, greater than 0. |
  | `k` | `float` | none | Extinction coefficient. | Finite, not negative. |

- **Result:** `Complex`: the relative permittivity. `re` is the real part. `im` is the imaginary part.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: An input breaks its rule; or a part of the result is not finite. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.permittivity_from_nk(1.5, 0.1))
  ```

  Output:

  ```text
  Complex(re=2.2399999999999998, im=0.30000000000000004)
  ```

- **Method:** It squares the complex index `n + i k`.

### `absorption_coefficient`

- **In plain words:** Tells you how fast light fades inside a material, per unit of length. Use it when you know `k` and the wavelength.

- **Call:**

  ```python
  def absorption_coefficient(k: float, lambda_: float) -> float
  ```

  The 32-bit form is `absorption_coefficient_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `float` | none | Extinction coefficient. | Finite, not negative. |
  | `lambda_` | `float` | any unit of length | Wavelength. | Finite, greater than 0. |

- **Result:** `float`: the absorption per unit of the wavelength unit (1 / length).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: An input breaks its rule; or the result is not finite. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.absorption_coefficient(0.1, 0.5))
  ```

  Output:

  ```text
  2.5132741228718345
  ```

- **Method:** It multiplies `k` by 4 pi and divides by the wavelength.

### `extinction_coefficient`

- **In plain words:** Turns an absorption coefficient into the extinction coefficient `k`. Use it when you know how fast light fades and want `k`.

- **Call:**

  ```python
  def extinction_coefficient(alpha: float, lambda_: float) -> float
  ```

  The 32-bit form is `extinction_coefficient_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `float` | 1 / (unit of lambda_) | Absorption coefficient. | Finite, not negative. |
  | `lambda_` | `float` | any unit of length | Wavelength. | Finite, greater than 0. |

- **Result:** `float`: the extinction coefficient `k`. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.extinction_coefficient(2.5, 0.5))
  ```

  Output:

  ```text
  0.0994718394324346
  ```

- **Method:** It multiplies the absorption coefficient by the wavelength and divides by 4 pi.

### `photon_energy_ev`

- **In plain words:** Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength.

- **Call:**

  ```python
  def photon_energy_ev(lambda_um: float) -> float
  ```

  The 32-bit form is `photon_energy_ev_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_um` | `float` | um | Wavelength of the light in vacuum. | Finite, greater than 0. |

- **Result:** `float`: the energy in eV.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: The wavelength breaks its rule; or the result is not finite. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(f"{optical.photon_energy_ev(0.5):.4f}")
  ```

  Output:

  ```text
  2.4797
  ```

- **Method:** It divides a constant by the wavelength.

### `wavelength_um`

- **In plain words:** Tells you the wavelength of light in micrometres (um), when you know the photon energy.

- **Call:**

  ```python
  def wavelength_um(energy_ev: float) -> float
  ```

  The 32-bit form is `wavelength_um_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `energy_ev` | `float` | eV | Photon energy. | Finite, greater than 0. |

- **Result:** `float`: the vacuum wavelength in um.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: The energy breaks its rule; or the result is not finite. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(f"{optical.wavelength_um(2.48):.4f}")
  ```

  Output:

  ```text
  0.4999
  ```

- **Method:** It divides a constant by the energy.

### `wavenumber_per_cm`

- **In plain words:** Tells you the wavenumber of light, in waves per centimetre, when you know the wavelength in micrometres.

- **Call:**

  ```python
  def wavenumber_per_cm(lambda_um: float) -> float
  ```

  The 32-bit form is `wavenumber_per_cm_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_um` | `float` | um | Wavelength of the light in vacuum. | Finite, greater than 0. |

- **Result:** `float`: the wavenumber in 1/cm.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.wavenumber_per_cm(0.5))
  ```

  Output:

  ```text
  20000.0
  ```

- **Method:** It divides 10000 by the wavelength.

### `wavelength_from_wavenumber_um`

- **In plain words:** Tells you the wavelength in micrometres, when you know the wavenumber in waves per centimetre.

- **Call:**

  ```python
  def wavelength_from_wavenumber_um(wavenumber_per_cm: float) -> float
  ```

  The 32-bit form is `wavelength_from_wavenumber_um_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `wavenumber_per_cm` | `float` | 1/cm | Wavenumber. | Finite, greater than 0. |

- **Result:** `float`: the wavelength in um.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.wavelength_from_wavenumber_um(20000.0))
  ```

  Output:

  ```text
  0.5
  ```

- **Method:** It divides 10000 by the wavenumber.

### `frequency_thz`

- **In plain words:** Tells you the frequency of light in terahertz (THz), when you know the wavelength in micrometres.

- **Call:**

  ```python
  def frequency_thz(lambda_um: float) -> float
  ```

  The 32-bit form is `frequency_thz_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_um` | `float` | um | Wavelength of the light in vacuum. | Finite, greater than 0. |

- **Result:** `float`: the frequency in THz.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(f"{optical.frequency_thz(0.5):.2f}")
  ```

  Output:

  ```text
  599.58
  ```

- **Method:** It divides the speed of light by the wavelength.

### `wavelength_from_frequency_um`

- **In plain words:** Tells you the wavelength in micrometres, when you know the frequency in terahertz (THz).

- **Call:**

  ```python
  def wavelength_from_frequency_um(frequency_thz: float) -> float
  ```

  The 32-bit form is `wavelength_from_frequency_um_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `frequency_thz` | `float` | THz | Frequency. | Finite, greater than 0. |

- **Result:** `float`: the wavelength in um.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(f"{optical.wavelength_from_frequency_um(600.0):.4f}")
  ```

  Output:

  ```text
  0.4997
  ```

- **Method:** It divides the speed of light by the frequency.

#### Derived numbers

These functions describe how the index changes with the colour of the light. You give them the index and its derivatives from the same model.

### `group_index`

- **In plain words:** Tells you how fast a pulse of light travels in a material, as an index. Use it for short pulses and fibre timing.

- **Call:**

  ```python
  def group_index(lambda_: float, n: float, dn_dlambda: float) -> float
  ```

  The 32-bit form is `group_index_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | any unit of length | Wavelength. | Finite, greater than 0. |
  | `n` | `float` | none | Refractive index. | Finite, greater than 0. |
  | `dn_dlambda` | `float` | 1 / (unit of lambda_) | Rate of change of `n` with the wavelength. | Finite. |

- **Result:** `float`: the group index. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: An input breaks its rule; or the result is not finite. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.group_index(0.5, 1.5, -0.1))
  ```

  Output:

  ```text
  1.55
  ```

- **Method:** It subtracts the wavelength times the rate of change from the index.

### `group_velocity_dispersion`

- **In plain words:** Tells you how much a pulse of light spreads out as it travels in a material. Use it for fibre and waveguide design.

- **Call:**

  ```python
  def group_velocity_dispersion(lambda_: float, d2n_dlambda2: float) -> float
  ```

  The 32-bit form is `group_velocity_dispersion_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | any unit of length | Wavelength. | Finite, greater than 0. |
  | `d2n_dlambda2` | `float` | 1 / (unit of lambda_) squared | Second rate of change of `n`. | Finite. |

- **Result:** `float`: the group velocity dispersion.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: An input breaks its rule; or the result is not finite. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.group_velocity_dispersion(0.5, 0.2))
  ```

  Output:

  ```text
  44.270939088101954
  ```

- **Method:** It multiplies the second derivative by the wavelength cubed and divides by a multiple of the speed of light squared.

### `dispersion_parameter`

- **In plain words:** Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number).

- **Call:**

  ```python
  def dispersion_parameter(lambda_: float, d2n_dlambda2: float) -> float
  ```

  The 32-bit form is `dispersion_parameter_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_` | `float` | any unit of length | Wavelength. | Finite, greater than 0. |
  | `d2n_dlambda2` | `float` | 1 / (unit of lambda_) squared | Second rate of change of `n`. | Finite. |

- **Result:** `float`: the dispersion parameter D.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): the calculation has no real value (for example a division by 0, a root of a negative number, or a result that is not finite). Details from the library: An input breaks its rule; or the result is not finite. Change the numbers.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.dispersion_parameter(0.5, 0.2))
  ```

  Output:

  ```text
  -333.5640951981521
  ```

- **Method:** It multiplies the second derivative by the wavelength and divides by the speed of light, with a minus sign.

### `abbe_number`

- **In plain words:** Tells you how strongly a glass spreads colours. A high number means little spread. Use it to sort glasses.

- **Call:**

  ```python
  def abbe_number(n_d: float, n_f: float, n_c: float) -> float
  ```

  The 32-bit form is `abbe_number_f32` with the same arguments. It rounds the numbers to f32 and returns floats that hold the f32 result exactly.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n_d` | `float` | none | Index at the yellow d line. | Finite, greater than 0. |
  | `n_f` | `float` | none | Index at the blue F line. | Finite, greater than 0. |
  | `n_c` | `float` | none | Index at the red C line. | Finite, greater than 0. |

- **Result:** `float`: the Abbe number. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input breaks a limit in the Inputs table. Read `error.name` to find the input, then give a value inside the limit.
  - `NoValueError` (also an `ArithmeticError`): `n_f` equals `n_c`, so the number has no value. Give two different indices.
- **Example:**

  ```python
  import pyrmathmaterialsoptical as optical

  print(optical.abbe_number(1.5168, 1.5224, 1.5143))
  ```

  Output:

  ```text
  63.80246913580249
  ```

- **Method:** It divides `n_d - 1` by `n_f - n_c`.

## Errors

All calculation errors are subclasses of `MaterialsOpticalError`:

| Exception | Error kind | Also a subclass of | When |
|---|---|---|---|
| `InvalidInputError` | `INVALID_INPUT` (1) | `ValueError` | An input breaks a limit. |
| `NoValueError` | `NO_VALUE` (2) | `ArithmeticError` | The inputs are valid but the result has no value. |
| `NullPointerError` | `NULL_POINTER` (3) | `Exception` | An internal pointer was empty. It should not happen. |
| `PanicError` | `PANIC` (4) | `Exception` | The library stopped on an internal fault. |
| `UnknownError` | `UNKNOWN_ERROR` (5) | `Exception` | An error code that this version does not know. |

`LibraryNotFoundError` is a subclass of `OSError`. The package raises it at import when the native library file is missing.

An error has the attributes `status`, `kind` (`ErrorKind`), `kind_name`, `name` (the input that caused it), `reason` and `position`.

```python
import pyrmathmaterialsoptical as optical

try:
    optical.abbe_number(1.5, 1.4, 1.4)
except optical.NoValueError as error:
    print(error.status, error.kind_name, error.reason)
    print(
        isinstance(error, ArithmeticError),
        isinstance(error, optical.MaterialsOpticalError),
    )
try:
    optical.sellmeier(-1.0, 1.0, [[1.0, 0.01]])
except ValueError as error:
    print(type(error).__name__, error.kind, error.name, error.position, error.reason)
```

Output:

```text
2 no_value n_f equals n_c: the Abbe number has no value
True True
InvalidInputError 1 lambda 0 must be finite and greater than 0
```

Read more in the [Python document](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/python.md).

## Number types

Keep the same function name and choose the numbers that you pass:

- Python `float` inputs use the existing 64-bit calculation and return the same bits.
- All real inputs of type `numpy.float32` use the 32-bit calculation. The package does not
  import NumPy. The existing `_f32` names also accept Python floats and return Python floats
  that hold the 32-bit result exactly.
- Python `int` and `fractions.Fraction` inputs use the ratio form where the C binding has it.
  Exact results are `Fraction` values; other results are floats.
- A float beside an integer or fraction selects the plain calculation. Each integer must fit
  exactly in a float. For a rounded ratio calculation, both numerator and denominator must
  fit exactly in a float. A ratio sent to C must fit signed 64-bit integers.
- `bool` is refused in real arguments. `Fraction(1, 0)` raises `ZeroDivisionError` before a call.
  A value outside the range of 32-bit floats raises an input or result error in a 32-bit call.
- Coefficient rows are sequences of rows; text arguments are strings.

```python
import pyrmathmaterialsoptical as optical
from fractions import Fraction

print(optical.wavenumber_per_cm(2.0))
print(optical.wavenumber_per_cm_f32(2.0))
print(optical.wavenumber_per_cm(2))
print(optical.wavenumber_per_cm(Fraction(2, 3)))
```

Output:

```text
5000.0
5000.0
5000
15000
```

If NumPy is already in your program, `optical.wavenumber_per_cm(numpy.float32(2))`
returns `5000.0` through the same 32-bit calculation.

The ratio and integer forms are absent for `group_index` and `nk_from_permittivity`
because the number-form table provides no scalar ratio form. Text parsing (`parse_formula`,
`parse_tabulated`) and lookup (`material`, `find`) have no real inputs to dispatch.
Their existing explicit precision names remain available.

The following bindings have no ratio or integer form: `brendel_bormann`, `cauchy`,
`herzberger`, `cauchy_derivatives`, `conrady_derivatives`, `herzberger_derivatives`,
`gas`, `retro`, `exotic`, `gas_derivatives`, `retro_derivatives`, `exotic_derivatives`,
`evaluate`, `refractive_index`, `permittivity_from_nk`, `drude`, `lorentz`, `drude_lorentz`,
`tauc_lorentz`, `polynomial`, `formula4`, `polynomial_derivatives`, `formula4_derivatives`,
`sellmeier`, `sellmeier2`, `sellmeier_derivatives`, `interpolate_nk`, `kk_eps1`.
These take or return lists, structures or arrays. Their present C binding has no ratio storage
for these values; converting them in the core library would need allocation.
They retain plain and 32-bit forms. Functions outside the Python API, including batch operations,
are not added by number-type dispatch.

## Accuracy

Each function was compared with reference values that have 200-bit precision (from the mpmath library), with a second form of the formula, and with NumPy and SciPy results.
A float result passes when `|y - o| <= k * (eps * scale + tiny)`, with a scale and a bound for each row.
At the same precision, the Python results have the same bits as the Rust core.
The [validation report](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/validation-report.json) gives the worst error for each function and type, in the unit of this bound.
These checks compare the code with the formulas. They do not show the experimental accuracy of a material fit.

The batch functions are in the Rust library only.
Not in this language: absorption_coefficient_batch, photon_energy_ev_batch, batch_kernel
## Uncertain values

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/guide/numbers-with-an-uncertainty.md) explains warnings, correlated inputs and the limits of the method.

This section is for readers who measure their inputs. The calls above do not change. A plain number gives the same result, the same type and the same error as before. The library does not import an uncertainty package.

You bring your own class for a number with an uncertainty. An object with the attributes `nominal` and `std_dev` counts as measured. Your own `+`, `-` and `*` build the result. A method `covariance(other)` is optional. It tells the library that two inputs are correlated. The same object used in two inputs counts as fully correlated.

A plain call and an uncertain call, side by side:

```python
import pyrmathmaterialsoptical as om

# A plain call.
om.group_index(0.8, 1.5, -0.1)
# The same call with a measured wavelength. `wavelength` is your own object.
om.group_index(wavelength, 1.5, -0.1)
```

The second call gives a value of your class. Its `nominal` is the plain result. Its `std_dev` follows from the slope of the function at the inputs. A function with more than one output gives a `Complex` or a triple that has an `unavailable` dict. A field with no usable uncertainty is `None`, and the dict gives the reason. Subtract two results that use the same input, and the correlation stays. An input near a limit gives a `NearLimitWarning` that names the input. An input that C rejects gives the usual error class with the input name. A result with no usable uncertainty at all raises `UnavailableError`. Arrays do not take measured numbers: call the function once for each value.

## Release notes

Newest first. The [full list](https://github.com/ricemath/ricemath-materials-optical/blob/main/CHANGELOG.md) is in CHANGELOG.md.

- **Python 0.1.2 (2026-12-14):** New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- **Python 0.1.1 (2026-12-13):** first release of `pyrmathmaterialsoptical` on PyPI. It has the same version number as the Rust core.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-materials-optical/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
