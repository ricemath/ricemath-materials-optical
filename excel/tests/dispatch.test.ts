import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import type { TestContext } from "node:test";
import { load, MaterialsOpticalError, STATUS } from "../../wasm/js/materials-optical.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { brendel_bormann, cauchy, conrady, herzberger } from "../src/functions.ts";

await test("Given no engine, when accessed, then initialization is required", (): void => {
  assert.throws(() => engine(), /engine.*initialized/i);
});

const wasmPath = process.env.RICEMATH_MATERIALS_OPTICAL_WASM;
assert.ok(wasmPath, "RICEMATH_MATERIALS_OPTICAL_WASM must name the wasm module");
const loaded = await load(await readFile(wasmPath));
setEngine(loaded);

await test("Given wasm, when functions dispatch, then wrapper bits match", async (t: TestContext): Promise<void> => {
  await t.test("Brendel-Bormann returns re, im in one row", (): void => {
    const rows = [
      [0.3, 2, 0.1, 0.2],
      [-0.1, 3, 0, 0.5],
    ];
    const expected = loaded.f64.brendelBormann(1, 4, 0.2, 0.1, ...rows);
    assert.deepEqual(brendel_bormann(1, 4, 0.2, 0.1, rows), [[expected.re, expected.im]]);
    assert.deepEqual(brendel_bormann(1, 0, 0, 0, []), [[1, 0]]);
  });
  await t.test("Cauchy forwards rows including an empty range", (): void => {
    for (const rows of [
      [],
      [
        [0.25, -2],
        [0.1, -4],
      ],
    ]) {
      assert.equal(cauchy(2, 1.5, rows), loaded.f64.cauchy(2, 1.5, ...rows));
    }
  });
  await t.test("Conrady forwards all scalar arguments", (): void => {
    assert.equal(conrady(2, 1.5, 0.2, 0.1), loaded.f64.conrady(2, 1.5, 0.2, 0.1));
  });
  await t.test("Herzberger flattens coefficient ranges row by row", (): void => {
    const c = [
      [1.5, 0.02, 0.001],
      [0.01, 0.001, 0.0001],
    ];
    assert.equal(herzberger(2, c), loaded.f64.herzberger(2, ...c.flat()));
  });
});

await test("Given invalid inputs, when called, then NUM names the input", (): void => {
  for (const lambda of [0, -1, NaN, Infinity]) {
    assert.throws(() => cauchy(lambda, 1.5, []), { code: "#NUM!", message: /lambda/ });
  }
  assert.throws(() => herzberger(2, [[1]]), { code: "#VALUE!" });
});

await test("Given wrapper errors, when mapped, then kinds and factories are preserved", (): void => {
  for (const status of [STATUS.INVALID_INPUT, STATUS.NO_VALUE, STATUS.PANIC, STATUS.BAD_CALL]) {
    const code =
      status === STATUS.INVALID_INPUT || status === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
    assert.throws(
      () =>
        call((): never => {
          throw new MaterialsOpticalError(status, "test", "omega", "test reason");
        }),
      { code, message: /omega.*test reason/ },
    );
  }
  const other = new Error("unrelated");
  assert.throws(
    () =>
      call((): never => {
        throw other;
      }),
    (error: unknown): boolean => error === other,
  );
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  try {
    assert.throws(() => conrady(0, 1, 0, 0), /#NUM!.*lambda/);
  } finally {
    setErrorFactory();
  }
});
