import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/materials-optical.js";
import { setEngine } from "../src/engine.ts";
import { evaluateFormula, exampleLines } from "./lib/formula.ts";

const root = new URL("../../", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function document(): string {
  return readFileSync(new URL("docs/excel.md", root), "utf8");
}

function block(text: string, language: string): string {
  const start = text.indexOf(marker);
  assert.ok(start >= 0, "example marker exists");
  const match = new RegExp("```" + language + "\\n([\\s\\S]*?)\\n```").exec(text.slice(start));
  assert.ok(match, `${language} block follows example marker`);
  return (match[1] ?? "") + "\n";
}

function equalLines(actual: string, expected: string): void {
  const lines = actual.split("\n");
  const wanted = expected.split("\n");
  for (let i = 0; i < Math.max(lines.length, wanted.length); i++) {
    assert.equal(lines[i], wanted[i], `example output line ${String(i + 1)}`);
  }
}

await test("Given the guide, when the example runs, then each output line matches", (): void => {
  const expected = block(document(), "text");
  const wasm = process.env.RICEMATH_MATERIALS_OPTICAL_WASM;
  assert.ok(wasm, "RICEMATH_MATERIALS_OPTICAL_WASM names the built module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", fileURLToPath(new URL("excel/examples/example.ts", root)), wasm],
    { encoding: "utf8", timeout: 10_000 },
  );
  assert.equal(result.status, 0, result.stderr);
  equalLines(result.stdout, expected);
});

await test("Given one changed output line, when compared, then failure names that line", (): void => {
  const expected = block(document(), "text");
  const changed = expected.split("\n");
  changed[1] = "changed output";
  assert.throws((): void => {
    equalLines(changed.join("\n"), expected);
  }, /example output line 2/);
  assert.throws((): void => {
    equalLines(expected + "extra\n", expected);
  }, /example output line/);
});

await test("Given the source, when the ts block is read, then it matches exactly", (): void => {
  assert.equal(
    block(document(), "ts"),
    readFileSync(new URL("excel/examples/example.ts", root), "utf8"),
  );
});

await test("Given functions.json, when the guide is read, then every Excel id is listed", (): void => {
  const listed = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  ) as { functions: { id: string }[] };
  const guide = document();
  for (const entry of listed.functions) {
    assert.ok(guide.includes(`\`MATOPTICAL.${entry.id}\``), `document names ${entry.id}`);
  }
});

await test("Given the guide, when read, then owner steps and all sections are present", (): void => {
  const guide = document();
  for (const heading of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(guide.includes(`## ${heading}\n`), `section ${heading}`);
  }
  for (const heading of ["How it works", "Build and sideload", "Lint and tests", "Example"]) {
    assert.ok(guide.includes(`### ${heading}\n`), `technical section ${heading}`);
  }
  assert.match(guide, /Owner steps/);
  assert.ok(!guide.includes("TO" + "DO"));
});

await test("Given the guide, when read, then each function has a full section", (): void => {
  const guide = document();
  const listed = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  ) as { functions: { id: string }[] };
  for (const entry of listed.functions.filter((e) => !e.id.endsWith("_U"))) {
    const start = guide.indexOf(`### \`${entry.id}\`\n`);
    assert.ok(start >= 0, `section for ${entry.id}`);
    const next = guide.indexOf("\n### ", start + 5);
    const section = guide.slice(start, next < 0 ? undefined : next);
    for (const label of [
      "In plain words",
      "Call",
      "Inputs",
      "Result",
      "Errors",
      "Example",
      "Method",
    ]) {
      assert.ok(section.includes(`- **${label}:**`), `${entry.id} has ${label}`);
    }
    assert.ok(section.includes(`\`=MATOPTICAL.${entry.id}(`), `${entry.id} shows its call`);
    assert.equal(exampleLines(section).length, 1, `${entry.id} has one example`);
  }
});

await test("Given each example of the guide, when replayed through the wrapper, then the value matches", async (): Promise<void> => {
  const wasm = process.env.RICEMATH_MATERIALS_OPTICAL_WASM;
  assert.ok(wasm, "RICEMATH_MATERIALS_OPTICAL_WASM names the built module");
  setEngine(await load(await readFile(wasm)));
  const lines = exampleLines(document());
  assert.ok(lines.length >= 50, "the guide has an example for each function and the quick start");
  for (const { formula, value } of lines) {
    assert.equal(evaluateFormula(formula), value, formula);
  }
});

await test("Given a changed example value, when replayed, then the comparison fails", (): void => {
  const lines = exampleLines(document());
  const first = lines[0];
  assert.ok(first, "the guide has an example");
  assert.notEqual(evaluateFormula(first.formula), first.value + "1");
});

await test("Given the two Excel pages, when read, then each links to the other", (): void => {
  const base = "https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/";
  assert.ok(document().includes(`(${base}excel-xll.md)`));
  const xll = readFileSync(new URL("docs/excel-xll.md", root), "utf8");
  assert.ok(xll.includes(`(${base}excel.md)`));
});

await test("Given the guide, when read, then each _U function has a row in the uncertain section", (): void => {
  const guide = document();
  const listed = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  ) as { functions: { id: string }[] };
  const start = guide.indexOf("## Uncertain results\n");
  assert.ok(start >= 0, "uncertain section exists");
  const section = guide.slice(start, guide.indexOf("\n## ", start + 5));
  assert.match(section, /existing formulas keep the same arguments/);
  for (const entry of listed.functions.filter((e) => e.id.endsWith("_U"))) {
    assert.ok(section.includes(`| \`MATOPTICAL.${entry.id}\``), `row for ${entry.id}`);
  }
});
