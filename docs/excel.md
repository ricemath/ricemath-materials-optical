# Excel add-in

Office.js custom functions call the Rust optical materials core through the WebAssembly
wrapper. The namespace is `MATOPTICAL`. Calculations use double precision (`f64`) only;
there is no Excel `f32` mode and no separate implementation of the formulas.

## Status

Nothing is published: no AppSource listing, npm package or released add-in. The Office.js
chain supplies custom functions, tests, metadata, a manifest, a shared runtime and this guide.
The XLL chain follows as separate work. The owner must complete the material data checks
in the [release checklist](release-checklist-0.1.md) before publication.

## Functions

Enter `=MATOPTICAL.<ID>(...)` in a worksheet cell. Argument order is the table order.
All numeric inputs must be finite; positive means greater than zero, and nonnegative
includes zero. Wavelength units must match the coefficients; built-in material wavelengths
are in micrometres (um). Frequencies within one call use one common unit. Dimensionless
strengths and refractive indices have no unit. Coefficients are test or user-supplied values,
not an additional embedded material catalogue.

Pass ranges or Excel array constants for matrix arguments. Rows of terms and oscillators
stay rows; fixed coefficient arrays flatten row by row. Results that contain several fields
spill across one row, so leave the adjacent cells free. Derivative rows are `[n, dn, d2n]`,
in units 1, inverse wavelength and inverse square wavelength. Complex permittivity rows are
`[re, im]`; index rows are `[n, k]`, all dimensionless. The table gives all 46 IDs; the linked
Rust module defines the corresponding core function and its full domain rules.

