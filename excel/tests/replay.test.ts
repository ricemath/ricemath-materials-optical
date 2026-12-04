import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/materials-optical.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fields, fixtures, numbers } from "./lib/fixtures.ts";

const resultsPath = process.env.RICEMATH_MATERIALS_OPTICAL_RESULTS;
assert.ok(resultsPath, "RICEMATH_MATERIALS_OPTICAL_RESULTS must name the native results file");
const wasmPath = process.env.RICEMATH_MATERIALS_OPTICAL_WASM;
assert.ok(wasmPath, "RICEMATH_MATERIALS_OPTICAL_WASM must name the wasm module");
const loaded = await load(await readFile(wasmPath));
setEngine(loaded);
type Cell = number | string;
type Argument = number | string | number[][];

function argumentsFor(name: string, a: number[]): Argument[] {
  const text = (values: number[]): string => new TextDecoder().decode(Uint8Array.from(values));
  if (name === "parse_formula") return [text(a)];
  if (name === "parse_tabulated") return [text(a.slice(1)), a[0] ?? 0];
  if (name === "nk_from_permittivity") return [[a]];
  const start =
    name === "brendel_bormann" ? 4 : /^(?:cauchy|gas)(?:_derivatives)?$/u.test(name) ? 2 : 0;
  if (start > 0) {
    const width = start === 4 ? 4 : 2;
    const rows = [];
    for (let i = start; i < a.length; i += width) rows.push(a.slice(i, i + width));
    return [...a.slice(0, start), rows];
  }
  if (/^(?:herzberger|retro|exotic)(?:_derivatives)?$/u.test(name))
    return [a[0] ?? 0, [a.slice(1)]];
  return a;
}

function expected(name: string, values: number[]): Cell[] {
  if (name !== "parse_formula") return values;
  return [...values.slice(0, 21), new TextDecoder().decode(Uint8Array.from(values.slice(21)))];
}

await test("Given native results, when bound functions replay, then bits and Excel errors match", async (): Promise<void> => {
  const source = await fixtures();
  const rows = await fields(resultsPath);
  assert.equal(rows.length, source.length + 1);
  assert.equal(rows.at(-1)?.[0], `END ${String(source.length)}`);
  let replayed = 0;
  const unbound = new Map<string, number>();
  const exports: Record<string, unknown> = functions;
  for (const [i, r] of rows.entries()) {
    if (r[0] === "R") assert.equal(Number(r[3]), i + 1);
    if (r[0] !== "R" || r[1] !== "f64") continue;
    const name = loaded.functionNames[Number(r[2])];
    assert.ok(name);
    assert.equal(source[Number(r[3]) - 1]?.[0], name);
    const fn = exports[name];
    if (typeof fn !== "function") {
      unbound.set(name, (unbound.get(name) ?? 0) + 1);
      continue;
    }
    const invoke = (): unknown =>
      (fn as (...args: Argument[]) => unknown)(...argumentsFor(name, numbers(r[4] ?? "-")));
    const label = `${name} row ${r[3] ?? "?"}`;
    if (Number(r[6]) !== 0) {
      const kind = Number(r[6]) & 255;
      assert.throws(invoke, { code: kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!" }, label);
    } else {
      const actual = invoke();
      const cells: unknown[] = Array.isArray(actual) ? (actual as unknown[]).flat() : [actual];
      const want = expected(name, numbers(r[5] ?? "-"));
      assert.deepEqual(
        cells.map((v): unknown => (typeof v === "number" ? bits(v) : v)),
        want.map((v): unknown => (typeof v === "number" ? bits(v) : v)),
        label,
      );
    }
    replayed += 1;
  }
  for (const name of loaded.functionNames.slice(0, 25))
    assert.equal(typeof exports[name], "function", `${name} must be bound`);
  assert.ok(replayed > 0);
  console.info(
    `Excel replayed ${String(replayed)} f64 lines; unbound: ${JSON.stringify(Object.fromEntries(unbound))}`,
  );
});

await test("Given loader capacities and complex ranges, when malformed, then Excel VALUE is returned", (): void => {
  for (const capacity of [NaN, Infinity, -1, 0.5, 2 ** 25]) {
    assert.throws(() => functions.parse_tabulated("", capacity), { code: "#VALUE!" });
  }
  for (const range of [[], [[1]], [[1, 0, 2]]]) {
    assert.throws(() => functions.nk_from_permittivity(range), { code: "#VALUE!" });
  }
  assert.deepEqual(numbers("-"), []);
  assert.equal(bits(numbers("8000000000000000")[0] ?? 0), bits(-0));
});
