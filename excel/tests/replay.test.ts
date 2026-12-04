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
type Cell = number | string | boolean;
type Argument = number | string | number[][];

function argumentsFor(name: string, a: number[]): Argument[] {
  const text = (values: number[]): string => new TextDecoder().decode(Uint8Array.from(values));
  if (name === "parse_formula" || name === "find") return [text(a)];
  if (name === "evaluate") return [a[0] ?? 0, [a.slice(2)], a[1] ?? 0];
  if (name === "parse_tabulated") return [text(a.slice(1)), a[0] ?? 0];
  if (name === "nk_from_permittivity") return [[a]];
  const start = /^(?:brendel_bormann|drude_lorentz)$/u.test(name)
    ? 4
    : /^(?:cauchy|gas|polynomial|sellmeier)(?:2|_derivatives)?$|^(?:lorentz|kk_eps1)$/u.test(name)
      ? 2
      : name === "interpolate_nk"
        ? 1
        : 0;
  if (start > 0) {
    const width =
      name === "brendel_bormann"
        ? 4
        : /^(?:lorentz|drude_lorentz|interpolate_nk)$/u.test(name)
          ? 3
          : 2;
    const rows = [];
    for (let i = start; i < a.length; i += width) rows.push(a.slice(i, i + width));
    return [...a.slice(0, start), rows];
  }
  if (/^(?:herzberger|retro|exotic|formula4)(?:_derivatives)?$/u.test(name))
    return [a[0] ?? 0, [a.slice(1)]];
  return a;
}

function expected(name: string, values: number[]): Cell[] {
  if (name === "material" || name === "find") {
    if (values[0] === 0) return [false];
    const count = values[4] ?? 0;
    const start = 6 + count;
    const end = start + (values[5 + count] ?? 0);
    const text = (a: number[]): string => new TextDecoder().decode(Uint8Array.from(a));
    return [
      ...values.slice(1, 4),
      ...Array.from({ length: 17 }, (_, i) => (i < count ? (values[5 + i] ?? 0) : 0)),
      text(values.slice(start, end)),
      text(values.slice(end)),
    ];
  }
  if (name !== "parse_formula") return values;
  return [...values.slice(0, 21), new TextDecoder().decode(Uint8Array.from(values.slice(21)))];
}

await test("Given native results, when bound functions replay, then bits and Excel errors match", async (): Promise<void> => {
  const source = await fixtures();
  const rows = await fields(resultsPath);
  assert.equal(rows.length, source.length + 1);
  assert.equal(rows.at(-1)?.[0], `END ${String(source.length)}`);
  let replayed = 0;
  const exports: Record<string, unknown> = functions;
  for (const [i, r] of rows.entries()) {
    if (r[0] === "R") assert.equal(Number(r[3]), i + 1);
    if (r[0] !== "R" || r[1] !== "f64") continue;
    const name = loaded.functionNames[Number(r[2])];
    assert.ok(name);
    assert.equal(source[Number(r[3]) - 1]?.[0], name);
    const fn = exports[name];
    assert.equal(typeof fn, "function", `${name} must be bound`);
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
  assert.equal(replayed, rows.filter((r) => r[0] === "R" && r[1] === "f64").length);
  console.info(`Excel replayed ${String(replayed)} f64 lines`);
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

function requireBindings(exports: Record<string, unknown>, source: string): void {
  for (const member of Object.keys(loaded.f64).filter((name) => name !== "call")) {
    const name = member.replace(/[A-Z]/gu, (letter) => `_${letter.toLowerCase()}`);
    assert.equal(typeof exports[name], "function", `${member} must have custom function ${name}`);
    assert.equal(
      source.split(`@customfunction ${name.toUpperCase()}\n`).length - 1,
      1,
      `${member} must have exactly one custom function ID`,
    );
  }
}
await test("Given wrapper members, when bindings are checked, then every member has one custom function", async (): Promise<void> => {
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  requireBindings(functions, source);
  for (const member of Object.keys(loaded.f64).filter((name) => name !== "call")) {
    const name = member.replace(/[A-Z]/gu, (letter) => `_${letter.toLowerCase()}`);
    assert.throws(
      () => { { { { { { { { { { requireBindings({ ...functions, [name]: un; }de; }fi; }ne; }d ; }},; } s; }ou; }rc; }e); },
      (error: unknown): boolean => error instanceof Error && error.message.includes(m { ndings(
          functions,
          source.replace(`@customfunction ${name.toUpperCase()}`, "removed"),
        );;;;;;;;;; } } } } } } } } } },
      (error: unknown): boolean => error instanceof Error && error.message.includes(member),
    );
  }
});
