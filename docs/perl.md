# Perl

## Status

`Math::RiceMath::MaterialsOptical` version 0.1.1 is in `perl/` and is not on CPAN.
Use a local checkout. The native C library is built separately; the distribution
contains no native binary. Nothing in the setup below uploads a distribution.

## Why this route

FFI::Platypus calls the existing C library without a Perl XS extension or a second
implementation of the optical formulas. It is the only runtime dependency, at
version 2.00 or later. Both precisions call the same Rust core as the C API.
Perl 5.20 or later is required. Tests use Test2::V0.

## Setup

Install FFI::Platypus and Test2::V0 in the same Perl environment used by the gate.
Verify that Perl can load the dependencies, including the buffer module shipped
with FFI::Platypus, before running the example or gate:

```sh
perl -MFFI::Platypus -MFFI::Platypus::Buffer -MTest2::V0 -e 'FFI::Platypus->VERSION(2.00)'
```

For modules installed in a custom directory, include that directory in `PERL5LIB`
for both this check and the gate. A `Can't locate` error means that a prerequisite
is missing from that Perl environment. The gate's syntax checks load the binding
before its optional test-dependency checks, so those later checks do not skip a
missing runtime dependency.

With Cargo and the repository's locked dependencies available, run from the
repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-materials-optical-capi
perl -I perl/lib perl/examples/example.pl
```

The loader discovers `target/release/libricemath_materials_optical_capi.so` in
this checkout on Linux and the `.dylib` equivalent on macOS. To select another
shared library, set its path before the first function call:

```sh
export RICEMATH_MATERIALS_OPTICAL_LIB="$PWD/target/release/libricemath_materials_optical_capi.so"
perl -I perl/lib perl/examples/example.pl
```

An explicit environment path takes precedence; a missing explicit path raises
`Math::RiceMath::MaterialsOptical::Error::LibraryNotFound` rather than falling
back to the checkout build. Loading is lazy, on the first function call.
For an installed Perl distribution, use an explicit shared library path.
MakeMaker can build a local distribution in a separate copy of `perl/` with
`perl Makefile.PL`, `make distcheck`, and `make dist`. It does not build the C
library. Windows library discovery is not implemented by this loader.

## API

Import functions explicitly with `use Math::RiceMath::MaterialsOptical qw(sellmeier);`.
Nothing is exported by default. The table names every member of `@EXPORT_OK`;
arguments are positional and are identical for the two names in each row.
Unsuffixed functions use f64. `_f32` functions round numerical inputs to f32 and
return Perl numbers representing the f32 results. Material lookup coefficients
and ranges stay f64 in both variants. See [the C API](c-api.md) for numerical
input rules, units, and status encoding.

Slices are **flat array references**, not references to arrays of rows:
`[b1, c1, b2, c2]` represents two Sellmeier terms. In the argument column,
`*N` means a flat array reference whose length is a multiple of N, and `=N`
means exactly N values. `coefficients*1` is a flat list of coefficients.
`eps` is a hash reference with `re` and `im`. Text is encoded as UTF-8.
`parse_tabulated` takes an integer capacity named `out`, not an output array;
it returns only the successfully parsed rows. No partial result is returned on
failure. Copying into Perl-owned results keeps text and records valid after the
input string goes out of scope.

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

Derivative arrays contain `[n, dn/dlambda, d2n/dlambda2]`. Wavelengths use the
coefficient unit, micrometres for built-in materials. Wavelength derivatives
use its inverse and inverse square. Group index and Abbe number are dimensionless;
GVD is in ps²/km and dispersion in ps/(nm km) for micrometre inputs. Photon
energy uses eV, frequency THz, and wavenumber inverse centimetres. Absorption
and extinction conversions use mutually consistent wavelength and inverse
length units. Oscillator frequencies share one unit per call.

A formula hash has `formula`, `range_um` (two-element array reference),
`coefficients` (17-element zero-padded array reference), `count`, and `references`.
A material hash has `name`, `formula`, `coefficients`, `range_um`, and `references`.
`material` and `find` return `undef` for an unknown index or exact name, respectively.
Pass a returned material hash to `refractive_index`. The 13 embedded records
are the same limited set as the Rust core; external material data can be read
at runtime using the parsers. The release provenance checks still apply.

## Errors

C failures throw objects derived from `Math::RiceMath::MaterialsOptical::Error`.
The subclasses in that namespace are `InvalidInput`, `NoValue`, `NullPointer`,
`Panic`, `UnknownError`, and `LibraryNotFound`. Catch an error with `eval`, save
`$@` immediately, and use `->isa` as in the example. Rethrow unexpected errors.
Wrong argument counts or malformed flat arrays can also raise ordinary Perl
exceptions. FFI loading or symbol resolution errors can propagate from Platypus.

Objects expose `status`, `kind`, `kind_name`, `field`, `reason`, and `position`.
`status` is the full C code; `kind` is its low byte. `position` is a zero-based
**C signature** position, including the slice lengths, or `undef` when absent.
`field` preserves the core field name. Stringification returns the reason.
The accessors `expected`, `found`, `index`, `expected_value`, and `found_value`
return `undef` when their C detail presence bit was unset. `LibraryNotFound`
provides `kind_name` and `reason`; C status/detail fields are absent.

## Lint and tests

From the repository root, the complete check is:

```sh
nice -n 10 tools/gate.sh
```

Its Perl steps run `perl -Iperl/lib -c` on all Perl source files and `podchecker`
on the modules; perlcritic at severity 3 with `perl/.perlcriticrc`; and perltidy
with `perl/.perltidyrc`, requiring unchanged output. Optional lint tools print
SKIPPED when absent. A lint exception uses exactly
`## no critic (Policy::Name) -- reason`, with a named policy and a reason.

With FFI::Platypus and Test2::V0 present, the gate builds the release C library,
emits Rust-core fixture results into `target/perl/fixture_results.tsv`, and runs:

```sh
RICEMATH_MATERIALS_OPTICAL_LIB="$PWD/target/release/libricemath_materials_optical_capi.so" \
RICEMATH_MATERIALS_OPTICAL_RESULTS="$PWD/target/perl/fixture_results.tsv" \
prove -I perl/lib -r perl/t
```

`20-docs.t` compares this document's Perl block with the script, checks each
output line, and checks every export name in the API table. `21-dist.t` copies
the distribution into a temporary directory outside the checkout, runs
`perl Makefile.PL`, `make distcheck`, and `make dist`, and checks the tarball's
contents. Temporary files are cleaned on exit. It skips with a reason if `make`
is missing; its packaging commands have a total 50-second timeout. The fixture
replay tests compare the Perl results and errors with the Rust core. They need
the generated results file; the gate supplies it. The final gate line on success
is `GATE GREEN`.

## Example

This is [perl/examples/example.pl](../perl/examples/example.pl). All coefficients
below are test numbers, not a material fit. The script makes five typical calls
from different modules, then catches an invalid wavelength.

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
