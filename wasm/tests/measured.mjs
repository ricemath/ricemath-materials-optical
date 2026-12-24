// Given measured records, When the wasm exports run, Then values, standard deviations and
// gradients agree with tests/data/uncertain_reference.tsv, and errors and warnings are as specified.
// Run: node --test wasm/tests/measured.mjs [module.wasm]
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import test from 'node:test';
import { load, MaterialsOpticalError } from '../js/materials-optical.js';

const wasm = await readFile(process.env.WASM_FILE ?? 'target/wasm/ricemath_materials_optical_wasm.wasm');
const { f64, f32 } = await load(wasm);
const reference = (await readFile(new URL('../../tests/data/uncertain_reference.tsv', import.meta.url), 'utf8'))
  .split('\n')
  .filter(l => l && !l.startsWith('#') && !l.startsWith('function\t'))
  .map(l => l.split('\t'))
  // nk_from_permittivity has measured forms in Rust, C and Go only; wasm keeps the plain call.
  .filter(c => c[0].endsWith('_u') && c[0] !== 'nk_from_permittivity_u');
const camel = name => name.replace(/_(\w)/g, (_, c) => c.toUpperCase());
const close = (a, b, tol) => Math.abs(a - b) <= tol * Math.max(Math.abs(b), 1e-13);
const OUTPUTS = { complex: ['re', 'im'], deriv: ['n', 'dn', 'd2n'] };

function pick(result, shape, component) {
  if (shape === 'n') return result;
  return result[OUTPUTS[shape][component]];
}

test('reference propagation including exact inputs', () => {
  let checked = 0;
  for (const [fn, material, args, sds, component, value, gradient, sigma, tol] of reference) {
    const name = camel(fn.replace(/_u$/, ''));
    const shape = name.endsWith('Derivatives') ? 'deriv' : ['drude', 'taucLorentz', 'permittivityFromNk'].includes(name) ? 'complex' : 'n';
    const nums = args.split(',').map(Number);
    const spreads = sds.split(',').map(Number);
    const call = nums.map((v, i) => (spreads[i] === 0 ? v : { value: v, stdDev: spreads[i] }));
    const lead = name === 'refractiveIndex' ? [Number(material)] : [];
    const warn = console.warn;
    console.warn = () => {};
    let r;
    try {
      r = f64[name](...lead, ...call);
    } finally {
      console.warn = warn;
    }
    const out = pick(r, shape, Number(component));
    if (out === null) continue;
    const want = gradient.split(',').map(Number);
    assert.ok(close(out.value, Number(value), 1e-9), `${name} value`);
    assert.ok(close(out.stdDev, Number(sigma), Number(tol)) || Math.abs(out.stdDev - Number(sigma)) < 1e-13, `${name} stdDev ${out.stdDev} ${sigma}`);
    assert.equal(out.gradient.length, want.length, `${name} gradient length`);
    want.forEach((g, i) => assert.ok(close(out.gradient[i], g, 1e-9) || Math.abs(out.gradient[i] - g) < 1e-13, `${name} gradient ${i}`));
    checked += 1;
  }
  assert.ok(checked > 20, `checked ${checked}`);
});

test('nominal result bits match the plain call; all-exact inputs give zero spread', () => {
  const plain = f64.absorptionCoefficient(0.1, 1.0);
  const mixed = f64.absorptionCoefficient({ value: 0.1, stdDev: 0.001 }, 1.0);
  assert.equal(Object.is(mixed.value, plain), true);
  const exact = f64.absorptionCoefficient({ value: 0.1, stdDev: 0 }, { value: 1.0, stdDev: 0 });
  assert.equal(exact.stdDev, 0);
  assert.equal(exact.gradient.length, 2);
  assert.equal(f32.photonEnergyEv({ value: 0.5, stdDev: 0.01 }).value, f32.photonEnergyEv(0.5));
});

test('invalid standard deviations name std_dev', () => {
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws(
      () => f64.photonEnergyEv({ value: 0.5, stdDev: bad }),
      e => e instanceof MaterialsOpticalError && e.input === 'std_dev' && e.message.includes('std_dev'),
    );
  }
});

test('Uncertain objects are rejected with an explanation', () => {
  class Uncertain { constructor() { this.value = 1; this.stdDev = 0.1; } }
  assert.throws(() => f64.photonEnergyEv(new Uncertain()), /correlation/);
});

test('plain errors stay for nominal values outside the range', () => {
  assert.throws(() => f64.photonEnergyEv(-1), MaterialsOpticalError);
  assert.throws(() => f64.photonEnergyEv({ value: -1, stdDev: 0.1 }), MaterialsOpticalError);
});

test('near a limit: full result, warning in warnings and console.warn', () => {
  const seen = [];
  const warn = console.warn;
  console.warn = msg => seen.push(msg);
  let r;
  try {
    r = f64.photonEnergyEv({ value: 0.15, stdDev: 0.1 });
  } finally {
    console.warn = warn;
  }
  assert.deepEqual(r.warnings, ['near_limit: lambdaUm']);
  assert.deepEqual(seen, r.warnings);
  assert.ok(Number.isFinite(r.stdDev) && r.gradient.length === 1);
});

test('unknown material index is an error', () => {
  assert.throws(() => f64.refractiveIndex(9999, { value: 0.55, stdDev: 0.01 }), MaterialsOpticalError);
});

test('functions without a measured call keep the plain path', () => {
  assert.equal(typeof f64.cauchy(0.55, 1.5, [0.004, 2]), 'number');
});
