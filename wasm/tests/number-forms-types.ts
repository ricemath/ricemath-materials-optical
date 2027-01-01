// Compile the public input and result contracts for every numeric result shape.
import type { Precision, Ratio, Complex, Derivatives, NK, ParsedFormula, ParsedTable } from '../js/materials-optical.js';

declare const m: Precision;
const rounded: number = m.photonEnergyEvRatio(2n);
const integer: number = m.photonEnergyEvI64(2n);
const exact: Ratio = m.wavenumberPerCmRatio({ num: 3n, den: 2n });
const exactInteger: Ratio = m.abbeNumberI64(2n, 3n, 1n);
const single: number = m.photonEnergyEvF32(2);
const rows: number = m.cauchyRatio(2n, { num: 3n, den: 2n }, [1n, -2n]);
const complex: Complex = m.lorentzRatio(2n, 1n, [1n, 3n, 1n]);
const derivatives: Derivatives = m.conradyDerivativesRatio(2n, 1n, 0n, 0n);
const nk: NK = m.interpolateNkRatio(1n, [1n, 2n, 0n], [2n, 2n, 0n]);
const formula: ParsedFormula = m.parseFormulaF32('');
const table: ParsedTable = m.parseTabulatedF32(2, '');
const index: number = m.refractiveIndexRatio(0, 1n);
const dispatch: number = m.evaluateRatio(5, 2n, 1n, 0n, 0n);
void [rounded, integer, exact, exactInteger, single, rows, complex, derivatives, nk, formula, table, index, dispatch];