| Excel name | Arguments, units and ranges | Rust function |
| --- | --- | --- |
| `MATOPTICAL.BRENDEL_BORMANN` | `omega`: Frequency, finite and greater than zero; all frequencies use one unit.; `omega_p`: Plasma frequency in that unit, finite and nonnegative.; `f0`: Dimensionless Drude strength, finite and nonnegative.; `gamma0`: Damping frequency in that unit, finite and nonnegative.; `oscillators`: Rows [f, wj, g, s]: finite strength; nonnegative resonance and damping; positive broadening, all frequencies in the same unit. | [`brendel_bormann::brendel_bormann`](../src/brendel_bormann.rs) |
| `MATOPTICAL.CAUCHY` | `lambda`: Wavelength in the coefficient unit, finite and greater than zero.; `a`: Dimensionless constant coefficient, finite.; `terms`: Rows [coefficient, exponent], both finite; coefficient units match lambda. | [`cauchy::cauchy`](../src/cauchy.rs) |
| `MATOPTICAL.CONRADY` | `lambda`: Wavelength in micrometres, finite and greater than zero.; `a`: Dimensionless constant coefficient, finite.; `b`: Coefficient in wavelength units, finite.; `c`: Coefficient in wavelength units to power 3.5, finite. | [`cauchy::conrady`](../src/cauchy.rs) |
| `MATOPTICAL.HERZBERGER` | `lambda`: Wavelength in micrometres, finite and greater than zero.; `c`: Six finite coefficients, row by row, with units matching lambda in micrometres. | [`cauchy::herzberger`](../src/cauchy.rs) |
| `MATOPTICAL.CAUCHY_DERIVATIVES` | `lambda`: Wavelength in the coefficient unit, finite and positive.; `a`: Dimensionless constant coefficient, finite.; `terms`: Rows [coefficient, exponent], finite; units match lambda. | [`cauchy::cauchy_derivatives`](../src/cauchy.rs) |
| `MATOPTICAL.CONRADY_DERIVATIVES` | `lambda`: Wavelength in the coefficient unit, finite and positive.; `a`: Dimensionless constant coefficient, finite.; `b`: Finite coefficient in wavelength units.; `c`: Finite coefficient in wavelength units to power 3.5. | [`cauchy::conrady_derivatives`](../src/cauchy.rs) |
| `MATOPTICAL.HERZBERGER_DERIVATIVES` | `lambda`: Wavelength in micrometres, finite and positive.; `c`: Six finite coefficients; units match lambda in micrometres. | [`cauchy::herzberger_derivatives`](../src/cauchy.rs) |
| `MATOPTICAL.GROUP_INDEX` | `lambda`: Wavelength in micrometres, finite and positive.; `n`: Dimensionless refractive index, finite and positive.; `dn_dlambda`: First derivative in inverse micrometres, finite. | [`derived::group_index`](../src/derived.rs) |
| `MATOPTICAL.GROUP_VELOCITY_DISPERSION` | `lambda`: Wavelength in micrometres, finite and positive.; `d2n_dlambda2`: Second derivative in inverse square micrometres, finite. | [`derived::group_velocity_dispersion`](../src/derived.rs) |
| `MATOPTICAL.DISPERSION_PARAMETER` | `lambda`: Wavelength in micrometres, finite and positive.; `d2n_dlambda2`: Second derivative in inverse square micrometres, finite. | [`derived::dispersion_parameter`](../src/derived.rs) |
| `MATOPTICAL.ABBE_NUMBER` | `n_d`: Dimensionless index at the d line, finite and positive.; `n_f`: Dimensionless index at the f line, finite and positive.; `n_c`: Dimensionless index at the c line, finite and positive. | [`derived::abbe_number`](../src/derived.rs) |
| `MATOPTICAL.GAS` | `lambda`: Wavelength in the coefficient unit, finite and positive.; `a`: Dimensionless constant coefficient, finite.; `terms`: Rows [b, c], both finite; units match lambda. | [`forms::gas`](../src/forms.rs) |
| `MATOPTICAL.GAS_DERIVATIVES` | `lambda`: Wavelength in the coefficient unit, finite and positive.; `a`: Dimensionless constant coefficient, finite.; `terms`: Rows [b, c], both finite; units match lambda. | [`forms::gas_derivatives`](../src/forms.rs) |
| `MATOPTICAL.RETRO` | `lambda`: Wavelength in the coefficient unit, finite and positive.; `c`: 4 finite coefficients, row by row; units match lambda. | [`forms::retro`](../src/forms.rs) |
| `MATOPTICAL.RETRO_DERIVATIVES` | `lambda`: Wavelength in the coefficient unit, finite and positive.; `c`: 4 finite coefficients, row by row; units match lambda. | [`forms::retro_derivatives`](../src/forms.rs) |
| `MATOPTICAL.EXOTIC` | `lambda`: Wavelength in the coefficient unit, finite and positive.; `c`: 6 finite coefficients, row by row; units match lambda. | [`forms::exotic`](../src/forms.rs) |
| `MATOPTICAL.EXOTIC_DERIVATIVES` | `lambda`: Wavelength in the coefficient unit, finite and positive.; `c`: 6 finite coefficients, row by row; units match lambda. | [`forms::exotic_derivatives`](../src/forms.rs) |
| `MATOPTICAL.PARSE_FORMULA` | `text`: YAML text: formula 1 to 9, positive increasing range, 1 to 17 finite coefficients. | [`loader::parse_formula`](../src/loader.rs) |
| `MATOPTICAL.PARSE_TABULATED` | `text`: YAML text with finite rows and strictly increasing wavelengths.; `out`: Output row capacity, finite whole number from 0 to 33554431. | [`loader::parse_tabulated`](../src/loader.rs) |
| `MATOPTICAL.NK_FROM_PERMITTIVITY` | `eps`: Two dimensionless components [re, im], finite; im nonnegative. | [`optical::nk_from_permittivity`](../src/optical.rs) |
| `MATOPTICAL.PERMITTIVITY_FROM_NK` | `n`: Dimensionless n, finite and nonnegative.; `k`: Dimensionless k, finite and nonnegative. | [`optical::permittivity_from_nk`](../src/optical.rs) |
| `MATOPTICAL.ABSORPTION_COEFFICIENT` | `k`: Dimensionless extinction coefficient, finite and nonnegative.; `lambda`: Wavelength in the coefficient unit, finite and positive. | [`optical::absorption_coefficient`](../src/optical.rs) |
| `MATOPTICAL.PHOTON_ENERGY_EV` | `lambda_um`: Vacuum wavelength in micrometres, finite and positive. | [`optical::photon_energy_ev`](../src/optical.rs) |
| `MATOPTICAL.WAVELENGTH_UM` | `energy_ev`: Photon energy in eV, finite and positive. | [`optical::wavelength_um`](../src/optical.rs) |
| `MATOPTICAL.EXTINCTION_COEFFICIENT` | `alpha`: Absorption in inverse wavelength units, finite and nonnegative.; `lambda`: Wavelength in the coefficient unit, finite and positive. | [`optical::extinction_coefficient`](../src/optical.rs) |
| `MATOPTICAL.WAVENUMBER_PER_CM` | `lambda_um`: Vacuum wavelength in micrometres, finite and positive. | [`optical::wavenumber_per_cm`](../src/optical.rs) |
| `MATOPTICAL.WAVELENGTH_FROM_WAVENUMBER_UM` | `wavenumber_per_cm`: Wavenumber per cm, finite and positive. | [`optical::wavelength_from_wavenumber_um`](../src/optical.rs) |
| `MATOPTICAL.FREQUENCY_THZ` | `lambda_um`: Vacuum wavelength in micrometres, finite and positive. | [`optical::frequency_thz`](../src/optical.rs) |
| `MATOPTICAL.WAVELENGTH_FROM_FREQUENCY_UM` | `frequency_thz`: Frequency in THz, finite and positive. | [`optical::wavelength_from_frequency_um`](../src/optical.rs) |
| `MATOPTICAL.DRUDE` | `omega`: Frequency, finite and positive; all frequencies use one unit.; `eps_inf`: Dimensionless background permittivity, finite.; `omega_p`: Plasma frequency in the same unit, finite and nonnegative.; `gamma`: Damping frequency in the same unit, finite and nonnegative. | [`oscillator::drude`](../src/oscillator.rs) |
| `MATOPTICAL.LORENTZ` | `omega`: Frequency, finite and positive; all frequencies use one unit.; `eps_inf`: Dimensionless background permittivity, finite.; `oscillators`: Rows [strength, resonance, damping]: finite strength; finite nonnegative frequencies in the same unit. | [`oscillator::lorentz`](../src/oscillator.rs) |
| `MATOPTICAL.DRUDE_LORENTZ` | `omega`: Frequency, finite and positive; all frequencies use one unit.; `omega_p`: Plasma frequency in the same unit, finite and nonnegative.; `f0`: Dimensionless free-electron strength, finite and nonnegative.; `gamma0`: Damping frequency in the same unit, finite and nonnegative.; `oscillators`: Rows [strength, resonance, damping]: finite strength; finite nonnegative frequencies in the same unit. | [`oscillator::drude_lorentz`](../src/oscillator.rs) |
| `MATOPTICAL.TAUC_LORENTZ` | `energy`: Energy, finite and positive; all energies use one unit.; `eps_inf`: Dimensionless background permittivity, finite.; `a`: Amplitude in energy units, finite and nonnegative.; `e0`: Resonance energy, finite and positive.; `c`: Broadening energy, finite and positive, less than 2 e0.; `eg`: Gap energy, finite and nonnegative. | [`tauc_lorentz::tauc_lorentz`](../src/tauc_lorentz.rs) |
| `MATOPTICAL.POLYNOMIAL` | `lambda`: Wavelength in the coefficient unit, finite and positive.; `a`: Dimensionless constant coefficient, finite.; `terms`: Rows [coefficient, exponent], both finite; units match lambda. | [`polynomial::polynomial`](../src/polynomial.rs) |
| `MATOPTICAL.POLYNOMIAL_DERIVATIVES` | `lambda`: Wavelength in the coefficient unit, finite and positive.; `a`: Dimensionless constant coefficient, finite.; `terms`: Rows [coefficient, exponent], both finite; units match lambda. | [`polynomial::polynomial_derivatives`](../src/polynomial.rs) |
| `MATOPTICAL.SELLMEIER` | `lambda`: Wavelength in the coefficient unit, finite and positive.; `a`: Dimensionless constant coefficient, finite.; `terms`: Rows [dimensionless strength, resonance wavelength], finite; resonance nonnegative. | [`sellmeier::sellmeier`](../src/sellmeier.rs) |
| `MATOPTICAL.SELLMEIER_DERIVATIVES` | `lambda`: Wavelength in the coefficient unit, finite and positive.; `a`: Dimensionless constant coefficient, finite.; `terms`: Rows [dimensionless strength, resonance wavelength], finite; resonance nonnegative. | [`sellmeier::sellmeier_derivatives`](../src/sellmeier.rs) |
| `MATOPTICAL.SELLMEIER2` | `lambda`: Wavelength in the coefficient unit, finite and positive.; `a`: Dimensionless constant coefficient, finite.; `terms`: Rows [dimensionless strength, squared resonance wavelength], finite; resonance nonnegative. | [`sellmeier::sellmeier2`](../src/sellmeier.rs) |
| `MATOPTICAL.FORMULA4` | `lambda`: Wavelength in the coefficient unit, finite and positive.; `c`: 17 finite coefficients C1 to C17, row by row; C4 and C8 nonnegative; units match lambda. | [`polynomial::formula4`](../src/polynomial.rs) |
| `MATOPTICAL.FORMULA4_DERIVATIVES` | `lambda`: Wavelength in the coefficient unit, finite and positive.; `c`: 17 finite coefficients C1 to C17, row by row; C4 and C8 nonnegative; units match lambda. | [`polynomial::formula4_derivatives`](../src/polynomial.rs) |
| `MATOPTICAL.EVALUATE` | `formula`: Dimensionless formula number, finite integer 1 to 9.; `coefficients`: At most 17 finite coefficients C1 onward, row by row; units match lambda.; `lambda`: Wavelength in the coefficient unit, finite and positive. | [`formula::evaluate`](../src/formula.rs) |
| `MATOPTICAL.MATERIAL` | `index`: Dimensionless index, finite integer in [0, 33554432); records 0 to 12 exist. | [`materials::material`](../src/materials.rs) |
| `MATOPTICAL.FIND` | `name`: Exact material name, case and spaces count; unitless text. | [`materials::find`](../src/materials.rs) |
| `MATOPTICAL.REFRACTIVE_INDEX` | `material`: Dimensionless material index, finite integer in [0, 33554432); records 0 to 12 exist.; `lambda_um`: Wavelength in micrometres, finite and inside the material range. | [`materials::refractive_index`](../src/materials.rs) |
| `MATOPTICAL.INTERPOLATE_NK` | `lambda`: Wavelength in the coefficient unit, finite and positive.; `table`: At least two [wavelength, n, k] rows: positive wavelengths strictly increasing; n and k finite nonnegative; lambda inside range. | [`tabulated::interpolate_nk`](../src/tabulated.rs) |
| `MATOPTICAL.KK_EPS1` | `energy`: Energy, finite and positive; all energies use one unit.; `eps_inf`: Dimensionless background permittivity, finite.; `table`: At least two [energy, eps2] rows: positive strictly increasing energies; finite nonnegative dimensionless loss; zero loss outside table. | [`kramers_kronig::kk_eps1`](../src/kramers_kronig.rs) |

