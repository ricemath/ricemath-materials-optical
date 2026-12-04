import { MaterialsOpticalError, STATUS } from "../../wasm/js/materials-optical.js";
import { call, engine } from "./engine.ts";

/**
 * Brendel-Bormann relative permittivity with Gaussian-broadened oscillators.
 * @customfunction BRENDEL_BORMANN
 * @param omega Frequency, finite and greater than zero; all frequencies use one unit.
 * @param omega_p Plasma frequency in that unit, finite and nonnegative.
 * @param f0 Dimensionless Drude strength, finite and nonnegative.
 * @param gamma0 Damping frequency in that unit, finite and nonnegative.
 * @param oscillators Rows [f, wj, g, s]: finite strength; nonnegative resonance and damping;
 * positive broadening, all frequencies in the same unit.
 * @returns Dimensionless relative permittivity, one row in field order [re, im].
 */
export function brendel_bormann(
  omega: number,
  omega_p: number,
  f0: number,
  gamma0: number,
  oscillators: number[][],
): number[][] {
  return call(() => {
    const value = engine().f64.brendelBormann(omega, omega_p, f0, gamma0, ...oscillators);
    return [[value.re, value.im]];
  });
}

/**
 * Refractive index from the Cauchy power series.
 * @customfunction CAUCHY
 * @param lambda Wavelength in the coefficient unit, finite and greater than zero.
 * @param a Dimensionless constant coefficient, finite.
 * @param terms Rows [coefficient, exponent], both finite; coefficient units match lambda.
 * @returns Dimensionless refractive index.
 */
export function cauchy(lambda: number, a: number, terms: number[][]): number {
  return call(() => engine().f64.cauchy(lambda, a, ...terms));
}

/**
 * Refractive index from the Conrady formula.
 * @customfunction CONRADY
 * @param lambda Wavelength in micrometres, finite and greater than zero.
 * @param a Dimensionless constant coefficient, finite.
 * @param b Coefficient in wavelength units, finite.
 * @param c Coefficient in wavelength units to power 3.5, finite.
 * @returns Dimensionless refractive index.
 */
export function conrady(lambda: number, a: number, b: number, c: number): number {
  return call(() => engine().f64.conrady(lambda, a, b, c));
}

/**
 * Refractive index from the Herzberger formula.
 * @customfunction HERZBERGER
 * @param lambda Wavelength in micrometres, finite and greater than zero.
 * @param c Six finite coefficients, row by row, with units matching lambda in micrometres.
 * @returns Dimensionless refractive index.
 */
export function herzberger(lambda: number, c: number[][]): number {
  return call(() => engine().f64.herzberger(lambda, ...c.flat()));
}

/** Cauchy index and wavelength derivatives.
 * @customfunction CAUCHY_DERIVATIVES
 * @param lambda Wavelength in the coefficient unit, finite and positive.
 * @param a Dimensionless constant coefficient, finite.
 * @param terms Rows [coefficient, exponent], finite; units match lambda.
 * @returns One row [n, dn, d2n], dimensionless, inverse wavelength, inverse square wavelength.
 */
export function cauchy_derivatives(lambda: number, a: number, terms: number[][]): number[][] {
  return call(() => {
    const v = engine().f64.cauchyDerivatives(lambda, a, ...terms);
    return [[v.n, v.dn, v.d2n]];
  });
}
/** Conrady index and wavelength derivatives.
 * @customfunction CONRADY_DERIVATIVES
 * @param lambda Wavelength in the coefficient unit, finite and positive.
 * @param a Dimensionless constant coefficient, finite.
 * @param b Finite coefficient in wavelength units.
 * @param c Finite coefficient in wavelength units to power 3.5.
 * @returns One row [n, dn, d2n], dimensionless, inverse wavelength, inverse square wavelength.
 */
export function conrady_derivatives(lambda: number, a: number, b: number, c: number): number[][] {
  return call(() => {
    const v = engine().f64.conradyDerivatives(lambda, a, b, c);
    return [[v.n, v.dn, v.d2n]];
  });
}
/** Herzberger index and wavelength derivatives.
 * @customfunction HERZBERGER_DERIVATIVES
 * @param lambda Wavelength in micrometres, finite and positive.
 * @param c Six finite coefficients; units match lambda in micrometres.
 * @returns One row [n, dn, d2n], dimensionless, inverse wavelength, inverse square wavelength.
 */
