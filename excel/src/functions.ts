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
 * @param lambda Wavelength in the coefficient unit, finite and greater than zero.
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
