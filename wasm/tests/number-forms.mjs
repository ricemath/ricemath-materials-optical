// Given the catalogue, every supported form must exist and preserve its example.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { load, MaterialsOpticalError } from '../js/materials-optical.js';

const m = await load(readFileSync('target/wasm/ricemath_materials_optical_wasm.wasm'));
const catalogue = readFileSync('docs/number-forms.tsv', 'utf8').trim().split('\n').slice(1).map(line => line.split('\t'));
const member = name => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());

test('Given a rounded ratio call, unsafe integers and zero denominators fail', () => {
  assert.throws(() => m.f64.photonEnergyEvRatio(9007199254740993n), MaterialsOpticalError);
  assert.throws(() => m.f64.photonEnergyEvRatio({ num: 1n, den: 0n }), MaterialsOpticalError);
  assert.throws(() => m.f64.photonEnergyEvRatio(1n << 64n), MaterialsOpticalError);
});

test('Given an f32 call, an input outside its range fails', () => {
  assert.throws(() => m.f64.photonEnergyEvF32(1e40), MaterialsOpticalError);
});

test('Given the catalogue, all forms exist or the page explains their absence', () => {
  const page = readFileSync('wasm/js/README.md', 'utf8');
  for (const [, name, , f32, , ratio, integer] of catalogue) {
    for (const [kind, present] of [['F32', f32], ['Ratio', ratio], ['I64', integer]]) {
      if (present === '-') continue;
      const key = member(name) + kind;
      assert.ok(typeof m.f64[key] === 'function' || page.includes(`\`${key}\``), key);
    }
  }
});

function example(name, source) {
  if (name === 'refractive_index') return [0, 1];
  if (name === 'nk_from_permittivity') return JSON.parse(source.replace('crate::Complex::new(', '[').replace(')', ']'));
  if (name === 'parse_formula') return [JSON.parse(source)];
  if (name === 'parse_tabulated') return [2, JSON.parse(source.split(', &mut')[0])];
  let args = JSON.parse(`[${source.replaceAll('&', '')}]`);
  if (name === 'evaluate') args = [args[0], args[2], args[1]];
  if (Array.isArray(args.at(-1))) args = [...args.slice(0, -1), ...args.at(-1)];
  return args;
}

function map(value, convert) {
  return Array.isArray(value) ? value.map(v => map(v, convert)) : convert(value);
}

function fraction(value) {
  const [whole, decimals = ''] = String(value).split('.');
  return { num: BigInt(whole + decimals), den: 10n ** BigInt(decimals.length) };
}

function compare(call, expected, label) {
  let want;
  try { want = expected(); } catch (error) {
    assert.ok(error instanceof MaterialsOpticalError, label);
    assert.throws(call, e => e instanceof MaterialsOpticalError && e.code === error.code, label);
    return;
  }
  assert.deepEqual(call(), want, label);
}

for (const [, name, , f32, , ratio, integer, , source] of catalogue) {
  const key = member(name);
  if (typeof m.f64[key] !== 'function') continue;
  const args = example(name, source);
  const lead = ['evaluate', 'refractive_index', 'parse_tabulated'].includes(name) ? 1 : 0;
  if (f32 !== '-') test(`Given ${name}'s example, F32 matches native single precision`, () => {
    const rounded = args.map((a, i) => i < lead || typeof a === 'string' ? a : map(a, Math.fround));
    for (const namespace of [m.f64, m.f32]) {
      compare(() => namespace[`${key}F32`](...args), () => m.f32[key](...rounded), key);
    }
  });
  if (ratio !== '-') test(`Given ${name}'s example, Ratio preserves its value`, () => {
    let index = 0;
    const ratios = args.map((a, i) => i < lead ? a : map(a, v => {
      const r = fraction(v);
      // Mix bigint and records, including inside numeric rows.
      return r.den === 1n && index++ % 2 === 0 ? r.num : r;
    }));
    const exactExamples = {
      abbe_number: [2n, 1n],
      wavenumber_per_cm: [10000n, 2n],
      wavelength_from_wavenumber_um: [10000n, 5000n],
      frequency_thz: [299792458n, 1000000n * 2n],
      wavelength_from_frequency_um: [299792458n, 1000000n * 150n],
    };
    for (const namespace of [m.f64, m.f32]) {
      const actual = namespace[`${key}Ratio`](...ratios);
      if (ratio === 'exact') {
        const [num, den] = exactExamples[name];
        assert.equal(typeof actual.num, 'bigint');
        assert.ok(actual.den > 0n);
        assert.equal(actual.num * den, num * actual.den, key);
        assert.ok(Object.isFrozen(actual));
      } else assert.deepEqual(actual, namespace[key](...args));
    }
  });
  if (integer !== '-' && ratio !== '-') test(`Given integer ${name} inputs, I64 agrees with Ratio`, () => {
    const integers = args.map((a, i) => i < lead ? a : map(a, v => BigInt(Math.round(v))));
    for (const namespace of [m.f64, m.f32]) {
      compare(() => namespace[`${key}I64`](...integers), () => namespace[`${key}Ratio`](...integers), key);
    }
  });
}

test('Given exact ratio operations, results retain every integer bit and normalize signs', () => {
  const big = 9007199254740993n;
  assert.deepEqual(m.f64.wavenumberPerCmRatio(big), { num: 10000n, den: big });
  assert.deepEqual(m.f64.abbeNumberRatio(big, 2n, 1n), { num: big - 1n, den: 1n });
  assert.deepEqual(m.f64.abbeNumberRatio(2n, (1n << 54n) + 1n, 1n << 54n), { num: 1n, den: 1n });
  assert.deepEqual(m.f64.wavenumberPerCmRatio((1n << 63n) - 1n), { num: 10000n, den: (1n << 63n) - 1n });
  assert.throws(() => m.f64.abbeNumberRatio(0n, 2n, 1n), MaterialsOpticalError);
  assert.throws(() => m.f64.abbeNumberRatio(2n), MaterialsOpticalError);
  assert.deepEqual(m.f64.wavenumberPerCmRatio({ num: -6n, den: -4n }), { num: 20000n, den: 3n });
  assert.deepEqual(m.f64.frequencyThzRatio(2n), { num: 149896229n, den: 1000000n });
  assert.throws(() => m.f64.abbeNumberRatio(2n, 1n, 1n), MaterialsOpticalError);
  assert.throws(() => m.f64.wavenumberPerCmRatio(-1n), MaterialsOpticalError);
  assert.throws(() => m.f64.wavenumberPerCmRatio(0n), MaterialsOpticalError);
});

test('Given malformed ratio input, every part is checked before conversion', () => {
  for (const value of [1, null, {}, { num: 1n, den: 0n }, { num: 1n, den: 1n << 63n }, -(1n << 63n) - 1n]) {
    assert.throws(() => m.f64.photonEnergyEvRatio(value), MaterialsOpticalError);
  }
  assert.throws(() => m.f64.photonEnergyEvI64({ num: 1n, den: 1n }), MaterialsOpticalError);
  assert.throws(() => m.f64.photonEnergyEvF32({ value: 1, stdDev: 0 }), MaterialsOpticalError);
  assert.throws(() => m.f64.cauchyRatio(2n, 1n, [9007199254740993n, 0n]), MaterialsOpticalError);
  assert.throws(() => m.f64.cauchyF32(2, 1, [1e40, 0]), MaterialsOpticalError);
});