export function herzberger_derivatives(lambda: number, c: number[][]): number[][] {
  return call(() => {
    const v = engine().f64.herzbergerDerivatives(lambda, ...c.flat());
    return [[v.n, v.dn, v.d2n]];
  });
}
/** Group index.
 * @customfunction GROUP_INDEX
 * @param lambda Wavelength in micrometres, finite and positive.
 * @param n Dimensionless refractive index, finite and positive.
 * @param dn_dlambda First derivative in inverse micrometres, finite.
 * @returns Dimensionless group index.
 */
export function group_index(lambda: number, n: number, dn_dlambda: number): number {
  return call(() => engine().f64.groupIndex(lambda, n, dn_dlambda));
}
/** Group velocity dispersion.
 * @customfunction GROUP_VELOCITY_DISPERSION
 * @param lambda Wavelength in micrometres, finite and positive.
 * @param d2n_dlambda2 Second derivative in inverse square micrometres, finite.
 * @returns Group velocity dispersion in ps^2/km.
 */
export function group_velocity_dispersion(lambda: number, d2n_dlambda2: number): number {
  return call(() => engine().f64.groupVelocityDispersion(lambda, d2n_dlambda2));
}
/** Dispersion parameter.
 * @customfunction DISPERSION_PARAMETER
 * @param lambda Wavelength in micrometres, finite and positive.
 * @param d2n_dlambda2 Second derivative in inverse square micrometres, finite.
 * @returns Dispersion parameter in ps/(nm km).
 */
export function dispersion_parameter(lambda: number, d2n_dlambda2: number): number {
  return call(() => engine().f64.dispersionParameter(lambda, d2n_dlambda2));
}
/** Abbe number.
 * @customfunction ABBE_NUMBER
 * @param n_d Dimensionless index at the d line, finite and positive.
 * @param n_f Dimensionless index at the f line, finite and positive.
 * @param n_c Dimensionless index at the c line, finite and positive.
 * @returns Dimensionless Abbe number.
 */
export function abbe_number(n_d: number, n_f: number, n_c: number): number {
  return call(() => engine().f64.abbeNumber(n_d, n_f, n_c));
}
/** Gas refractive index.
 * @customfunction GAS
 * @param lambda Wavelength in the coefficient unit, finite and positive.
 * @param a Dimensionless constant coefficient, finite.
 * @param terms Rows [b, c], both finite; units match lambda.
 * @returns Dimensionless refractive index.
 */
export function gas(lambda: number, a: number, terms: number[][]): number {
  return call(() => engine().f64.gas(lambda, a, ...terms));
}
/** Gas index and wavelength derivatives.
 * @customfunction GAS_DERIVATIVES
 * @param lambda Wavelength in the coefficient unit, finite and positive.
 * @param a Dimensionless constant coefficient, finite.
 * @param terms Rows [b, c], both finite; units match lambda.
 * @returns One row [n, dn, d2n], dimensionless, inverse wavelength, inverse square wavelength.
 */
export function gas_derivatives(lambda: number, a: number, terms: number[][]): number[][] {
  return call(() => {
    const v = engine().f64.gasDerivatives(lambda, a, ...terms);
    return [[v.n, v.dn, v.d2n]];
  });
}
/** Retro refractive index.
 * @customfunction RETRO
 * @param lambda Wavelength in the coefficient unit, finite and positive.
 * @param c 4 finite coefficients, row by row; units match lambda.
 * @returns Dimensionless refractive index.
 */
export function retro(lambda: number, c: number[][]): number {
  return call(() => engine().f64.retro(lambda, ...c.flat()));
}
/** Retro index and wavelength derivatives.
 * @customfunction RETRO_DERIVATIVES
 * @param lambda Wavelength in the coefficient unit, finite and positive.
 * @param c 4 finite coefficients, row by row; units match lambda.
 * @returns One row [n, dn, d2n], dimensionless, inverse wavelength, inverse square wavelength.
 */
export function retro_derivatives(lambda: number, c: number[][]): number[][] {
  return call(() => {
    const v = engine().f64.retroDerivatives(lambda, ...c.flat());
    return [[v.n, v.dn, v.d2n]];
  });
}
/** Exotic refractive index.
 * @customfunction EXOTIC
 * @param lambda Wavelength in the coefficient unit, finite and positive.
 * @param c 6 finite coefficients, row by row; units match lambda.
 * @returns Dimensionless refractive index.
 */
