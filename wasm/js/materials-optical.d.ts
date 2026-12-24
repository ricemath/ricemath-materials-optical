// Hand-written declarations of wasm/js/materials-optical.js.

export interface Complex { readonly re: number; readonly im: number }
export interface NK { readonly n: number; readonly k: number }
export interface Derivatives { readonly n: number; readonly dn: number; readonly d2n: number }
export interface ParsedFormula { readonly formula: number; readonly range: readonly number[]; readonly coefficients: readonly number[]; readonly count: number; readonly reference: string }
export interface TableRow { readonly lambda: number; readonly n: number; readonly k: number }
export interface ParsedTable { readonly count: number; readonly rows: readonly TableRow[] }
export interface Material { readonly formula: number; readonly range: readonly number[]; readonly coefficients: readonly number[]; readonly name: string; readonly reference: string }

/** A list of numbers, or rows of numbers. */
export type Rows = ReadonlyArray<number | readonly number[]>;

export const STATUS: Readonly<{ OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NULL_POINTER: 3; PANIC: 4; UNKNOWN_ERROR: 5; BAD_CALL: 100 }>;

export class MaterialsOpticalError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  readonly status: number;
  readonly code: string;
  readonly input: string;
  readonly reason: string;
}

export interface Functions {
  brendelBormann(omega: number, omegaP: number, f0: number, gamma0: number, ...oscillators: Rows): Complex;
  cauchy(lambda: number, a: number, ...terms: Rows): number;
  conrady(lambda: number, a: number, b: number, c: number): number;
  conrady(lambda: number | Measured, a: number | Measured, b: number | Measured, c: number | Measured): MeasuredResult;
  herzberger(lambda: number, ...coefficients: number[]): number;
  cauchyDerivatives(lambda: number, a: number, ...terms: Rows): Derivatives;
  conradyDerivatives(lambda: number, a: number, b: number, c: number): Derivatives;
  conradyDerivatives(lambda: number | Measured, a: number | Measured, b: number | Measured, c: number | Measured): MeasuredDerivatives;
  herzbergerDerivatives(lambda: number, ...coefficients: number[]): Derivatives;
  groupIndex(lambda: number, n: number, dnDlambda: number): number;
  groupIndex(lambda: number | Measured, n: number | Measured, dnDlambda: number | Measured): MeasuredResult;
  groupVelocityDispersion(lambda: number, d2nDlambda2: number): number;
  groupVelocityDispersion(lambda: number | Measured, d2nDlambda2: number | Measured): MeasuredResult;
  dispersionParameter(lambda: number, d2nDlambda2: number): number;
  dispersionParameter(lambda: number | Measured, d2nDlambda2: number | Measured): MeasuredResult;
  abbeNumber(nD: number, nF: number, nC: number): number;
  abbeNumber(nD: number | Measured, nF: number | Measured, nC: number | Measured): MeasuredResult;
  gas(lambda: number, a: number, ...terms: Rows): number;
  retro(lambda: number, ...coefficients: number[]): number;
  exotic(lambda: number, ...coefficients: number[]): number;
  gasDerivatives(lambda: number, a: number, ...terms: Rows): Derivatives;
  retroDerivatives(lambda: number, ...coefficients: number[]): Derivatives;
  exoticDerivatives(lambda: number, ...coefficients: number[]): Derivatives;
  parseFormula(text: string): ParsedFormula;
  parseTabulated(capacity: number, text: string): ParsedTable;
  nkFromPermittivity(epsRe: number, epsIm: number): NK;
  permittivityFromNk(n: number, k: number): Complex;
  permittivityFromNk(n: number | Measured, k: number | Measured): MeasuredComplex;
  absorptionCoefficient(k: number, lambda: number): number;
  absorptionCoefficient(k: number | Measured, lambda: number | Measured): MeasuredResult;
  photonEnergyEv(lambdaUm: number): number;
  photonEnergyEv(lambdaUm: number | Measured): MeasuredResult;
  wavelengthUm(energyEv: number): number;
  wavelengthUm(energyEv: number | Measured): MeasuredResult;
  extinctionCoefficient(alpha: number, lambda: number): number;
  extinctionCoefficient(alpha: number | Measured, lambda: number | Measured): MeasuredResult;
  wavenumberPerCm(lambdaUm: number): number;
  wavenumberPerCm(lambdaUm: number | Measured): MeasuredResult;
  wavelengthFromWavenumberUm(wavenumberPerCm: number): number;
  wavelengthFromWavenumberUm(wavenumberPerCm: number | Measured): MeasuredResult;
  frequencyThz(lambdaUm: number): number;
  frequencyThz(lambdaUm: number | Measured): MeasuredResult;
  wavelengthFromFrequencyUm(frequencyThz: number): number;
  wavelengthFromFrequencyUm(frequencyThz: number | Measured): MeasuredResult;
  drude(omega: number, epsInf: number, omegaP: number, gamma: number): Complex;
  drude(omega: number | Measured, epsInf: number | Measured, omegaP: number | Measured, gamma: number | Measured): MeasuredComplex;
  taucLorentz(energy: number, epsInf: number, a: number, e0: number, c: number, eg: number): Complex;
  taucLorentz(energy: number | Measured, epsInf: number | Measured, a: number | Measured, e0: number | Measured, c: number | Measured, eg: number | Measured): MeasuredComplex;
  lorentz(omega: number, epsInf: number, ...oscillators: Rows): Complex;
  drudeLorentz(omega: number, omegaP: number, f0: number, gamma0: number, ...oscillators: Rows): Complex;
  polynomial(lambda: number, a: number, ...terms: Rows): number;
  polynomialDerivatives(lambda: number, a: number, ...terms: Rows): Derivatives;
  sellmeier(lambda: number, a: number, ...terms: Rows): number;
  sellmeier2(lambda: number, a: number, ...terms: Rows): number;
  sellmeierDerivatives(lambda: number, a: number, ...terms: Rows): Derivatives;
  formula4(lambda: number, ...coefficients: number[]): number;
  formula4Derivatives(lambda: number, ...coefficients: number[]): Derivatives;
  evaluate(formula: number, lambda: number, ...coefficients: number[]): number;
  material(index: number): Material | null;
  find(name: string): Material | null;
  refractiveIndex(material: number, lambdaUm: number): number;
  refractiveIndex(material: number, lambdaUm: number | Measured): MeasuredResult;
  interpolateNk(lambda: number, ...table: Rows): NK;
  kkEps1(energy: number, epsInf: number, ...table: Rows): number;
}

