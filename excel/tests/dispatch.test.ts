import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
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
  assert.throws(() => cauchy(1, -1, []), { code: "#NUM!" });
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

const gateSource = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const excelStart = gateSource.indexOf('JS_TOOLS="${RICEMATH_JS_TOOLS:');
const excelEnd = gateSource.indexOf("\nXLL_CC=", excelStart);
const greenMarker = gateSource.slice(gateSource.lastIndexOf("printf '\\nGATE GREEN"));
assert.ok(excelStart > 0, "gate must contain the Excel tool prefix");
assert.ok(excelEnd > excelStart, "gate must end the Excel section before XLL");
assert.ok(greenMarker.startsWith("printf '\\nGATE GREEN"), "gate must contain its green marker");
const excelSteps = gateSource.slice(excelStart, excelEnd);

await test("Given no Excel tools, when Excel steps run, then they skip and finish green", (): void => {
  const result = spawnSync(
    "/bin/bash",
    [
      "-c",
      `set -eu
step() { :; }
command() { return 1; }
${excelSteps}
${greenMarker}`,
    ],
    { encoding: "utf8", timeout: 5000 },
  );
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  for (const tool of ["tsc", "eslint", "prettier", "node"]) {
    assert.match(result.stdout, new RegExp(`SKIPPED: .*${tool}`));
  }
  assert.ok(result.stdout.endsWith("GATE GREEN\n"));
});

await test("Given lint suppressions, when checked, then malformed comments name file and line", (): void => {
  const checker = excelSteps.split("<<'EXCEL_LINT'\n")[1]?.split("\nEXCEL_LINT")[0];
  assert.ok(checker);
  for (const comment of [
    "// eslint-disable",
    "// eslint-disable-next-line rule",
    "/* eslint-disable */",
  ]) {
    const script: string = String.raw`from pathlib import Path
class Source:
    suffix = ".ts"
    def read_text(self): return ${JSON.stringify(comment)}
    def __str__(self): return "excel/src/example.ts"
Path.rglob = lambda *_: [Source()]
${checker}`;
    const result = spawnSync("python3", ["-c", script], { encoding: "utf8", timeout: 5000 });
    assert.equal(result.status, 1);
    assert.match(result.stderr, /excel\/src\/example.ts:1:.*named rules/);
  }
});