export function exotic(lambda: number, c: number[][]): number {
  return call(() => engine().f64.exotic(lambda, ...c.flat()));
}
/** Exotic index and wavelength derivatives.
 * @customfunction EXOTIC_DERIVATIVES
 * @param lambda Wavelength in the coefficient unit, finite and positive.
 * @param c 6 finite coefficients, row by row; units match lambda.
 * @returns One row [n, dn, d2n], dimensionless, inverse wavelength, inverse square wavelength.
 */
export function exotic_derivatives(lambda: number, c: number[][]): number[][] {
  return call(() => {
    const v = engine().f64.exoticDerivatives(lambda, ...c.flat());
    return [[v.n, v.dn, v.d2n]];
  });
}
/** Read the first formula entry from the YAML subset.
 * @customfunction PARSE_FORMULA
 * @param text YAML text: formula 1 to 9, positive increasing range, 1 to 17 finite coefficients.
 * @returns One row [formula, lo, hi, C1 through C17, count, references]; range in micrometres.
 */
export function parse_formula(text: string): (number | string)[][] {
  return call(() => {
    const v = engine().f64.parseFormula(text);
    return [
      [
        v.formula,
        ...v.range,
        ...Array.from({ length: 17 }, (_, i) => v.coefficients[i] ?? 0),
        v.count,
        v.reference,
      ],
    ];
  });
}
/** Read the first tabulated n or nk item from the YAML subset.
 * @customfunction PARSE_TABULATED
 * @param text YAML text with finite rows and strictly increasing wavelengths.
 * @param out Output row capacity, finite whole number from 0 to 33554431.
 * @returns One row [count, lambda1, n1, k1, ...]; wavelength in source units, n and k dimensionless.
 */
export function parse_tabulated(text: string, out: number): number[][] {
  return call(() => {
    if (!Number.isInteger(out) || out < 0 || out >= 2 ** 25) {
      throw new MaterialsOpticalError(
        STATUS.BAD_CALL,
        "bad_call",
        "out",
        "requires an integer in [0, 2^25)",
      );
    }
    const v = engine().f64.parseTabulated(out, text);
    return [[v.count, ...v.rows.flatMap((r) => [r.lambda, r.n, r.k])]];
  });
}
/** Convert relative permittivity to refractive index and extinction.
 * @customfunction NK_FROM_PERMITTIVITY
 * @param eps Two dimensionless components [re, im], finite; im nonnegative.
 * @returns One dimensionless row [n, k].
 */
export function nk_from_permittivity(eps: number[][]): number[][] {
  return call(() => {
    const values = eps.flat();
    if (values.length !== 2)
      throw new MaterialsOpticalError(
        STATUS.BAD_CALL,
        "bad_call",
        "eps",
        "requires two components",
      );
    const v = engine().f64.nkFromPermittivity(values[0] ?? NaN, values[1] ?? NaN);
    return [[v.n, v.k]];
  });
}
/** Convert refractive index and extinction to relative permittivity.
 * @customfunction PERMITTIVITY_FROM_NK
 * @param n Dimensionless n, finite and nonnegative.
 * @param k Dimensionless k, finite and nonnegative.
 * @returns One dimensionless row [re, im].
 */
export function permittivity_from_nk(n: number, k: number): number[][] {
  return call(() => {
    const v = engine().f64.permittivityFromNk(n, k);
    return [[v.re, v.im]];
  });
}
/** Absorption coefficient.
 * @customfunction ABSORPTION_COEFFICIENT
 * @param k Dimensionless extinction coefficient, finite and nonnegative.
 * @param lambda Wavelength in the coefficient unit, finite and positive.
 * @returns Absorption in inverse wavelength units.
 */
export function absorption_coefficient(k: number, lambda: number): number {
  return call(() => engine().f64.absorptionCoefficient(k, lambda));
}
/** Convert vacuum wavelength to photon energy.
 * @customfunction PHOTON_ENERGY_EV
 * @param lambda_um Vacuum wavelength in micrometres, finite and positive.
 * @returns Photon energy in eV.
 */
export function photon_energy_ev(lambda_um: number): number {
  return call(() => engine().f64.photonEnergyEv(lambda_um));
}
/** Convert photon energy to vacuum wavelength.
 * @customfunction WAVELENGTH_UM
 * @param energy_ev Photon energy in eV, finite and positive.
 * @returns Vacuum wavelength in micrometres.
 */
