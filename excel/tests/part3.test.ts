import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/materials-optical.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";

const wasmPath = process.env.RICEMATH_MATERIALS_OPTICAL_WASM;
assert.ok(wasmPath);
const loaded = await load(await readFile(wasmPath));
setEngine(loaded);
const w = loaded.f64;

await test("Given two valid inputs per function, when dispatched, then wrapper bits match", (): void => {
  const same = (actual: unknown, expected: unknown): void => {
    const encode = (v: unknown): unknown => {
      if (typeof v === "number") return bits(v);
      if (Array.isArray(v)) return (v as unknown[]).map(encode);
      return v;
    };
    assert.deepEqual(encode(actual), encode(expected));
  };
  for (const x of [0.5, 1]) {
    same(f.wavenumber_per_cm(x), w.wavenumberPerCm(x));
    same(f.wavelength_from_wavenumber_um(x), w.wavelengthFromWavenumberUm(x));
    same(f.frequency_thz(x), w.frequencyThz(x));
    same(f.wavelength_from_frequency_um(x), w.wavelengthFromFrequencyUm(x));
    const oscillators = [
      [0.2, 3, 0.1],
      [-0.1, 4, 0.2],
    ];
    for (const [actual, expected] of [
      [f.drude(x, 1, 2, 0.1), w.drude(x, 1, 2, 0.1)],
      [f.lorentz(x, 1, oscillators), w.lorentz(x, 1, ...oscillators)],
      [
        f.drude_lorentz(x, 2, 0.1, 0.2, oscillators),
        w.drudeLorentz(x, 2, 0.1, 0.2, ...oscillators),
      ],
      [f.tauc_lorentz(x, 1, 2, 3, 0.5, 0.2), w.taucLorentz(x, 1, 2, 3, 0.5, 0.2)],
    ] as const)
      same(actual, [[expected.re, expected.im]]);
    const terms = [
      [0.1, 0.01],
      [0.2, 0.02],
    ];
    const c = [2, ...Array<number>(16).fill(0)];
    same(f.polynomial(x, 2, terms), w.polynomial(x, 2, ...terms));
    same(f.formula4(x, [c]), w.formula4(x, ...c));
    same(f.sellmeier(x, 1, terms), w.sellmeier(x, 1, ...terms));
    same(f.sellmeier2(x, 1, terms), w.sellmeier2(x, 1, ...terms));
    for (const [actual, expected] of [
      [f.polynomial_derivatives(x, 2, terms), w.polynomialDerivatives(x, 2, ...terms)],
      [f.formula4_derivatives(x, [c]), w.formula4Derivatives(x, ...c)],
      [f.sellmeier_derivatives(x, 1, terms), w.sellmeierDerivatives(x, 1, ...terms)],
    ] as const)
      same(actual, [[expected.n, expected.dn, expected.d2n]]);
    same(f.evaluate(3, [[2, 0.1], [2]], x), w.evaluate(3, x, 2, 0.1, 2));
    const index = x === 0.5 ? 0 : 1;
    const material = w.material(index);
    assert.ok(material);
    const row = [
      [
        material.formula,
        ...material.range,
        ...Array.from({ length: 17 }, (_, i) => material.coefficients[i] ?? 0),
        material.name,
        material.reference,
      ],
    ];
    same(f.material(index), row);
    same(f.find(material.name), row);
    same(f.refractive_index(index, x), w.refractiveIndex(index, x));
    const table = [
      [0.5, 1, 0],
      [1, 2, 0.1],
    ];
    const nk = w.interpolateNk(x, ...table);
    same(f.interpolate_nk(x, table), [[nk.n, nk.k]]);
    same(
      f.kk_eps1(x, 1, [
        [2, 0.1],
        [3, 0.2],
      ]),
      w.kkEps1(x, 1, [2, 0.1], [3, 0.2]),
    );
  }
});

await test("Given invalid inputs per module, when called, then Excel errors match", (): void => {
  for (const invoke of [
    (): unknown => f.frequency_thz(0),
    (): unknown => f.drude(0, 1, 2, 0),
    (): unknown => f.polynomial(0, 1, []),
    (): unknown => f.sellmeier(0, 1, []),
    (): unknown => f.evaluate(0, [[1]], 1),
    (): unknown => f.refractive_index(13, 1),
    () =>
      f.interpolate_nk(0, [
        [1, 1, 0],
        [2, 2, 0],
      ]),
  ])
    assert.throws(invoke, { code: "#NUM!" });
  for (const value of [NaN, Infinity, -1, 0.5, 2 ** 25]) {
    assert.throws((): unknown => f.material(value), { code: "#VALUE!" });
    assert.throws((): unknown => f.refractive_index(value, 1), { code: "#VALUE!" });
  }
  for (const value of [NaN, Infinity, -1, 0.5, 256])
    assert.throws((): unknown => f.evaluate(value, [[1]], 1), { code: "#VALUE!" });
  assert.equal(f.material(13), false);
  assert.equal(f.find("not a material"), false);
});
