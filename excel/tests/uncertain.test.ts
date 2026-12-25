import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/materials-optical.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";
import * as u from "../src/functions_u.ts";
import { bits } from "./lib/fixtures.ts";

const wasmPath = process.env.RICEMATH_MATERIALS_OPTICAL_WASM;
assert.ok(wasmPath);
setEngine(await load(await readFile(wasmPath)));
const table = await readFile(new URL("../../tests/data/uncertain_reference.tsv", import.meta.url), "utf8");
const skipped = new Set(["nk_from_permittivity_u"]);
const functions = u as unknown as Record<string, (...args: number[]) => (number | string)[][]>;
const plain = f as unknown as Record<string, (...args: number[]) => unknown>;

function close(got: number, want: number, tolerance: number): boolean {
  const diff = Math.abs(got - want);
  return diff <= tolerance * Math.abs(want) || diff <= 1e-13;
}

function numbers(text: string): number[] {
  return text.split(",").map(Number);
}

const reference = table
  .split("\n")
  .filter((line) => line !== "" && !line.startsWith("#") && !line.startsWith("function\t"))
  .map((line) => line.split("\t"))
  .filter((w) => (w[0] ?? "").endsWith("_u") && !skipped.has(w[0] ?? ""));

await test("Given the reference table, when the _U functions run, then value and std_dev agree", (): void => {
  let checked = 0;
  for (const w of reference) {
    const [name = "", material = "0", args = "", sds = "", component = "0", value = "", , sigma = "", tolerance = ""] = w;
    const want = Number(sigma);
    if (Number.isNaN(want)) continue;
    const inputs = numbers(args);
    const deviations = numbers(sds);
    const fn = functions[name];
    assert.ok(fn, `${name} exists`);
    const rows = name === "refractive_index_u"
      ? fn(Number(material), ...inputs, ...deviations)
      : fn(...inputs, ...deviations);
    const row = rows[Number(component)];
    assert.ok(row, `${name} row ${component}`);
    assert.ok(close(row[0] as number, Number(value), Number(tolerance)), `${name} value`);
    assert.ok(close(row[1] as number, want, Number(tolerance)), `${name} std_dev ${String(row[1])} want ${sigma}`);
    checked++;
  }
  assert.ok(checked > 20, "the table has rows");
});

await test("Given a zero standard deviation, when a _U function runs, then the value has the bits of the plain call", (): void => {
  const plainValue = plain["photon_energy_ev"]?.(0.55);
  const row = functions["photon_energy_ev_u"]?.(0.55, 0)[0];
  assert.ok(row);
  assert.equal(bits(row[0] as number), bits(plainValue as number));
  assert.equal(row[1], 0);
  assert.equal(row[2], "");
});

await test("Given a negative standard deviation, when a _U function runs, then it is refused", (): void => {
  assert.throws((): unknown => functions["photon_energy_ev_u"]?.(0.55, -1), /std_dev/);
});
