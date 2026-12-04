import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { test } from "node:test";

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
  const lines = actual.trimEnd().split("\n");
  const wanted = expected.trimEnd().split("\n");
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
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(guide.includes(`## ${heading}\n`), `section ${heading}`);
  }
  assert.match(guide, /Owner steps/);
  assert.ok(!guide.includes("TO" + "DO"));
});