export interface Precision extends Functions {
  call(name: string, args?: readonly unknown[]): unknown;
}

export interface Loaded { readonly version: string; readonly exports: WebAssembly.Exports; readonly functionNames: readonly string[]; readonly f64: Precision; readonly f32: Precision }

/** With no argument, load the materials-optical.wasm file packaged next to the .js file. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Loaded>;

// ---- measured types (generated by tools/gen_wasm_overloads.py) ----
/** A measured input: a nominal value and its standard deviation. Inputs are independent. */
export interface Measured { readonly value: number; readonly stdDev: number }
/** Nominal value, standard deviation and the full gradient in plain argument order. */
export interface MeasuredValue { readonly value: number; readonly stdDev: number; readonly gradient: readonly number[] }
/** Result of a measured call with one output; `warnings` names the inputs near a limit. */
export interface MeasuredResult extends MeasuredValue { readonly warnings: readonly string[] }
/** Complex result; an unavailable part is null, with its reason in `unavailable`. */
export interface MeasuredComplex {
  readonly re: MeasuredValue | null; readonly im: MeasuredValue | null; readonly warnings: readonly string[]; readonly unavailable: Readonly<Record<string, string>>
}
/** Index and derivatives; an unavailable part is null, with its reason in `unavailable`. */
export interface MeasuredDerivatives {
  readonly n: MeasuredValue | null; readonly dn: MeasuredValue | null;
  readonly d2n: MeasuredValue | null; readonly warnings: readonly string[]; readonly unavailable: Readonly<Record<string, string>>
}