export function wavelength_um(energy_ev: number): number {
  return call(() => engine().f64.wavelengthUm(energy_ev));
}
/** Extinction coefficient.
 * @customfunction EXTINCTION_COEFFICIENT
 * @param alpha Absorption in inverse wavelength units, finite and nonnegative.
 * @param lambda Wavelength in the coefficient unit, finite and positive.
 * @returns Dimensionless extinction coefficient.
 */
export function extinction_coefficient(alpha: number, lambda: number): number {
  return call(() => engine().f64.extinctionCoefficient(alpha, lambda));
}

/** Convert Vacuum wavelength in micrometres to Wavenumber per cm.
 * @customfunction WAVENUMBER_PER_CM
 * @param lambda_um Vacuum wavelength in micrometres, finite and positive.
 * @returns Wavenumber per cm.
 */
export function wavenumber_per_cm(lambda_um: number): number {
  return call(() => engine().f64.wavenumberPerCm(lambda_um));
}
/** Convert Wavenumber per cm to Vacuum wavelength in micrometres.
 * @customfunction WAVELENGTH_FROM_WAVENUMBER_UM
 * @param wavenumber_per_cm Wavenumber per cm, finite and positive.
 * @returns Vacuum wavelength in micrometres.
 */
export function wavelength_from_wavenumber_um(wavenumber_per_cm: number): number {
  return call(() => engine().f64.wavelengthFromWavenumberUm(wavenumber_per_cm));
}
/** Convert Vacuum wavelength in micrometres to Frequency in THz.
 * @customfunction FREQUENCY_THZ
 * @param lambda_um Vacuum wavelength in micrometres, finite and positive.
 * @returns Frequency in THz.
 */
export function frequency_thz(lambda_um: number): number {
  return call(() => engine().f64.frequencyThz(lambda_um));
}
/** Convert Frequency in THz to Vacuum wavelength in micrometres.
 * @customfunction WAVELENGTH_FROM_FREQUENCY_UM
 * @param frequency_thz Frequency in THz, finite and positive.
 * @returns Vacuum wavelength in micrometres.
 */
export function wavelength_from_frequency_um(frequency_thz: number): number {
  return call(() => engine().f64.wavelengthFromFrequencyUm(frequency_thz));
}
/** Relative permittivity from the drude model.
 * @customfunction DRUDE
 * @param omega Frequency, finite and positive; all frequencies use one unit.
 * @param eps_inf Dimensionless background permittivity, finite.
 * @param omega_p Plasma frequency in the same unit, finite and nonnegative.
 * @param gamma Damping frequency in the same unit, finite and nonnegative.
 * @returns One dimensionless row [re, im].
 */
export function drude(omega: number, eps_inf: number, omega_p: number, gamma: number): number[][] {
  return call(() => {
    const v = engine().f64.drude(omega, eps_inf, omega_p, gamma);
    return [[v.re, v.im]];
  });
}
/** Relative permittivity from the lorentz model.
 * @customfunction LORENTZ
 * @param omega Frequency, finite and positive; all frequencies use one unit.
 * @param eps_inf Dimensionless background permittivity, finite.
 * @param oscillators Rows [strength, resonance, damping]: finite strength; finite nonnegative frequencies in the same unit.
 * @returns One dimensionless row [re, im].
 */
export function lorentz(omega: number, eps_inf: number, oscillators: number[][]): number[][] {
  return call(() => {
    const v = engine().f64.lorentz(omega, eps_inf, ...oscillators);
    return [[v.re, v.im]];
  });
}
/** Relative permittivity from the drude-lorentz model.
 * @customfunction DRUDE_LORENTZ
 * @param omega Frequency, finite and positive; all frequencies use one unit.
 * @param omega_p Plasma frequency in the same unit, finite and nonnegative.
 * @param f0 Dimensionless free-electron strength, finite and nonnegative.
 * @param gamma0 Damping frequency in the same unit, finite and nonnegative.
 * @param oscillators Rows [strength, resonance, damping]: finite strength; finite nonnegative frequencies in the same unit.
 * @returns One dimensionless row [re, im].
 */
