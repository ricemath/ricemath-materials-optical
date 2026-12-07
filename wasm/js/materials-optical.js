// JavaScript wrapper of the optical materials WebAssembly module (ES module, Node 22 and browsers).
// The wrapper computes nothing: every number comes from the module. No static import; load() with
// no argument reads the packaged materials-optical.wasm file next to this file (Node: file read,
// browser: fetch of that URL only).

/**
 * Result object types are in materials-optical.d.ts.
 * @typedef {{formula: number, range: readonly number[], coefficients: readonly number[], name: string, reference: string}} Material
 * @typedef {{call: (name: string, args?: readonly any[]) => any} & Record<string, (...args: any[]) => any>} Precision
 * @typedef {{version: string, exports: WebAssembly.Exports, functionNames: readonly string[], f64: Precision, f32: Precision}} Loaded
 */

/** Status codes of the C library kinds, and the status of a wrong call. */
export const STATUS = Object.freeze({ OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NULL_POINTER: 3, PANIC: 4, UNKNOWN_ERROR: 5, BAD_CALL: 100 });

/** Error of a call: `status`, `code` (name of the kind), `input` (field of the detail record) and `reason`. */
export class MaterialsOpticalError extends Error {
  /**
   * @param {number} status
   * @param {string} code
   * @param {string} input
   * @param {string} reason
   */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ''}: ${reason}`);
    this.name = 'MaterialsOpticalError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

/** Result shapes: a field list, or the name of a special reader. */
const SHAPES = { complex: ['re', 'im'], nk: ['n', 'k'], deriv: ['n', 'dn', 'd2n'] };

/*
 * The member table: member, function name, argument names, result shape.
 * An argument name with "..." takes the rest of the list (numbers or rows of numbers);
 * a name with "$" is a text sent as UTF-8 bytes.
 */
const TABLE = [
  ['brendelBormann', 'brendel_bormann', 'omega omegaP f0 gamma0 ...oscillators', 'complex'],
  ['cauchy', 'cauchy', 'lambda a ...terms', 'n'],
  ['conrady', 'conrady', 'lambda a b c', 'n'],
  ['herzberger', 'herzberger', 'lambda ...coefficients', 'n'],
  ['cauchyDerivatives', 'cauchy_derivatives', 'lambda a ...terms', 'deriv'],
  ['conradyDerivatives', 'conrady_derivatives', 'lambda a b c', 'deriv'],
  ['herzbergerDerivatives', 'herzberger_derivatives', 'lambda ...coefficients', 'deriv'],
  ['groupIndex', 'group_index', 'lambda n dnDlambda', 'n'],
  ['groupVelocityDispersion', 'group_velocity_dispersion', 'lambda d2nDlambda2', 'n'],
  ['dispersionParameter', 'dispersion_parameter', 'lambda d2nDlambda2', 'n'],
  ['abbeNumber', 'abbe_number', 'nD nF nC', 'n'],
  ['gas', 'gas', 'lambda a ...terms', 'n'],
  ['retro', 'retro', 'lambda ...coefficients', 'n'],
  ['exotic', 'exotic', 'lambda ...coefficients', 'n'],
  ['gasDerivatives', 'gas_derivatives', 'lambda a ...terms', 'deriv'],
  ['retroDerivatives', 'retro_derivatives', 'lambda ...coefficients', 'deriv'],
  ['exoticDerivatives', 'exotic_derivatives', 'lambda ...coefficients', 'deriv'],
  ['parseFormula', 'parse_formula', '$text', 'formula'],
  ['parseTabulated', 'parse_tabulated', 'capacity $text', 'table'],
  ['nkFromPermittivity', 'nk_from_permittivity', 'epsRe epsIm', 'nk'],
  ['permittivityFromNk', 'permittivity_from_nk', 'n k', 'complex'],
  ['absorptionCoefficient', 'absorption_coefficient', 'k lambda', 'n'],
  ['photonEnergyEv', 'photon_energy_ev', 'lambdaUm', 'n'],
  ['wavelengthUm', 'wavelength_um', 'energyEv', 'n'],
  ['extinctionCoefficient', 'extinction_coefficient', 'alpha lambda', 'n'],
  ['wavenumberPerCm', 'wavenumber_per_cm', 'lambdaUm', 'n'],
  ['wavelengthFromWavenumberUm', 'wavelength_from_wavenumber_um', 'wavenumberPerCm', 'n'],
  ['frequencyThz', 'frequency_thz', 'lambdaUm', 'n'],
  ['wavelengthFromFrequencyUm', 'wavelength_from_frequency_um', 'frequencyThz', 'n'],
  ['drude', 'drude', 'omega epsInf omegaP gamma', 'complex'],
  ['taucLorentz', 'tauc_lorentz', 'energy epsInf a e0 c eg', 'complex'],
  ['lorentz', 'lorentz', 'omega epsInf ...oscillators', 'complex'],
  ['drudeLorentz', 'drude_lorentz', 'omega omegaP f0 gamma0 ...oscillators', 'complex'],
  ['polynomial', 'polynomial', 'lambda a ...terms', 'n'],
  ['polynomialDerivatives', 'polynomial_derivatives', 'lambda a ...terms', 'deriv'],
  ['sellmeier', 'sellmeier', 'lambda a ...terms', 'n'],
  ['sellmeier2', 'sellmeier2', 'lambda a ...terms', 'n'],
  ['sellmeierDerivatives', 'sellmeier_derivatives', 'lambda a ...terms', 'deriv'],
  ['formula4', 'formula4', 'lambda ...coefficients', 'n'],
  ['formula4Derivatives', 'formula4_derivatives', 'lambda ...coefficients', 'deriv'],
  ['evaluate', 'evaluate', 'formula lambda ...coefficients', 'n'],
  ['material', 'material', 'index', 'material'],
  ['find', 'find', '$name', 'material'],
  ['refractiveIndex', 'refractive_index', 'material lambdaUm', 'n'],
  ['interpolateNk', 'interpolate_nk', 'lambda ...table', 'nk'],
  ['kkEps1', 'kk_eps1', 'energy epsInf ...table', 'n'],
];

const encoder = new TextEncoder();
const decoder = new TextDecoder();

/**
 * @param {readonly number[]} values
 * @returns {string}
 */
function text(values) {
  return decoder.decode(Uint8Array.from(values));
}

/**
 * @param {readonly number[]} r
 * @returns {Material | null}
 */
function readMaterial(r) {
  if (r[0] === 0) return null;
  const count = r[4];
  const nameLength = r[5 + count];
  const start = 6 + count;
  return Object.freeze({
    formula: r[1],
    range: Object.freeze([r[2], r[3]]),
    coefficients: Object.freeze(r.slice(5, 5 + count)),
    name: text(r.slice(start, start + nameLength)),
    reference: text(r.slice(start + nameLength)),
  });
}

/**
 * Turn the result list of a function into its result object.
 * @param {string} shape
 * @param {readonly number[]} r
 * @returns {any}
 */
function readResult(shape, r) {
  if (shape === 'n') return r[0];
  if (shape === 'material') return readMaterial(r);
  if (shape === 'formula') {
    const count = r[20];
    return Object.freeze({
      formula: r[0],
      range: Object.freeze([r[1], r[2]]),
      coefficients: Object.freeze(r.slice(3, 3 + count)),
      count,
      reference: text(r.slice(21)),
    });
  }
  if (shape === 'table') {
    const rows = [];
    for (let i = 0; i < r[0]; i += 1) {
      const at = 1 + 3 * i;
      rows.push(Object.freeze({ lambda: r[at], n: r[at + 1], k: r[at + 2] }));
    }
    return Object.freeze({ count: r[0], rows: Object.freeze(rows) });
  }
  const fields = SHAPES[/** @type {'nk'} */ (shape)];
  return Object.freeze(Object.fromEntries(fields.map((field, i) => [field, r[i]])));
}

/**
 * Flatten the arguments of a function into the list of values.
 * @param {string} spec
 * @param {readonly any[]} args
 * @returns {number[]}
 */
function flatten(spec, args) {
  /** @type {number[]} */
  const values = [];
  spec.split(' ').forEach((name, i) => {
    if (name.startsWith('...')) values.push(...args.slice(i).flat());
    else if (name.startsWith('$')) values.push(...encoder.encode(String(args[i])));
    else values.push(args[i]);
  });
  return values;
}

/**
 * Build the precision object of one call export.
 * @param {WebAssembly.Exports} ex
 * @param {readonly string[]} names
 * @param {string} callName
 * @returns {Precision}
 */
function precision(ex, names, callName) {
  const run = /** @type {(n: number) => number} */ (ex[callName]);
  const memory = /** @type {WebAssembly.Memory} */ (ex.memory);
  const u32 = (/** @type {string} */ name) => /** @type {() => number} */ (ex[`rm_materialsoptical_wasm_${name}`])();
  const raw = /** @type {(n: number) => number} */ (ex.rm_materialsoptical_wasm_args);

  /** @param {number} status */
  function fail(status) {
    const at = u32('error_ptr');
    const bytes = new Uint8Array(memory.buffer);
    const cstring = (/** @type {number} */ from, /** @type {number} */ size) => {
      let end = from;
      while (end < from + size && bytes[end] !== 0) end += 1;
      return decoder.decode(bytes.subarray(from, end));
    };
    const code = cstring(
      /** @type {(s: number) => number} */ (ex.rm_materialsoptical_wasm_status_name)(status),
      64,
    );
    return new MaterialsOpticalError(status, code, cstring(at + 48, 32), cstring(at + 80, 128));
  }

  /**
   * @param {string} name
   * @param {readonly any[]} [args]
   * @returns {any}
   */
  function call(name, args = []) {
    const index = names.indexOf(name);
    const row = TABLE.find((entry) => entry[1] === name);
    if (index < 0 || row === undefined) {
      throw new MaterialsOpticalError(STATUS.BAD_CALL, 'bad_call', '', `unknown function ${name}`);
    }
    const values = flatten(row[2], args);
    const ptr = raw(values.length);
    if (ptr === 0 && values.length > 0) {
      throw new MaterialsOpticalError(STATUS.BAD_CALL, 'bad_call', '', 'argument list too long');
    }
    new Float64Array(memory.buffer, ptr, values.length).set(values);
    const status = run(index);
    if (status !== 0) throw fail(status);
    const length = u32('result_len');
    const result = Array.from(new Float64Array(memory.buffer, u32('result_ptr'), length));
    return readResult(row[3], result);
  }

  /** @type {Precision} */
  const out = { call };
  for (const [member, name] of TABLE) {
    out[member] = (/** @type {any[]} */ ...args) => call(name, args);
  }
  return Object.freeze(out);
}

/**
 * Read a nul-terminated text of the module.
 * @param {WebAssembly.Exports} ex
 * @param {number} at
 * @returns {string}
 */
function cstr(ex, at) {
  const bytes = new Uint8Array(/** @type {WebAssembly.Memory} */ (ex.memory).buffer);
  let end = at;
  while (bytes[end] !== 0) end += 1;
  return decoder.decode(bytes.subarray(at, end));
}

/** File name of the module packaged next to this file. */
const WASM_FILE = 'materials-optical.wasm';

/**
 * Read the bytes of the packaged module: Node reads the file, a browser fetches the URL.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(WASM_FILE, import.meta.url);
  const proc = /** @type {{process?: {versions?: {node?: string}}}} */ (/** @type {unknown} */ (globalThis)).process;
  if (url.protocol === 'file:' && proc?.versions?.node) {
    // Module names in variables: no static import, and no Node type declarations needed.
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    const { readFile } = await import(fsName);
    const { fileURLToPath } = await import(urlName);
    return readFile(fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Load the module. With no argument, load the materials-optical.wasm file packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<Loaded>}
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  const instance =
    source instanceof WebAssembly.Module
      ? await WebAssembly.instantiate(source, {})
      : (await WebAssembly.instantiate(/** @type {BufferSource} */ (source), {})).instance;
  const ex = instance.exports;
  const count = /** @type {() => number} */ (ex.rm_materialsoptical_wasm_function_count)();
  const nameOf = /** @type {(n: number) => number} */ (ex.rm_materialsoptical_wasm_function_name);
  const functionNames = [];
  for (let i = 0; i < count; i += 1) functionNames.push(cstr(ex, nameOf(i)));
  Object.freeze(functionNames);
  return Object.freeze({
    version: cstr(ex, /** @type {() => number} */ (ex.rm_materialsoptical_wasm_version)()),
    exports: ex,
    functionNames,
    f64: precision(ex, functionNames, 'rm_materialsoptical_wasm_call'),
    f32: precision(ex, functionNames, 'rm_materialsoptical_wasm_call_f32'),
  });
}