`MATERIAL` and `FIND` return `[formula, lo, hi, C1, ..., C17, name, reference]`,
with zero padding for absent coefficients, or Excel `FALSE` for no match.
`PARSE_FORMULA` returns `[formula, lo, hi, C1, ..., C17, count, references]`.
`PARSE_TABULATED` returns `[count, lambda1, n1, k1, ...]`. Parsed ranges are in
micrometres for formula entries; tabulated wavelengths retain the source units.
`EVALUATE` takes the coefficient range before the wavelength in Excel.
The 13 built-in records have indices 0 through 12. `REFRACTIVE_INDEX` requires an
existing record and a wavelength inside its range; lookup alone can return `FALSE`.
No call extrapolates a tabulated index. A model pole or a nonphysical result can fail
even with inputs in their stated ranges.

## Errors

| Condition | Excel cell | Hover message |
| --- | --- | --- |
| Core `InvalidInput` or `NoValue` (status kind 1 or 2) | `#NUM!` | Input field followed by `: ` and the reason, or just the reason when no field is present. |
| Other `MaterialsOpticalError`, including `bad_call` (100), malformed array sizes or invalid integer encoding | `#VALUE!` | The same field and reason mapping. |
| Missing material lookup (`MATERIAL`, `FIND`) | `FALSE` | No error. |