export function drude_lorentz(
  omega: number,
  omega_p: number,
  f0: number,
  gamma0: number,
  oscillators: number[][],
): number[][] {
  return call(() => {
    const v = engine().f64.drudeLorentz(omega, omega_p, f0, gamma0, ...oscillators);
    return [[v.re, v.im]];
  });
}
/** Relative permittivity from the tauc-lorentz model.
 * @customfunction TAUC_LORENTZ
 * @param energy Energy, finite and positive; all energies use one unit.
 * @param eps_inf Dimensionless background permittivity, finite.
 * @param a Amplitude in energy units, finite and nonnegative.
 * @param e0 Resonance energy, finite and positive.
 * @param c Broadening energy, finite and positive, less than 2 e0.
 * @param eg Gap energy, finite and nonnegative.
 * @returns One dimensionless row [re, im].
 */
export function tauc_lorentz(
  energy: number,
  eps_inf: number,
  a: number,
  e0: number,
  c: number,
  eg: number,
): number[][] {
  return call(() => {
    const v = engine().f64.taucLorentz(energy, eps_inf, a, e0, c, eg);
    return [[v.re, v.im]];
  });
}
/** Refractive index from polynomial.
 * @customfunction POLYNOMIAL
 * @param lambda Wavelength in the coefficient unit, finite and positive.
 * @param a Dimensionless constant coefficient, finite.
 * @param terms Rows [coefficient, exponent], both finite; units match lambda.
 * @returns Dimensionless refractive index.
 */
export function polynomial(lambda: number, a: number, terms: number[][]): number {
  return call(() => engine().f64.polynomial(lambda, a, ...terms));
}
/** Index and wavelength derivatives from polynomial.
 * @customfunction POLYNOMIAL_DERIVATIVES
 * @param lambda Wavelength in the coefficient unit, finite and positive.
 * @param a Dimensionless constant coefficient, finite.
 * @param terms Rows [coefficient, exponent], both finite; units match lambda.
 * @returns One row [n, dn, d2n]: dimensionless, inverse wavelength, inverse square wavelength.
 */
export function polynomial_derivatives(lambda: number, a: number, terms: number[][]): number[][] {
  return call(() => {
    const v = engine().f64.polynomialDerivatives(lambda, a, ...terms);
    return [[v.n, v.dn, v.d2n]];
  });
}
/** Refractive index from sellmeier.
 * @customfunction SELLMEIER
 * @param lambda Wavelength in the coefficient unit, finite and positive.
 * @param a Dimensionless constant coefficient, finite.
 * @param terms Rows [dimensionless strength, resonance wavelength], finite; resonance nonnegative.
 * @returns Dimensionless refractive index.
 */
export function sellmeier(lambda: number, a: number, terms: number[][]): number {
  return call(() => engine().f64.sellmeier(lambda, a, ...terms));
}
/** Index and wavelength derivatives from sellmeier.
 * @customfunction SELLMEIER_DERIVATIVES
 * @param lambda Wavelength in the coefficient unit, finite and positive.
 * @param a Dimensionless constant coefficient, finite.
 * @param terms Rows [dimensionless strength, resonance wavelength], finite; resonance nonnegative.
 * @returns One row [n, dn, d2n]: dimensionless, inverse wavelength, inverse square wavelength.
 */
export function sellmeier_derivatives(lambda: number, a: number, terms: number[][]): number[][] {
  return call(() => {
    const v = engine().f64.sellmeierDerivatives(lambda, a, ...terms);
    return [[v.n, v.dn, v.d2n]];
  });
}
/** Refractive index from sellmeier2.
 * @customfunction SELLMEIER2
 * @param lambda Wavelength in the coefficient unit, finite and positive.
 * @param a Dimensionless constant coefficient, finite.
 * @param terms Rows [dimensionless strength, squared resonance wavelength], finite; resonance nonnegative.
 * @returns Dimensionless refractive index.
 */
export function sellmeier2(lambda: number, a: number, terms: number[][]): number {
  return call(() => engine().f64.sellmeier2(lambda, a, ...terms));
}
/** Refractive index from formula 4.
 * @customfunction FORMULA4
 * @param lambda Wavelength in the coefficient unit, finite and positive.
 * @param c 17 finite coefficients C1 to C17, row by row; C4 and C8 nonnegative; units match lambda.
 * @returns Dimensionless refractive index.
 */
