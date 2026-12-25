import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import type { functionMap } from "../src/register.ts";

const excel = new URL("..", import.meta.url).pathname;
const tool = join(excel, "tools", "addin.mjs");

function copy(): string {
  const dir = mkdtempSync(join(tmpdir(), "addin-"));
  cpSync(excel, dir, { recursive: true });
  return dir;
}

function run(root: string, ...args: string[]): { status: number | null; text: string } {
  const result = spawnSync("node", [tool, ...args, "--root", root], { encoding: "utf8" });
  return { status: result.status, text: result.stdout + result.stderr };
}

function edit(file: string, from: string | RegExp, to: string): void {
  const text = readFileSync(file, "utf8");
  assert.notEqual(text.replace(from, to), text, "edit changes the file");
  writeFileSync(file, text.replace(from, to));
}

await test("Given the sources, when functions-json --check runs, then it passes", (): void => {
  const result = run(excel, "functions-json", "--check");
  assert.equal(result.status, 0, result.text);
  const listed: unknown = JSON.parse(
    readFileSync(join(excel, "generated", "functions.json"), "utf8"),
  );
  assert.equal((listed as { functions: unknown[] }).functions.length, 64);
});

await test("Given one changed @param, when --check runs, then it names the function", (): void => {
  const dir = copy();
  edit(join(dir, "src", "functions.ts"), "@param lambda ", "@param lambda changed ");
  const result = run(dir, "functions-json", "--check");
  assert.equal(result.status, 1);
  assert.match(result.text, /function CAUCHY|function BRENDEL|function \w+/);
  assert.match(result.text, /differs at line/);
});

await test("Given a @param without text, when generating, then it names the function", (): void => {
  const dir = copy();
  edit(join(dir, "src", "functions.ts"), /@param f0 .*\n/, "@param f0\n");
  const result = run(dir, "functions-json");
  assert.equal(result.status, 1);
  assert.match(result.text, /BRENDEL_BORMANN/);
});

await test("Given the manifest, when check-manifest runs, then it passes", (): void => {
  assert.equal(run(excel, "check-manifest").status, 0);
});

await test("Given a wrong namespace or missing resource, when checked, then it fails", (): void => {
  const dir = copy();
  edit(join(dir, "manifest.xml"), 'DefaultValue="MATOPTICAL"', 'DefaultValue="OTHER"');
  assert.match(run(dir, "check-manifest").text, /namespace/);
  const other = copy();
  edit(join(other, "manifest.xml"), "functions.json", "missing.json");
  assert.match(run(other, "check-manifest").text, /missing\.json/);
});

await test("Given register.ts, when its map is read, then it holds every id and no other", (): void => {
  const listed = JSON.parse(readFileSync(join(excel, "generated", "functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  const source = readFileSync(join(excel, "src", "register.ts"), "utf8");
  const map = /functionMap.*?= \{\n([\s\S]*?)\n\};/.exec(source)?.[1] ?? "";
  const ids: (keyof typeof functionMap)[] = [...map.matchAll(/^\s+(\w+): [fu]\.\w+,$/gm)].map(
    (m) => m[1] ?? "",
  );
  assert.deepEqual([...ids].sort(), listed.functions.map((entry) => entry.id).sort());
});