The error kind is the low byte of the status. `#N/A` has an Office error factory
mapping but no current function emits it for an absent material. The shared runtime
uses `CustomFunctions.Error`, so Excel exposes the message when you inspect or hover
on the error cell. The Node example prints that message next to the cell code.
Unexpected JavaScript errors, including an uninitialized engine or a WebAssembly
runtime failure, propagate; they do not pass through the materials error mapping.

## How it works

`excel/src/functions.html` loads Office.js and the compiled `register.js` in a shared
runtime page. Registration waits for `Office.onReady()`, fetches the wasm module,
sets the engine and the Office error factory, and associates every ID with its
TypeScript function. The functions dispatch through the wrapper's `f64` object.
The engine instance holds the wasm argument and result areas.

`excel/generated/functions.json` is generated from the `@customfunction`, `@param`
and return types in the TypeScript JSDoc. Do not edit the generated file by hand.
`excel/manifest.xml` connects the namespace, metadata and shared runtime URLs.
The build emits the compiled TypeScript, wrapper, metadata, manifest, runtime page
and (when already built) `ricemath_materials_optical_wasm.wasm`.
The Rust `wasm/` member forwards calls to the core and shares C error details with
`capi/`; see the [WebAssembly guide](wasm.md) for its ABI and validation limits.