export function formula4(lambda: number, c: number[][]): number {
  return call(() => engine().f64.formula4(lambda, ...c.flat()));
}
/** Formula 4 index and wavelength derivatives.
 * @customfunction FORMULA4_DERIVATIVES
 * @param lambda Wavelength in the coefficient unit, finite and positive.
 * @param c 17 finite coefficients C1 to C17, row by row; C4 and C8 nonnegative; units match lambda.
 * @returns One row [n, dn, d2n]: dimensionless, inverse wavelength, inverse square wavelength.
 */
export function formula4_derivatives(lambda: number, c: number[][]): number[][] {
  return call(() => {
    const v = engine().f64.formula4Derivatives(lambda, ...c.flat());
    return [[v.n, v.dn, v.d2n]];
  });
}
function integer(value: number, limit: number, name: string): number {
  if (!Number.isInteger(value) || value < 0 || value >= limit)
    throw new MaterialsOpticalError(STATUS.BAD_CALL, "bad_call", name, "integer outside range");
  return value;
}
function materialRow(
  v: ReturnType<ReturnType<typeof engine>["f64"]["material"]>,
): (number | string)[][] | false {
  return v
    ? [
        [
          v.formula,
          ...v.range,
          ...Array.from({ length: 17 }, (_, i) => v.coefficients[i] ?? 0),
          v.name,
          v.reference,
        ],
      ]
    : false;
}
/** Evaluate refractiveindex.info formula 1 to 9.
 * @customfunction EVALUATE
 * @param formula Dimensionless formula number, finite integer 1 to 9.
 * @param coefficients At most 17 finite coefficients C1 onward, row by row; units match lambda.
 * @param lambda Wavelength in the coefficient unit, finite and positive.
 * @returns Dimensionless refractive index.
 */
export function evaluate(formula: number, coefficients: number[][], lambda: number): number {
  return call(() =>
    engine().f64.evaluate(integer(formula, 256, "formula"), lambda, ...coefficients.flat()),
  );
}
/** Look up a built-in material by index.
 * @customfunction MATERIAL
 * @param index Dimensionless index, finite integer in [0, 33554432); records 0 to 12 exist.
 * @returns One row [formula, lo, hi, C1 through C17, name, reference]; range in micrometres, absent coefficients zero; FALSE if absent.
 */
export function material(index: number): (number | string)[][] | false {
  return call(() => materialRow(engine().f64.material(integer(index, 2 ** 25, "index"))));
}
/** Look up a built-in material by exact name.
 * @customfunction FIND
 * @param name Exact material name, case and spaces count; unitless text.
 * @returns One row [formula, lo, hi, C1 through C17, name, reference]; range in micrometres, absent coefficients zero; FALSE if absent.
 */
export function find(name: string): (number | string)[][] | false {
  return call(() => materialRow(engine().f64.find(name)));
}
/** Refractive index of a built-in material.
 * @customfunction REFRACTIVE_INDEX
 * @param material Dimensionless material index, finite integer in [0, 33554432); records 0 to 12 exist.
 * @param lambda_um Wavelength in micrometres, finite and inside the material range.
 * @returns Dimensionless refractive index.
 */
export function refractive_index(material: number, lambda_um: number): number {
  return call(() =>
    engine().f64.refractiveIndex(integer(material, 2 ** 25, "material"), lambda_um),
  );
}
/** Interpolate a refractive index table without extrapolation.
 * @customfunction INTERPOLATE_NK
 * @param lambda Wavelength in the coefficient unit, finite and positive.
 * @param table At least two [wavelength, n, k] rows: positive wavelengths strictly increasing; n and k finite nonnegative; lambda inside range.
 * @returns One dimensionless row [n, k].
 */
export function interpolate_nk(lambda: number, table: number[][]): number[][] {
  return call(() => {
    const v = engine().f64.interpolateNk(lambda, ...table);
    return [[v.n, v.k]];
  });
}
/** Kramers-Kronig transform of piecewise linear loss.
 * @customfunction KK_EPS1
 * @param energy Energy, finite and nonnegative; all energies use one unit.
 * @param eps_inf Dimensionless background permittivity, finite.
 * @param table At least two [energy, eps2] rows: positive strictly increasing energies; finite nonnegative dimensionless loss; zero loss outside table.
 * @returns Dimensionless real relative permittivity.
 */
export function kk_eps1(energy: number, eps_inf: number, table: number[][]): number {
  return call(() => engine().f64.kkEps1(energy, eps_inf, ...table));
}
