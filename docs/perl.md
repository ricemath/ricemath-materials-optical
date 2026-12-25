# Math::RiceMath::MaterialsOptical, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-materials-optical/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#vb)

This library calculates how light moves through glass, crystal, gas and metal. It answers one question: how much does a material bend, slow down and absorb light of a given colour? An optical engineer needs this answer to design a lens, a coating or a fibre. A materials scientist needs it to compare a new material with a known one. You give the library a wavelength, which is the colour of the light, and the data of a material. The library gives back the refractive index, the number that tells how much the material bends light. For example, you can ask for the index of a built-in glass at 0.55 micrometres, which is green light. The library has 13 built-in materials, and it reads data files from the open refractiveindex.info database.

## Install

`Math::RiceMath::MaterialsOptical` version 0.1.1 is on CPAN: [https://metacpan.org/pod/Math::RiceMath::MaterialsOptical](https://metacpan.org/pod/Math::RiceMath::MaterialsOptical). Install it with cpanm:

```sh
cpanm Math::RiceMath::MaterialsOptical
```

The module needs the C library. Download a prebuilt library from the [releases page](https://github.com/ricemath/ricemath-materials-optical/releases), then set `RICEMATH_MATOPTICAL_LIB` to its full path. Or build it from source with the steps below.

1. Download a prebuilt C library from the releases page: [https://github.com/ricemath/ricemath-materials-optical/releases](https://github.com/ricemath/ricemath-materials-optical/releases). Set `RICEMATH_MATOPTICAL_LIB` to the full path of the file. Or install the library in a system folder.
2. Build the library from source. The steps are below.

- **Perl:** version 5.20 or later.

- **Platforms:** Linux and macOS. The loader does not find a library on Windows.

- **Perl modules:** `FFI::Platypus` (version 2.00 or later) and `FFI::Platypus::Buffer`. The tests also need `Test2::V0`.

- **Rust:** Cargo builds the C library that the module calls. The Perl distribution has no native code of its own.

Check that Perl finds the modules:

```sh
perl -MFFI::Platypus -MFFI::Platypus::Buffer -MTest2::V0 -e 'FFI::Platypus->VERSION(2.00)'
```

A `Can't locate` message means that a module is missing. Install it in the same Perl, or add its folder to `PERL5LIB`.

Build the C library from the repository root:

```sh
cargo build --release -p ricemath-materials-optical-capi
```

The module finds `target/release/libricemath_materials_optical_capi.so` (Linux) or the `.dylib` file (macOS) in the checkout. To use another library file, set its path before the first call:

```sh
export RICEMATH_MATERIALS_OPTICAL_LIB="$PWD/target/release/libricemath_materials_optical_capi.so"
```

A path that you set must exist. If it does not, the module throws `Math::RiceMath::MaterialsOptical::Error::LibraryNotFound`. The module loads the library at the first function call.

Import the functions that you need. The module exports nothing by default:

```perl
use Math::RiceMath::MaterialsOptical qw(sellmeier);
```

Run a script from the repository root with `perl -I perl/lib script.pl`.

## Quick start

This program gets five results. It is [perl/examples/example.pl](https://github.com/ricemath/ricemath-materials-optical/blob/main/perl/examples/example.pl). The numbers are test numbers, not a material fit. Wavelengths are in micrometres (um). The last lines of the program show an error.

```perl
#!/usr/bin/env perl
# Copyright (c) 2026 Kevin J. Rice
use strict;
use warnings;
use Carp                             qw(croak);
use Math::RiceMath::MaterialsOptical qw(
    sellmeier cauchy permittivity_from_nk photon_energy_ev group_index
);

# Test coefficients, not a material fit; wavelengths are in micrometres.
printf "sellmeier n = %.6f\n", sellmeier( 2, 0, [ 1.25, 1 ] );
printf "cauchy n = %.6f\n",    cauchy( 2, 1.5, [ 0.04, -2 ] );
my $eps = permittivity_from_nk( 1.5, 0.1 );
printf "permittivity = %.6f + %.6fi\n", $eps->{re}, $eps->{im};
printf "photon energy = %.6f eV\n",     photon_energy_ev(0.5);
printf "group index = %.6f\n",          group_index( 2, 1.5, -0.01 );

my $ok = eval { photon_energy_ev(0); 1 };
if ( !$ok ) {
    my $error = $@;
    croak $error
        if !ref $error || !$error->isa('Math::RiceMath::MaterialsOptical::Error::InvalidInput');
    printf "error = %s (%s)\n", $error->kind_name, $error->field;
}
```

<!-- expected output of perl/examples/example.pl -->
```text
sellmeier n = 1.632993
cauchy n = 1.510000
permittivity = 2.240000 + 0.300000i
photon energy = 2.479684 eV
group index = 1.520000
error = invalid_input (lambda_um)
```

This shorter program shows an error. `photon_energy_ev` needs a wavelength above 0. A wavelength of 0 makes the library throw an exception. `eval` catches it:

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(photon_energy_ev);

my $energy = eval { photon_energy_ev(0) };
if ( my $error = $@ ) {
    print "kind: ", $error->kind_name, "\n";
    print "field: ", $error->field, "\n";
    print "reason: $error\n";
}
```

```text
kind: invalid_input
field: lambda_um
```

## Functions

Each function has a section below. Click a name to go to it. Every function also has an `_f32` form with the same arguments (see [Number types](#number-types)). The list at the end of this part names the other exports that have no section.

- [`brendel_bormann`](#brendel_bormann): Tells you how a metal answers light of one frequency, when its absorption bands are wide and smooth.
- [`cauchy`](#cauchy): Tells you the refractive index from a Cauchy power series.
- [`conrady`](#conrady): Tells you the refractive index from the three Conrady numbers of a glass.
- [`herzberger`](#herzberger): Tells you the refractive index from the six Herzberger numbers.
- [`abbe_number`](#abbe_number): Tells you how strongly a glass spreads colours.
- [`dispersion_parameter`](#dispersion_parameter): Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number).
- [`group_index`](#group_index): Tells you how fast a pulse of light travels in a material, as an index.
- [`group_velocity_dispersion`](#group_velocity_dispersion): Tells you how much a pulse of light spreads out as it travels in a material.
- [`exotic`](#exotic): Tells you the refractive index for formula 9 of the database.
- [`gas`](#gas): Tells you the refractive index of a gas at one wavelength.
- [`retro`](#retro): Tells you the refractive index for formula 8 of the database.
- [`evaluate`](#evaluate): Tells you the refractive index for any of the nine database formulas, when you know the formula number.
- [`parse_formula`](#parse_formula): Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers.
- [`parse_tabulated`](#parse_tabulated): Reads the text of a data file that holds a table of wavelength, `n` and `k`.
- [`find`](#find): Gives you a built-in material record by its name.
- [`material`](#material): Gives you one of the 13 built-in material records by its place in the list.
- [`refractive_index`](#refractive_index): Tells you the refractive index of a built-in material at one wavelength.
- [`absorption_coefficient`](#absorption_coefficient): Tells you how fast light fades inside a material, per unit of length.
- [`nk_from_permittivity`](#nk_from_permittivity): Turns a relative permittivity into the refractive index `n` and the absorption number `k`.
- [`permittivity_from_nk`](#permittivity_from_nk): Turns a refractive index `n` and an absorption number `k` into a relative permittivity.
- [`photon_energy_ev`](#photon_energy_ev): Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength.
- [`wavelength_um`](#wavelength_um): Tells you the wavelength of light in micrometres (um), when you know the photon energy.
- [`drude`](#drude): Tells you how a metal answers light of one frequency, in the Drude model.
- [`drude_lorentz`](#drude_lorentz): Tells you how a metal answers light of one frequency, with free electrons and bound electrons together.
- [`lorentz`](#lorentz): Tells you how a material with bound electrons answers light of one frequency.
- [`formula4`](#formula4): Tells you the refractive index for formula 4 of the database.
- [`polynomial`](#polynomial): Tells you the refractive index when the material is given as a power series.
- [`sellmeier`](#sellmeier): Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers.
- [`sellmeier_derivatives`](#sellmeier_derivatives): Tells you the refractive index and how fast it changes with the wavelength, in one call.
- [`sellmeier2`](#sellmeier2): Tells you the refractive index at one wavelength for the second Sellmeier form.
- [`interpolate_nk`](#interpolate_nk): Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values.

The next table lists every name that the module exports, with its arguments in order. Arguments are positional. A slice is a **flat array reference**: `[b1, c1, b2, c2]` holds two `[b, c]` pairs. In the argument column, `*N` means a flat array reference whose length is a multiple of N, and `=N` means exactly N values. `eps` is a hash reference with `re` and `im`. Text is UTF-8.

| Functions (f64 / f32) | Arguments in order | Result |
|---|---|---|
| `brendel_bormann`, `brendel_bormann_f32` | `omega omega_p f0 gamma0 oscillators*4` | Hash reference `{ re, im }` |
| `cauchy`, `cauchy_f32` | `lambda a terms*2` | Number |
| `conrady`, `conrady_f32` | `lambda a b c` | Number |
| `herzberger`, `herzberger_f32` | `lambda c=6` | Number |
| `cauchy_derivatives`, `cauchy_derivatives_f32` | `lambda a terms*2` | Array reference `[n, dn, d2n]` |
| `conrady_derivatives`, `conrady_derivatives_f32` | `lambda a b c` | Array reference `[n, dn, d2n]` |
| `herzberger_derivatives`, `herzberger_derivatives_f32` | `lambda c=6` | Array reference `[n, dn, d2n]` |
| `group_index`, `group_index_f32` | `lambda n dn_dlambda` | Number |
| `group_velocity_dispersion`, `group_velocity_dispersion_f32` | `lambda d2n_dlambda2` | Number |
| `dispersion_parameter`, `dispersion_parameter_f32` | `lambda d2n_dlambda2` | Number |
| `abbe_number`, `abbe_number_f32` | `n_d n_f n_c` | Number |
| `gas`, `gas_f32` | `lambda a terms*2` | Number |
| `retro`, `retro_f32` | `lambda c=4` | Number |
| `exotic`, `exotic_f32` | `lambda c=6` | Number |
| `gas_derivatives`, `gas_derivatives_f32` | `lambda a terms*2` | Array reference `[n, dn, d2n]` |
| `retro_derivatives`, `retro_derivatives_f32` | `lambda c=4` | Array reference `[n, dn, d2n]` |
| `exotic_derivatives`, `exotic_derivatives_f32` | `lambda c=6` | Array reference `[n, dn, d2n]` |
| `parse_formula`, `parse_formula_f32` | `text` | Formula hash reference |
| `parse_tabulated`, `parse_tabulated_f32` | `text out` | Array reference of `[wavelength, n, k]` rows |
| `nk_from_permittivity`, `nk_from_permittivity_f32` | `eps` | Hash reference `{ re, im }` |
| `permittivity_from_nk`, `permittivity_from_nk_f32` | `n k` | Hash reference `{ re, im }` |
| `absorption_coefficient`, `absorption_coefficient_f32` | `k lambda` | Number |
| `photon_energy_ev`, `photon_energy_ev_f32` | `lambda_um` | Number |
| `wavelength_um`, `wavelength_um_f32` | `energy_ev` | Number |
| `extinction_coefficient`, `extinction_coefficient_f32` | `alpha lambda` | Number |
| `wavenumber_per_cm`, `wavenumber_per_cm_f32` | `lambda_um` | Number |
| `wavelength_from_wavenumber_um`, `wavelength_from_wavenumber_um_f32` | `wavenumber_per_cm` | Number |
| `frequency_thz`, `frequency_thz_f32` | `lambda_um` | Number |
| `wavelength_from_frequency_um`, `wavelength_from_frequency_um_f32` | `frequency_thz` | Number |
| `drude`, `drude_f32` | `omega eps_inf omega_p gamma` | Hash reference `{ re, im }` |
| `tauc_lorentz`, `tauc_lorentz_f32` | `energy eps_inf a e0 c eg` | Hash reference `{ re, im }` |
| `lorentz`, `lorentz_f32` | `omega eps_inf oscillators*3` | Hash reference `{ re, im }` |
| `drude_lorentz`, `drude_lorentz_f32` | `omega omega_p f0 gamma0 oscillators*3` | Hash reference `{ re, im }` |
| `polynomial`, `polynomial_f32` | `lambda a terms*2` | Number |
| `polynomial_derivatives`, `polynomial_derivatives_f32` | `lambda a terms*2` | Array reference `[n, dn, d2n]` |
| `sellmeier`, `sellmeier_f32` | `lambda a terms*2` | Number |
| `sellmeier2`, `sellmeier2_f32` | `lambda a terms*2` | Number |
| `sellmeier_derivatives`, `sellmeier_derivatives_f32` | `lambda a terms*2` | Array reference `[n, dn, d2n]` |
| `formula4`, `formula4_f32` | `lambda c=17` | Number |
| `formula4_derivatives`, `formula4_derivatives_f32` | `lambda c=17` | Array reference `[n, dn, d2n]` |
| `evaluate`, `evaluate_f32` | `formula coefficients*1 lambda` | Number |
| `material`, `material_f32` | `index` | Material hash reference or `undef` |
| `find`, `find_f32` | `text` | Material hash reference or `undef` |
| `refractive_index`, `refractive_index_f32` | `material lambda_um` | Number |
| `interpolate_nk`, `interpolate_nk_f32` | `lambda table*3` | Hash reference `{ re, im }` |
| `kk_eps1`, `kk_eps1_f32` | `energy eps_inf table*2` | Number |

A function whose name ends in `_derivatives` returns the array reference `[n, dn/dlambda, d2n/dlambda2]`: the index, its first slope and its second slope. The functions `tauc_lorentz`, `extinction_coefficient`, `wavenumber_per_cm`, `wavelength_from_wavenumber_um`, `frequency_thz`, `wavelength_from_frequency_um` and `kk_eps1` are in the table and have no section of their own. The `_derivatives` functions other than `sellmeier_derivatives` follow the same rules as their base function.

### `brendel_bormann`

- **In plain words:** Tells you how a metal answers light of one frequency, when its absorption bands are wide and smooth. Use it when narrow Lorentz bands fit badly.

- **Call:** `Math::RiceMath::MaterialsOptical::brendel_bormann( $omega, $omega_p, $f0, $gamma0, $oscillators )`, or `brendel_bormann( $omega, $omega_p, $f0, $gamma0, $oscillators )` after the import `use Math::RiceMath::MaterialsOptical qw(brendel_bormann);`. The single precision form is `brendel_bormann_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `omega` | Number | one frequency unit | the frequency | Finite and greater than 0 |
  | `omega_p` | Number | same frequency unit | the plasma frequency | Finite, not negative |
  | `f0` | Number | none | the strength of the free-electron term | Finite, not negative |
  | `gamma0` | Number | same frequency unit | the damping of that term | Finite, not negative |
  | `oscillators` | Array reference (flat) | formula units | rows of `[strength, resonance frequency, damping, width]` | The strength is finite. The resonance and the damping are not negative. The width is above 0 |

- **Result:** Hash reference `{ re, im }`. The complex relative permittivity. `re` is the real part. `im` is the imaginary part.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: An input breaks its rule; or a part of the result is not finite. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(brendel_bormann);

my $eps = brendel_bormann( 2, 9, 0.5, 0.1, [ 0.5, 3, 0.1, 0.2 ] );
printf "re = %.6f, im = %.6f\n", $eps->{re}, $eps->{im};
```

```text
re = -0.554864, im = 0.895250
```

- **Method:** It averages many Lorentz bands with a Gaussian spread, using the Faddeeva function.

- **Single precision:** `brendel_bormann_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `cauchy`

- **In plain words:** Tells you the refractive index from a Cauchy power series. Use it for formula 5 of the database.

- **Call:** `Math::RiceMath::MaterialsOptical::cauchy( $lambda, $a, $terms )`, or `cauchy( $lambda, $a, $terms )` after the import `use Math::RiceMath::MaterialsOptical qw(cauchy);`. The single precision form is `cauchy_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | Number | um | the wavelength of the light, in micrometres (um) | Finite and greater than 0 |
  | `a` | Number | none | the constant term | Any finite number |
  | `terms` | Array reference (flat) | formula units | a list of `[coefficient, power]` pairs | Both are finite |

- **Result:** Number. The refractive index, a number without a unit.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: A wavelength is not finite or not above 0; a coefficient is not finite; or the index is not finite or not above 0. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(cauchy);

my $n = cauchy( 2, 1.5, [ 0.04, -2 ] );
printf "n = %.6f\n", $n;
```

```text
n = 1.510000
```

- **Method:** It adds each coefficient times the wavelength to its power.

- **Single precision:** `cauchy_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `conrady`

- **In plain words:** Tells you the refractive index from the three Conrady numbers of a glass.

- **Call:** `Math::RiceMath::MaterialsOptical::conrady( $lambda, $a, $b, $c )`, or `conrady( $lambda, $a, $b, $c )` after the import `use Math::RiceMath::MaterialsOptical qw(conrady);`. The single precision form is `conrady_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | Number | um | the wavelength of the light, in micrometres (um) | Finite and greater than 0 |
  | `a` | Number | none | the three Conrady numbers | Each is finite |
  | `b` | Number | none | the three Conrady numbers | Each is finite |
  | `c` | Number | none | the three Conrady numbers | Each is finite |

- **Result:** Number. The refractive index, a number without a unit.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: A wavelength is not finite or not above 0; a number is not finite; or the index is not finite or not above 0. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(conrady);

my $n = conrady( 2, 1.5, 0.04, 0.001 );
printf "n = %.6f\n", $n;
```

```text
n = 1.520088
```

- **Method:** It adds a constant, a term in 1/lambda and a term in 1/lambda to the power 3.5.

- **Single precision:** `conrady_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `herzberger`

- **In plain words:** Tells you the refractive index from the six Herzberger numbers. Use it for formula 7 of the database.

- **Call:** `Math::RiceMath::MaterialsOptical::herzberger( $lambda, $c )`, or `herzberger( $lambda, $c )` after the import `use Math::RiceMath::MaterialsOptical qw(herzberger);`. The single precision form is `herzberger_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | Number | um | the wavelength of the light, in micrometres (um) | Finite and greater than 0 |
  | `c` | Array reference (flat) | formula units | 6 coefficients | Each is finite |

- **Result:** Number. The refractive index, a number without a unit.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: A wavelength is not finite or not above 0; a coefficient is not finite; the denominator is 0; or the index is not finite or not above 0. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(herzberger);

my $n = herzberger( 2, [ 1.5, 0.01, 0.001, 0.0001, 0, 0 ] );
printf "n = %.6f\n", $n;
```

```text
n = 1.502981
```

- **Method:** It adds two rational terms and three power terms.

- **Single precision:** `herzberger_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `abbe_number`

- **In plain words:** Tells you how strongly a glass spreads colours. A high number means little spread. Use it to sort glasses.

- **Call:** `Math::RiceMath::MaterialsOptical::abbe_number( $n_d, $n_f, $n_c )`, or `abbe_number( $n_d, $n_f, $n_c )` after the import `use Math::RiceMath::MaterialsOptical qw(abbe_number);`. The single precision form is `abbe_number_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n_d` | Number | none | the index at the yellow d line | Finite and greater than 0 |
  | `n_f` | Number | none | the index at the blue F line | Finite and greater than 0 |
  | `n_c` | Number | none | the index at the red C line | Finite and greater than 0 |

- **Result:** Number. The Abbe number, no unit.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: An input breaks its rule; `n_f` equals `n_c`; or the result is not finite. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(abbe_number);

my $v = abbe_number( 1.5168, 1.5224, 1.5143 );
printf "Abbe number = %.6f\n", $v;
```

```text
Abbe number = 63.802469
```

- **Method:** It divides `n_d - 1` by `n_f - n_c`.

---

- **Single precision:** `abbe_number_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `dispersion_parameter`

- **In plain words:** Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number).

- **Call:** `Math::RiceMath::MaterialsOptical::dispersion_parameter( $lambda, $d2n_dlambda2 )`, or `dispersion_parameter( $lambda, $d2n_dlambda2 )` after the import `use Math::RiceMath::MaterialsOptical qw(dispersion_parameter);`. The single precision form is `dispersion_parameter_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | Number | any length unit | the wavelength | Finite and greater than 0 |
  | `d2n_dlambda2` | Number | 1 / wavelength unit squared | the second rate of change of `n` with the wavelength | Finite |

- **Result:** Number. The dispersion parameter.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: An input breaks its rule; or the result is not finite. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(dispersion_parameter);

my $d = dispersion_parameter( 2, 0.01 );
printf "D = %.6f ps/(nm km)\n", $d;
```

```text
D = -66.712819 ps/(nm km)
```

- **Method:** It multiplies the second derivative by the wavelength and divides by the speed of light, with a minus sign.

- **Single precision:** `dispersion_parameter_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `group_index`

- **In plain words:** Tells you how fast a pulse of light travels in a material, as an index. Use it for short pulses and fibre timing.

- **Call:** `Math::RiceMath::MaterialsOptical::group_index( $lambda, $n, $dn_dlambda )`, or `group_index( $lambda, $n, $dn_dlambda )` after the import `use Math::RiceMath::MaterialsOptical qw(group_index);`. The single precision form is `group_index_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | Number | any length unit | the wavelength | Finite and greater than 0 |
  | `n` | Number | none | the refractive index | Finite and greater than 0 |
  | `dn_dlambda` | Number | 1 / wavelength unit | the rate of change of `n` with the wavelength | Finite. It uses the inverse of the wavelength unit |

- **Result:** Number. The group index, no unit.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: An input breaks its rule; or the result is not finite. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(group_index);

my $ng = group_index( 2, 1.5, -0.01 );
printf "group index = %.6f\n", $ng;
```

```text
group index = 1.520000
```

- **Method:** It subtracts the wavelength times the rate of change from the index.

- **Single precision:** `group_index_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `group_velocity_dispersion`

- **In plain words:** Tells you how much a pulse of light spreads out as it travels in a material. Use it for fibre and waveguide design.

- **Call:** `Math::RiceMath::MaterialsOptical::group_velocity_dispersion( $lambda, $d2n_dlambda2 )`, or `group_velocity_dispersion( $lambda, $d2n_dlambda2 )` after the import `use Math::RiceMath::MaterialsOptical qw(group_velocity_dispersion);`. The single precision form is `group_velocity_dispersion_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | Number | any length unit | the wavelength | Finite and greater than 0 |
  | `d2n_dlambda2` | Number | 1 / wavelength unit squared | the second rate of change of `n` with the wavelength | Finite |

- **Result:** Number. The group velocity dispersion.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: An input breaks its rule; or the result is not finite. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(group_velocity_dispersion);

my $g = group_velocity_dispersion( 2, 0.01 );
printf "GVD = %.6f ps^2/km\n", $g;
```

```text
GVD = 141.667005 ps^2/km
```

- **Method:** It multiplies the second derivative by the wavelength cubed and divides by a multiple of the speed of light squared.

- **Single precision:** `group_velocity_dispersion_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `exotic`

- **In plain words:** Tells you the refractive index for formula 9 of the database. Use it when a material lists six numbers for that formula.

- **Call:** `Math::RiceMath::MaterialsOptical::exotic( $lambda, $c )`, or `exotic( $lambda, $c )` after the import `use Math::RiceMath::MaterialsOptical qw(exotic);`. The single precision form is `exotic_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | Number | um | the wavelength of the light, in micrometres (um) | Finite and greater than 0 |
  | `c` | Array reference (flat) | formula units | 6 coefficients | Each is finite |

- **Result:** Number. The refractive index, a number without a unit.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the result is not finite or not above 0. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(exotic);

my $n = exotic( 2, [ 1.5, 0.01, 0.1, 0, 0, 0 ] );
printf "n = %.6f\n", $n;
```

```text
n = 1.225791
```

- **Method:** It adds a constant, a resonance term and a ratio term, and takes the square root.

- **Single precision:** `exotic_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `gas`

- **In plain words:** Tells you the refractive index of a gas at one wavelength. Use it for formula 6 of the database.

- **Call:** `Math::RiceMath::MaterialsOptical::gas( $lambda, $a, $terms )`, or `gas( $lambda, $a, $terms )` after the import `use Math::RiceMath::MaterialsOptical qw(gas);`. The single precision form is `gas_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | Number | um | the wavelength of the light, in micrometres (um) | Finite and greater than 0 |
  | `a` | Number | none | a constant offset | Any finite number |
  | `terms` | Array reference (flat) | formula units | a list of `[strength, resonance]` pairs | Both are finite |

- **Result:** Number. The refractive index, a number without a unit.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the index is not finite or not above 0. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(gas);

my $n = gas( 2, 1, [ 0.0005, 0.1 ] );
printf "n = %.6f\n", $n;
```

```text
n = 1.996667
```

- **Method:** It adds one resonance term for each pair to the constant.

- **Single precision:** `gas_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `retro`

- **In plain words:** Tells you the refractive index for formula 8 of the database. Use it when a material lists four numbers for that formula.

- **Call:** `Math::RiceMath::MaterialsOptical::retro( $lambda, $c )`, or `retro( $lambda, $c )` after the import `use Math::RiceMath::MaterialsOptical qw(retro);`. The single precision form is `retro_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | Number | um | the wavelength of the light, in micrometres (um) | Finite and greater than 0 |
  | `c` | Array reference (flat) | formula units | 4 coefficients | Each is finite |

- **Result:** Number. The refractive index, a number without a unit.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; the right-hand side is 1 or more; or the result is not finite or not above 0. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(retro);

my $n = retro( 2, [ 0.5, 0.01, 0.1, 0 ] );
printf "n = %.6f\n", $n;
```

```text
n = 2.031171
```

- **Method:** It solves the Lorentz-Lorenz form for the index.

- **Single precision:** `retro_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `evaluate`

- **In plain words:** Tells you the refractive index for any of the nine database formulas, when you know the formula number. Use it when you read the formula type from a data file.

- **Call:** `Math::RiceMath::MaterialsOptical::evaluate( $formula, $coefficients, $lambda )`, or `evaluate( $formula, $coefficients, $lambda )` after the import `use Math::RiceMath::MaterialsOptical qw(evaluate);`. The single precision form is `evaluate_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `formula` | Integer | none | the formula number, from 1 to 9 | none beyond the meaning |
  | `coefficients` | Array reference (flat) | formula units | the list `C1`, `C2` and so on | At most 17 numbers. Missing numbers count as 0 |
  | `lambda` | Number | um | the wavelength of the light, in micrometres (um) | Finite and greater than 0 |

- **Result:** Number. The refractive index, a number without a unit.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: The formula number is not 1 to 9; there are more than 17 coefficients; or the chosen formula fails for its own reasons. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(evaluate);

my $n = evaluate( 1, [ 0, 1.25, 1 ], 2 );
printf "n = %.6f\n", $n;
```

```text
n = 1.632993
```

- **Method:** It sends the numbers to the function for that formula.

- **Single precision:** `evaluate_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `parse_formula`

- **In plain words:** Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. Use it to load a material that is not built in.

- **Call:** `Math::RiceMath::MaterialsOptical::parse_formula( $text )`, or `parse_formula( $text )` after the import `use Math::RiceMath::MaterialsOptical qw(parse_formula);`. The single precision form is `parse_formula_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `text` | String | UTF-8 text | the file text | It must hold a formula entry with a type from 1 to 9, a wavelength range that rises, and 1 to 17 numbers |

- **Result:** Formula hash reference. An entry with the formula number, the range, 17 coefficients, the count and the reference. The hash has the fields `formula` (number 1 to 9), `range_um` (array reference with 2 wavelengths in um), `coefficients` (array reference with 17 numbers, padded with zeros), `count` (how many numbers the text gave) and `references` (text).

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: The text is not in the expected form; a field is missing; or a number is not finite. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(parse_formula);

my $text = "DATA:\n  - type: formula 1\n    wavelength_range: 0.2 2.0\n    coefficients: 0 1.25 1\n";
my $f    = parse_formula($text);
printf "formula %d, range %.1f to %.1f um, %d numbers: %.2f %.2f %.2f\n", $f->{formula}, @{ $f->{range_um} }, $f->{count}, @{ $f->{coefficients} }[ 0 .. 2 ];
```

```text
formula 1, range 0.2 to 2.0 um, 3 numbers: 0.00 1.25 1.00
```

- **Method:** It reads the first formula entry with a small reader for the YAML subset of the database.

- **Single precision:** `parse_formula_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `parse_tabulated`

- **In plain words:** Reads the text of a data file that holds a table of wavelength, `n` and `k`. Use it to load measured data for `interpolate_nk`.

- **Call:** `Math::RiceMath::MaterialsOptical::parse_tabulated( $text, $out )`, or `parse_tabulated( $text, $out )` after the import `use Math::RiceMath::MaterialsOptical qw(parse_tabulated);`. The single precision form is `parse_tabulated_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `text` | String | UTF-8 text | the file text with rows of three numbers | none beyond the meaning |
  | `out` | Integer | rows | a space for the rows that you give | It must be large enough |

- **Result:** Array reference of `[wavelength, n, k]` rows. The number of rows that it wrote into `out`. Each row is an array reference with the wavelength in um, `n` and `k`. The call gives no partial result when it throws.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: The text is not in the expected form; rows are missing; the wavelengths do not rise; or `out` is too small. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(parse_tabulated);

my $text = "DATA:\n  - type: tabulated nk\n    data: |\n      1.0 1.5 0.01\n      2.0 1.6 0.02\n";
my $rows = parse_tabulated( $text, 4 );
printf "%d rows, first row %.2f %.2f %.2f\n", scalar @{$rows}, @{ $rows->[0] };
```

```text
2 rows, first row 1.00 1.50 0.01
```

- **Method:** It reads the rows in order and writes them into the space that you give.

- **Single precision:** `parse_tabulated_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `find`

- **In plain words:** Gives you a built-in material record by its name. Use it when you know the name.

- **Call:** `Math::RiceMath::MaterialsOptical::find( $text )`, or `find( $text )` after the import `use Math::RiceMath::MaterialsOptical qw(find);`. The single precision form is `find_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `name` | String | text | the exact name of the record | Capital letters and spaces count |

- **Result:** Material hash reference or `undef`. The record, or nothing when the name is not in the table. The hash has the fields `name` (text), `formula` (formula number 1 to 9), `coefficients` (array reference of numbers), `range_um` (array reference with the lowest and highest wavelength in um) and `references` (text). `undef` means that no record matches.

- **Errors:** It never fails. It gives nothing for an unknown name. A wrong number of arguments or a bad array shape throws an ordinary Perl error.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(find);

my $m = find('silicon');
printf "%s: formula %d, range %.2f to %.2f um\n", $m->{name}, $m->{formula}, @{ $m->{range_um} };
```

```text
silicon: formula 1, range 1.36 to 11.00 um
```

- **Method:** It compares the name with the name of each record.

- **Single precision:** `find_f32` gives the same record. The record numbers stay f64.

### `material`

- **In plain words:** Gives you one of the 13 built-in material records by its place in the list. Use it to step through all records.

- **Call:** `Math::RiceMath::MaterialsOptical::material( $index )`, or `material( $index )` after the import `use Math::RiceMath::MaterialsOptical qw(material);`. The single precision form is `material_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `index` | Integer | none | the place in the list, from 0 to 12 | none beyond the meaning |

- **Result:** Material hash reference or `undef`. The record, or nothing when the place does not exist. The hash has the fields `name` (text), `formula` (formula number 1 to 9), `coefficients` (array reference of numbers), `range_um` (array reference with the lowest and highest wavelength in um) and `references` (text). `undef` means that no record matches.

- **Errors:** It never fails. It gives nothing for an index of 13 or more. A wrong number of arguments or a bad array shape throws an ordinary Perl error.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(material);

my $m = material(0);
printf "%s: formula %d, range %.2f to %.2f um\n", $m->{name}, $m->{formula}, @{ $m->{range_um} };
```

```text
fused_silica: formula 1, range 0.21 to 6.70 um
```

- **Method:** It reads one place in the table of records.

- **Single precision:** `material_f32` gives the same record. The record numbers stay f64.

### `refractive_index`

- **In plain words:** Tells you the refractive index of a built-in material at one wavelength. Use it when you want a number for a known material and no setup.

- **Call:** `Math::RiceMath::MaterialsOptical::refractive_index( $material, $lambda_um )`, or `refractive_index( $material, $lambda_um )` after the import `use Math::RiceMath::MaterialsOptical qw(refractive_index);`. The single precision form is `refractive_index_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `material` | Material hash reference | um (range) | a record from `find` or `material` | none beyond the meaning |
  | `lambda_um` | Number | um | the wavelength, in micrometres (um) | Finite and inside the range of the record |

- **Result:** Number. The refractive index, a number without a unit.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: The wavelength is not finite or is outside the range of the record; or the formula of the record fails. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(refractive_index find);

my $n = refractive_index( find('fused_silica'), 0.55 );
printf "n = %.6f\n", $n;
```

```text
n = 1.459911
```

- **Method:** It checks the range and then runs the formula of the record.

- **Single precision:** `refractive_index_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `absorption_coefficient`

- **In plain words:** Tells you how fast light fades inside a material, per unit of length. Use it when you know `k` and the wavelength.

- **Call:** `Math::RiceMath::MaterialsOptical::absorption_coefficient( $k, $lambda )`, or `absorption_coefficient( $k, $lambda )` after the import `use Math::RiceMath::MaterialsOptical qw(absorption_coefficient);`. The single precision form is `absorption_coefficient_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | Number | none | the extinction coefficient | Finite, not negative |
  | `lambda` | Number | any length unit | the wavelength, in any unit of length | Finite and greater than 0 |

- **Result:** Number. The absorption per unit of length of the wavelength unit.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: An input breaks its rule; or the result is not finite. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(absorption_coefficient);

my $alpha = absorption_coefficient( 0.1, 0.5 );
printf "alpha = %.6f per um\n", $alpha;
```

```text
alpha = 2.513274 per um
```

- **Method:** It multiplies `k` by 4 pi and divides by the wavelength.

- **Single precision:** `absorption_coefficient_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `nk_from_permittivity`

- **In plain words:** Turns a relative permittivity into the refractive index `n` and the absorption number `k`. Use it after a model of light and electrons.

- **Call:** `Math::RiceMath::MaterialsOptical::nk_from_permittivity( $eps )`, or `nk_from_permittivity( $eps )` after the import `use Math::RiceMath::MaterialsOptical qw(nk_from_permittivity);`. The single precision form is `nk_from_permittivity_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `eps` | Hash reference { re, im } | none | the complex relative permittivity | The real part is finite. The imaginary part is finite and not negative |

- **Result:** Hash reference `{ re, im }`. A complex number: `n` (real part) and `k` (imaginary part). `re` is the real part. `im` is the imaginary part.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: A part of the input breaks its rule; or a part of the result is not finite. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(nk_from_permittivity);

my $nk = nk_from_permittivity( { re => 2.24, im => 0.3 } );
printf "n = %.6f, k = %.6f\n", $nk->{re}, $nk->{im};
```

```text
n = 1.500000, k = 0.100000
```

- **Method:** It takes the complex square root of the permittivity.

- **Single precision:** `nk_from_permittivity_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `permittivity_from_nk`

- **In plain words:** Turns a refractive index `n` and an absorption number `k` into a relative permittivity. Use it to go from measured data to a model.

- **Call:** `Math::RiceMath::MaterialsOptical::permittivity_from_nk( $n, $k )`, or `permittivity_from_nk( $n, $k )` after the import `use Math::RiceMath::MaterialsOptical qw(permittivity_from_nk);`. The single precision form is `permittivity_from_nk_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | Number | none | the refractive index | Finite, not negative |
  | `k` | Number | none | the extinction coefficient | Finite, not negative |

- **Result:** Hash reference `{ re, im }`. The complex relative permittivity. `re` is the real part. `im` is the imaginary part.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: An input breaks its rule; or a part of the result is not finite. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(permittivity_from_nk);

my $eps = permittivity_from_nk( 1.5, 0.1 );
printf "re = %.6f, im = %.6f\n", $eps->{re}, $eps->{im};
```

```text
re = 2.240000, im = 0.300000
```

- **Method:** It squares the complex index `n + i k`.

- **Single precision:** `permittivity_from_nk_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `photon_energy_ev`

- **In plain words:** Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength.

- **Call:** `Math::RiceMath::MaterialsOptical::photon_energy_ev( $lambda_um )`, or `photon_energy_ev( $lambda_um )` after the import `use Math::RiceMath::MaterialsOptical qw(photon_energy_ev);`. The single precision form is `photon_energy_ev_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_um` | Number | um | the vacuum wavelength, in micrometres (um) | Finite and greater than 0 |

- **Result:** Number. The energy in eV.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: The wavelength breaks its rule; or the result is not finite. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(photon_energy_ev);

my $e = photon_energy_ev(0.5);
printf "energy = %.6f eV\n", $e;
```

```text
energy = 2.479684 eV
```

- **Method:** It divides a constant by the wavelength.

- **Single precision:** `photon_energy_ev_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `wavelength_um`

- **In plain words:** Tells you the wavelength of light in micrometres (um), when you know the photon energy.

- **Call:** `Math::RiceMath::MaterialsOptical::wavelength_um( $energy_ev )`, or `wavelength_um( $energy_ev )` after the import `use Math::RiceMath::MaterialsOptical qw(wavelength_um);`. The single precision form is `wavelength_um_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `energy_ev` | Number | eV | the photon energy, in eV | Finite and greater than 0 |

- **Result:** Number. The vacuum wavelength in um.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: The energy breaks its rule; or the result is not finite. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(wavelength_um);

my $l = wavelength_um(2);
printf "wavelength = %.6f um\n", $l;
```

```text
wavelength = 0.619921 um
```

- **Method:** It divides a constant by the energy.

- **Single precision:** `wavelength_um_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `drude`

- **In plain words:** Tells you how a metal answers light of one frequency, in the Drude model. Use it for metals.

- **Call:** `Math::RiceMath::MaterialsOptical::drude( $omega, $eps_inf, $omega_p, $gamma )`, or `drude( $omega, $eps_inf, $omega_p, $gamma )` after the import `use Math::RiceMath::MaterialsOptical qw(drude);`. The single precision form is `drude_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `omega` | Number | one frequency unit | the frequency | Finite and greater than 0 |
  | `eps_inf` | Number | none | the permittivity at very high frequency | Any finite number |
  | `omega_p` | Number | same frequency unit | the plasma frequency | Finite, not negative |
  | `gamma` | Number | same frequency unit | the damping | Finite, not negative. All frequencies use the same unit |

- **Result:** Hash reference `{ re, im }`. The complex relative permittivity. `re` is the real part. `im` is the imaginary part.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: An input breaks its rule; or a result is not finite. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(drude);

my $eps = drude( 2, 1, 9, 0.1 );
printf "re = %.6f, im = %.6f\n", $eps->{re}, $eps->{im};
```

```text
re = -19.199501, im = 1.009975
```

- **Method:** It subtracts the free-electron term from the high-frequency value.

- **Single precision:** `drude_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `drude_lorentz`

- **In plain words:** Tells you how a metal answers light of one frequency, with free electrons and bound electrons together. Use it for metals with absorption bands.

- **Call:** `Math::RiceMath::MaterialsOptical::drude_lorentz( $omega, $omega_p, $f0, $gamma0, $oscillators )`, or `drude_lorentz( $omega, $omega_p, $f0, $gamma0, $oscillators )` after the import `use Math::RiceMath::MaterialsOptical qw(drude_lorentz);`. The single precision form is `drude_lorentz_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `omega` | Number | one frequency unit | the frequency | Finite and greater than 0 |
  | `omega_p` | Number | same frequency unit | the plasma frequency | Finite, not negative |
  | `f0` | Number | none | the strength of the free-electron term | Finite, not negative |
  | `gamma0` | Number | same frequency unit | the damping of that term | Finite, not negative |
  | `oscillators` | Array reference (flat) | formula units | rows of `[strength, resonance frequency, damping]` | The strength is finite. The other two are finite and not negative |

- **Result:** Hash reference `{ re, im }`. The complex relative permittivity. `re` is the real part. `im` is the imaginary part.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(drude_lorentz);

my $eps = drude_lorentz( 2, 9, 1, 0.1, [ 1, 3, 0.1 ] );
printf "re = %.6f, im = %.6f\n", $eps->{re}, $eps->{im};
```

```text
re = -3.025380, im = 1.656940
```

- **Method:** It follows the model of Rakic and others: a free-electron term plus one bound term for each row.

- **Single precision:** `drude_lorentz_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `lorentz`

- **In plain words:** Tells you how a material with bound electrons answers light of one frequency. Use it for glasses and crystals that have absorption bands.

- **Call:** `Math::RiceMath::MaterialsOptical::lorentz( $omega, $eps_inf, $oscillators )`, or `lorentz( $omega, $eps_inf, $oscillators )` after the import `use Math::RiceMath::MaterialsOptical qw(lorentz);`. The single precision form is `lorentz_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `omega` | Number | one frequency unit | the frequency | Finite and greater than 0 |
  | `eps_inf` | Number | none | the permittivity at very high frequency | Any finite number |
  | `oscillators` | Array reference (flat) | formula units | rows of `[strength, resonance frequency, damping]` | The strength is finite. The other two are finite and not negative |

- **Result:** Hash reference `{ re, im }`. The complex relative permittivity. `re` is the real part. `im` is the imaginary part.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(lorentz);

my $eps = lorentz( 2, 1, [ 1, 3, 0.1 ] );
printf "re = %.6f, im = %.6f\n", $eps->{re}, $eps->{im};
```

```text
re = 1.199681, im = 0.007987
```

- **Method:** It adds one resonance term for each row to the high-frequency value.

- **Single precision:** `lorentz_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `formula4`

- **In plain words:** Tells you the refractive index for formula 4 of the database. Use it when a material lists 17 numbers for that formula.

- **Call:** `Math::RiceMath::MaterialsOptical::formula4( $lambda, $c )`, or `formula4( $lambda, $c )` after the import `use Math::RiceMath::MaterialsOptical qw(formula4);`. The single precision form is `formula4_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | Number | um | the wavelength of the light, in micrometres (um) | Finite and greater than 0 |
  | `c` | Array reference (flat) | formula units | 17 coefficients | Each is finite. The 4th and the 8th are also not negative |

- **Result:** Number. The refractive index, a number without a unit.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: A wavelength is not finite or not above 0; a coefficient breaks its rule; a term is at a pole; or the sum is not above 0. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(formula4);

my $n = formula4( 2, [ 1.2, 0.5, 0.1, 0.5, 0.3, 0.2, 0.4, 0.3, (0) x 9 ] );
printf "n = %.6f\n", $n;
```

```text
n = 1.206680
```

- **Method:** It adds two rational terms and a power series, and takes the square root.

- **Single precision:** `formula4_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `polynomial`

- **In plain words:** Tells you the refractive index when the material is given as a power series. Use it for formula 3 of the database.

- **Call:** `Math::RiceMath::MaterialsOptical::polynomial( $lambda, $a, $terms )`, or `polynomial( $lambda, $a, $terms )` after the import `use Math::RiceMath::MaterialsOptical qw(polynomial);`. The single precision form is `polynomial_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | Number | um | the wavelength of the light, in micrometres (um) | Finite and greater than 0 |
  | `a` | Number | none | a constant offset | Any finite number |
  | `terms` | Array reference (flat) | formula units | a list of `[coefficient, power]` pairs | Both are finite |

- **Result:** Number. The refractive index, a number without a unit.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: A wavelength is not finite or not above 0; a coefficient is not finite; or the sum is not above 0. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(polynomial);

my $n = polynomial( 2, 1.5, [ 0.04, -2 ] );
printf "n = %.6f\n", $n;
```

```text
n = 1.228821
```

- **Method:** It adds each coefficient times the wavelength to its power, and takes the square root.

- **Single precision:** `polynomial_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `sellmeier`

- **In plain words:** Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. Use it for materials that publish Sellmeier fits.

- **Call:** `Math::RiceMath::MaterialsOptical::sellmeier( $lambda, $a, $terms )`, or `sellmeier( $lambda, $a, $terms )` after the import `use Math::RiceMath::MaterialsOptical qw(sellmeier);`. The single precision form is `sellmeier_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | Number | um | the wavelength of the light, in micrometres (um) | Finite and greater than 0 |
  | `a` | Number | none | a constant offset | Any finite number |
  | `terms` | Array reference (flat) | formula units | a list of `[b, c]` pairs | `b` is the strength (any finite number). `c` is the resonance, in the unit of the wavelength squared (finite, not negative) |

- **Result:** Number. The refractive index, a number without a unit.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; or the sum has no real square root. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(sellmeier);

my $n = sellmeier( 2, 0, [ 1.25, 1 ] );
printf "n = %.6f\n", $n;
```

```text
n = 1.632993
```

- **Method:** It adds one strength-over-resonance term for each pair and takes the square root.

- **Single precision:** `sellmeier_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `sellmeier_derivatives`

- **In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

- **Call:** `Math::RiceMath::MaterialsOptical::sellmeier_derivatives( $lambda, $a, $terms )`, or `sellmeier_derivatives( $lambda, $a, $terms )` after the import `use Math::RiceMath::MaterialsOptical qw(sellmeier_derivatives);`. The single precision form is `sellmeier_derivatives_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | Number | um | the wavelength of the light, in micrometres (um) | Finite and greater than 0 |
  | `a` | Number | none | a constant offset | Any finite number |
  | `terms` | Array reference (flat) | formula units | a list of `[b, c]` pairs | `b` is finite. `c` is finite and not negative |

- **Result:** Array reference `[n, dn, d2n]`. Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; the sum has no real square root; or a derivative is not finite. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(sellmeier_derivatives);

my ( $n, $dn, $d2n ) = @{ sellmeier_derivatives( 2, 0, [ 1.25, 1 ] ) };
printf "n = %.6f, dn = %.6f, d2n = %.6f\n", $n, $dn, $d2n;
```

```text
n = 1.632993, dn = -0.170103, d2n = 0.350838
```

- **Method:** It differentiates the Sellmeier sum term by term.

- **Single precision:** `sellmeier_derivatives_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `sellmeier2`

- **In plain words:** Tells you the refractive index at one wavelength for the second Sellmeier form. Use it when the database lists formula 2 for the material.

- **Call:** `Math::RiceMath::MaterialsOptical::sellmeier2( $lambda, $a, $terms )`, or `sellmeier2( $lambda, $a, $terms )` after the import `use Math::RiceMath::MaterialsOptical qw(sellmeier2);`. The single precision form is `sellmeier2_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | Number | um | the wavelength of the light, in micrometres (um) | Finite and greater than 0 |
  | `a` | Number | none | a constant offset | Any finite number |
  | `terms` | Array reference (flat) | formula units | a list of `[b, c]` pairs | Both numbers are finite. A negative `c` is allowed |

- **Result:** Number. The refractive index, a number without a unit.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: A wavelength is not finite or not above 0; a coefficient is not finite; a term has a zero denominator; or the sum has no real square root. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(sellmeier2);

my $n = sellmeier2( 2, 0, [ 1.25, 1 ] );
printf "n = %.6f\n", $n;
```

```text
n = 1.632993
```

- **Method:** It adds one term for each pair and takes the square root.

- **Single precision:** `sellmeier2_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

### `interpolate_nk`

- **In plain words:** Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. Use it for measured data.

- **Call:** `Math::RiceMath::MaterialsOptical::interpolate_nk( $lambda, $table )`, or `interpolate_nk( $lambda, $table )` after the import `use Math::RiceMath::MaterialsOptical qw(interpolate_nk);`. The single precision form is `interpolate_nk_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | Number | um | the wavelength of the light, in micrometres (um) | Finite and greater than 0 |
  | `table` | Array reference (flat) | um, none, none | rows of `[wavelength, n, k]` | The wavelength is above 0 and rises from row to row. `n` and `k` are finite and not negative. There are at least 2 rows. The wavelength is in the range of the table |

- **Result:** Hash reference `{ re, im }`. A complex number: `n` (the real part) and `k` (the imaginary part). `re` is the real part. `im` is the imaginary part.

- **Errors:** The library throws `Math::RiceMath::MaterialsOptical::Error::InvalidInput` for a bad argument (its `field` names the argument) and `Math::RiceMath::MaterialsOptical::Error::NoValue` when the inputs are valid but the result has no value. See [Errors](#errors). The call throws when: The wavelength is outside the table; a row breaks its rule; the table has fewer than 2 rows; or the wavelengths do not rise. What you must correct: the argument that `field` names, or the mix of inputs that has no value.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(interpolate_nk);

my $nk = interpolate_nk( 1.5, [ 1, 1.5, 0.01, 2, 1.6, 0.02 ] );
printf "n = %.6f, k = %.6f\n", $nk->{re}, $nk->{im};
```

```text
n = 1.550000, k = 0.015000
```

- **Method:** It draws a straight line between the two rows that surround the wavelength.

- **Single precision:** `interpolate_nk_f32` rounds the numbers that you give to f32, runs the same method and returns the f32 result as a Perl number.

## Uncertain inputs

The [guide to numbers with an uncertainty](guide/numbers-with-an-uncertainty.md) explains warnings, correlated inputs and the limits of the method.

Plain calls do not change. Every example above works as before, with the same arguments, errors, return values and bits. This section is only for readers who want an uncertainty with the result.

Eighteen functions also accept a measured record `{ value => ..., std_dev => ... }` in place of a number, in the argument order of the plain call. You may mix numbers and records. A plain number counts as exact: its standard deviation is 0. The `_f32` forms and `nk_from_permittivity` take numbers only.

Plain call and uncertain call, side by side:

```perl
use Math::RiceMath::MaterialsOptical qw(conrady);
my $n = conrady( 0.8, 1.5, 0.01, 0.001 );    # a number
my $r = conrady(
    { value => 0.8, std_dev => 0.0001 },     # a record
    1.5, 0.01, 0.001                         # exact numbers
);
# $r->{value} is the same number as $n, bit for bit.
# $r->{std_dev} is the standard deviation, $r->{gradient} the partial derivatives.
```

The inputs are treated as independent. The `std_dev` of the result combines the inputs as if their errors had no link. If two inputs come from one measurement and move together, this number is wrong. In that case use `gradient`, one partial derivative per input in the plain argument order, and combine it with your own covariance: `sum_i sum_j gradient[i] * cov[i][j] * gradient[j]` is the variance of the result.

A function with two or three results (`permittivity_from_nk`, `drude`, `tauc_lorentz`, `conrady_derivatives`) returns one record per result: `re` and `im`, or `n`, `dn` and `d2n`. Each has `value`, `std_dev` and `gradient`.

- **Warnings:** `warnings` is an array reference. A `near_limit` entry (`kind`, `input`, `output`) means that two standard deviations of that input reach a limit or a seam of the formula; the call also warns once with `carp`. The result is still returned.
- **Unavailable results:** `unavailable` is a hash reference from result name to the reason. That result is `undef`; the other results stay valid. If the only result, or every result, is unavailable, the call throws.
- **Errors:** A `std_dev` that is missing, not a number, negative, infinite or NaN throws an error whose `field` is `std_dev`. A RiceMath Uncertain object throws, because its correlations would be lost: pass records instead.

## Errors

When a call fails, the module throws an exception object. Its class derives from `Math::RiceMath::MaterialsOptical::Error`. These classes are in the same namespace:

- `InvalidInput`: an argument breaks a rule (for example a wavelength of 0). `field` names the argument.
- `NoValue`: the arguments are valid, but the result has no value (for example a zero denominator or no real square root).
- `NullPointer`, `Panic` and `UnknownError`: an internal fault. Report it on the [issues page](https://github.com/ricemath/ricemath-materials-optical/issues).
- `LibraryNotFound`: the C library file is missing. Build it, or set `RICEMATH_MATERIALS_OPTICAL_LIB` to a file that exists.

Every object has these methods:

- `status`: the full status code of the C library.
- `kind`: the low byte of `status`, as a number.
- `kind_name`: the kind as text, for example `invalid_input`.
- `field`: the name of the argument or field that caused the error.
- `reason`: a short text that tells the cause. Printing the object gives this text.
- `position`: the zero-based place of the bad argument in the C call, or `undef`. The C call counts the length of each array as its own argument.
- `expected`, `found`, `index`, `expected_value`, `found_value`: details of some errors. Each gives `undef` when the library gave no such detail.

`LibraryNotFound` has `kind_name` and `reason` only. The status fields are absent.

How to catch an error: run the call in `eval`, save `$@` at once, and test the class with `isa`. Throw again an error that you do not expect:

```perl
use strict;
use warnings;
use Math::RiceMath::MaterialsOptical qw(sellmeier);

my $n = eval { sellmeier( 0, 0, [ 1.25, 1 ] ) };
my $error = $@;
if ( !defined $n ) {
    die $error if !ref $error || !$error->isa('Math::RiceMath::MaterialsOptical::Error::InvalidInput');
    print "kind: ", $error->kind_name, "\n";
    print "field: ", $error->field, "\n";
}
```

```text
kind: invalid_input
field: lambda
```

Some mistakes throw an ordinary Perl error: a wrong number of arguments or a badly shaped flat array. A failure to load the library can pass on an error of `FFI::Platypus`.

## Number types

- Each function has two forms. The plain name uses f64 (double precision). The name with `_f32` uses f32 (single precision).
- A Perl number is always f64. A `_f32` function rounds each number that you give to f32, calculates in f32, and gives back the f32 result as a Perl number.
- The built-in material records and their ranges stay f64 in both forms.
- Whole numbers (a formula number, an index, the `out` size) are Perl integers.
- A flat array reference holds plain numbers. `[b1, c1, b2, c2]` is two `[b, c]` pairs.
- A complex result is a hash reference with the keys `re` and `im`.
- Wavelengths use micrometres (um) for the built-in materials. Photon energy uses eV, frequency uses THz, and wavenumber uses 1/cm. Group velocity dispersion is in ps^2/km and the dispersion parameter is in ps/(nm km), for wavelengths in um.

## Accuracy

The results were compared with high-precision values (200-bit numbers), with a second way to calculate the same value, and with NumPy and SciPy results. A result passes when `|y - o| <= k * (eps * scale + tiny)`: `y` is the library result, `o` the reference value, `eps` the rounding step of the number type, and `k` and `scale` a bound for each test row. The Perl module calls the same Rust code as the C library. Its results have the same bits as the Rust core at the same precision.

The largest error in the [validation report](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/validation-report.json) is 4.258 for `brendel_bormann` in f64, and 2.439 for `brendel_bormann` in f32. The numbers are scaled errors (the ratio `|y - o| / (eps * scale + tiny)`). The report gives the worst error of each function and type. These checks compare the code with the formulas. They do not show how well a material fit agrees with a real sample.

The batch functions are in the Rust library only.
Not in this language: absorption_coefficient_batch, photon_energy_ev_batch, batch_kernel
## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-materials-optical/blob/main/CHANGELOG.md).

- **Released:** The Perl distribution is on CPAN. Install it with `cpanm Math::RiceMath::MaterialsOptical`, or build it from a checkout, as the Install section shows. The C interface that the module calls has 95 documented functions. This page and the other pages have plain-language text for every function.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-materials-optical/issues).

## Technical notes

These notes are for people who maintain the binding.

### Why this route

FFI::Platypus calls the existing C library. The binding has no Perl XS extension and no second copy of the optical formulas. Platypus is the only runtime dependency, at version 2.00 or later. Both precisions call the same Rust core as the C API. Tests use Test2::V0. See [the C API](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) for the numerical input rules, units and status encoding.

### Library discovery and packaging

An explicit `RICEMATH_MATERIALS_OPTICAL_LIB` path takes precedence. A missing explicit path throws `LibraryNotFound` and does not fall back to the checkout build. For an installed Perl distribution, use an explicit library path. MakeMaker can build a local distribution in a separate copy of `perl/` with `perl Makefile.PL`, `make distcheck` and `make dist`. It does not build the C library.

### Lint and tests

From the repository root, the complete check is:

```sh
nice -n 10 tools/gate.sh
```

Its Perl steps run `perl -Iperl/lib -c` on all Perl source files and `podchecker` on the modules; perlcritic at severity 3 with `perl/.perlcriticrc`; and perltidy with `perl/.perltidyrc`, requiring unchanged output. Optional lint tools print SKIPPED when absent. A lint exception uses exactly `## no critic (Policy::Name) -- reason`, with a named policy and a reason. The gate runs the syntax checks before the optional test-dependency checks, so a missing runtime dependency is not skipped.

With FFI::Platypus and Test2::V0 present, the gate builds the release C library, writes Rust-core results into `target/perl/fixture_results.tsv`, and runs:

```sh
RICEMATH_MATERIALS_OPTICAL_LIB="$PWD/target/release/libricemath_materials_optical_capi.so" \
RICEMATH_MATERIALS_OPTICAL_RESULTS="$PWD/target/perl/fixture_results.tsv" \
prove -I perl/lib -r perl/t
```

- `20-docs.t` compares the first Perl block of this page with `perl/examples/example.pl`, checks each output line, and checks that every export name is in the function table.
- `22-examples.t` runs every Perl block of this page that is followed by a `text` block, and compares the printed output with that block.
- `21-dist.t` copies the distribution into a temporary directory outside the checkout, runs `perl Makefile.PL`, `make distcheck` and `make dist`, and checks the tarball. It skips with a reason if `make` is missing. Its packaging commands have a total 50-second timeout.
- The replay tests compare the Perl results and errors with the Rust core. They need the generated results file; the gate supplies it.

The gate ends with `GATE GREEN` on success.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