## Build and sideload

Owner steps: these require a local Excel host, a trusted HTTPS certificate and an
HTTPS static server. The gate does not serve files, sideload Excel or run the online
manifest validator. Nothing here publishes the add-in.

1. Install Node 22 or later and the Rust `wasm32-unknown-unknown` target. Install the
   host lint tools below and put their `node_modules/.bin` directory on `PATH`.
2. Build and stage the module, then build the add-in from the repository root:

   ```sh
   cargo build --offline --locked -j 2 --release -p ricemath-materials-optical-wasm --target wasm32-unknown-unknown
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_materials_optical_wasm.wasm target/wasm/
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` over HTTPS on `localhost:3000`, with a certificate
   trusted by the Excel host. The manifest URLs are placeholders for this local
   origin, not a deployed service. Keep every resource URL consistent if adapting
   the manifest for another origin. Check that `functions.html`, `functions.json`,
   `excel/src/register.js` and the wasm module load from the served directory.
4. In a host that supports custom functions and a shared runtime, choose
   **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/manifest.xml`. Menu availability depends on the Excel host.
   Try `=MATOPTICAL.PHOTON_ENERGY_EV(0.5)`. Formula separators and array constant
   separators depend on the workbook locale; the example uses comma arguments
   and US array syntax.
5. Run the online `office-addin-manifest validate target/excel/dist/manifest.xml`
   as a separate owner check, using the owner's installed validation CLI. It may
   require network access. The gate's offline manifest check covers local shape,
   namespace, version and resource paths; it does not replace Office validation
   or an Excel host check.

## Lint and tests

Install host tools separately (never in the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select a different host tool prefix. `excel/package.json`
is private and has no runtime dependency. Source is erasable TypeScript.
Use lint exceptions only in this form, with a named rule and a reason:
`// eslint-disable-next-line <rule> -- <reason>`.

Run `nice -n 10 tools/gate.sh` from the checkout. Its Excel steps are:

- `node excel/tools/addin.mjs functions-json --check`: compare metadata with JSDoc.
- `tsc -p excel/tsconfig.json --noEmit`, plus a strict check of source and Node tests
  with host `@types/node` when available.
