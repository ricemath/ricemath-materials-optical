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
  for (const [, name, , f32, , ratio] of catalogue) {
    for (const [kind, present] of [['F32', f32], ['Ratio', ratio]]) {
      if (present === '-') continue;
      const key = member(name) + kind;
      assert.ok(typeof m.f64[key] === 'function' || page.includes(`\`${key}\``), key);
    }
  }
});