- ESLint with `excel/eslint.config.mjs`, strict typescript-eslint rules and zero
  warnings for source and tests; an exception syntax check; Prettier over `excel/`.
- `node excel/tools/addin.mjs check-manifest`: offline manifest consistency.
- Node custom function tests through the built wasm, including generated fixture
  replay, error cases and `excel/tests/docs.test.ts`; no running Excel is required.
- `node excel/tools/addin.mjs build target/excel/dist`: compiled add-in resources.

The gate builds wasm and exports native fixture results before the Excel tests.
To rerun all Excel tests after that preparation:

```sh
RICEMATH_MATERIALS_OPTICAL_WASM="$PWD/target/wasm/ricemath_materials_optical_wasm.wasm" RICEMATH_MATERIALS_OPTICAL_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
```

The documentation test compares each output line and names a differing line,
compares the TypeScript block with the example source, checks every metadata ID
and checks the required sections. Its mutation case verifies a changed line fails.
These tests check documentation consistency and wrapper behavior; numerical
accuracy claims remain limited to the oracle fixtures described in the wasm guide.
A successful full gate ends with `GATE GREEN`.

## Example

Run from the repository root with Node 22 or later:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_materials_optical_wasm.wasm
```

Inputs are test numbers, not a material fit. The example loads the module given
as its first argument and calls `setEngine`. It prints five formulas from different
modules, including a spilled complex result, then two error cells. Values use
12 significant digits. Excel may display fewer digits depending on cell formatting.
The output and source below are checked by `excel/tests/docs.test.ts`.

<!-- expected output of excel/examples/example.ts -->

```text
Formula | Cell value (12 significant digits; spilled cells separated by commas)
=MATOPTICAL.CAUCHY(2,1.5,{0.25,-2}) | 1.56250000000
=MATOPTICAL.SELLMEIER(2,0,{1.25,1}) | 1.63299316186
=MATOPTICAL.PHOTON_ENERGY_EV(0.5) | 2.47968396866
=MATOPTICAL.GROUP_INDEX(1,1.5,-0.1) | 1.60000000000
=MATOPTICAL.DRUDE(1,1,2,0.1) | -2.96039603960, 0.396039603960
=MATOPTICAL.PHOTON_ENERGY_EV(0) | #NUM! (lambda_um: must be finite and greater than 0)
=MATOPTICAL.HERZBERGER(2,{1}) | #VALUE! (too few arguments)
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/materials-optical.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

type Cell = number | number[][];
function show(formula: string, evaluate: () => Cell): void {
  let result: string;
  try {
    const value = evaluate();
    result =
      typeof value === "number"
        ? value.toPrecision(12)
        : value
            .map((row: number[]): string =>
              row.map((n: number): string => n.toPrecision(12)).join(", "),
            )
            .join("; ");
  } catch (error: unknown) {
    if (!(error instanceof Error) || !("code" in error)) throw error;
    result = `${String(error.code)} (${error.message})`;
  }
  console.log(`${formula} | ${result}`);
}

console.log("Formula | Cell value (12 significant digits; spilled cells separated by commas)");
show("=MATOPTICAL.CAUCHY(2,1.5,{0.25,-2})", (): Cell => f.cauchy(2, 1.5, [[0.25, -2]]));
show("=MATOPTICAL.SELLMEIER(2,0,{1.25,1})", (): Cell => f.sellmeier(2, 0, [[1.25, 1]]));
show("=MATOPTICAL.PHOTON_ENERGY_EV(0.5)", (): Cell => f.photon_energy_ev(0.5));
show("=MATOPTICAL.GROUP_INDEX(1,1.5,-0.1)", (): Cell => f.group_index(1, 1.5, -0.1));
show("=MATOPTICAL.DRUDE(1,1,2,0.1)", (): Cell => f.drude(1, 1, 2, 0.1));
show("=MATOPTICAL.PHOTON_ENERGY_EV(0)", (): Cell => f.photon_energy_ev(0));
show("=MATOPTICAL.HERZBERGER(2,{1})", (): Cell => f.herzberger(2, [[1]]));
```
