// Add-in tooling (Node standard library only): functions.json, manifest check, build.
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const args = process.argv.slice(2);
const rootIndex = args.indexOf("--root");
const excel = rootIndex < 0 ? resolve(here, "..") : resolve(args.splice(rootIndex, 2)[1] ?? "");
const repo = resolve(excel, "..");
const [command, ...rest] = args;
const fail = (message) => {
  console.error(`addin: ${message}`);
  process.exit(1);
};

const TYPES = {
  number: ["number", "scalar"],
  string: ["string", "scalar"],
  "number[][]": ["number", "matrix"],
  "(number | string)[][]": ["any", "matrix"],
  "(number | string)[][] | false": ["any", "matrix"],
};
const typeOf = (text, where) => {
  const found = TYPES[text.trim()];
  return found ? { type: found[0], dimensionality: found[1] } : fail(`${where}: type ${text}`);
};

function parseSource(text) {
  const found = [];
  for (const block of text.matchAll(
    /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([\s\S]*?)\)\s*:\s*([^{]+?)\s*\{/g,
  )) {
    const lines = block[1].split("\n").map((line) => line.replace(/^\s*\*? ?/, "").trim());
    const tags = [];
    const description = [];
    for (const line of lines) {
      if (line.startsWith("@")) tags.push(line);
      else if (tags.length > 0) tags[tags.length - 1] += ` ${line}`;
      else if (line) description.push(line);
    }
    const custom = tags.find((tag) => tag.startsWith("@customfunction"));
    if (!custom) continue;
    const id = custom.split(/\s+/)[1] ?? fail(`${block[2]}: @customfunction without a name`);
    if (description.length === 0) fail(`${id}: no description`);
    const texts = new Map();
    for (const tag of tags.filter((t) => t.startsWith("@param"))) {
      const [, name = "", ...words] = tag.split(/\s+/);
      if (words.length === 0) fail(`${id}: @param ${name} has no text`);
      texts.set(name, words.join(" "));
    }
    const parameters = block[3]
      .split(",")
      .map((part) => part.trim())
      .filter(Boolean)
      .map((part) => {
        const [name = "", type = ""] = part.split(/\s*:\s*/);
        const text = texts.get(name) ?? fail(`${id}: parameter ${name} has no @param`);
        return { name, description: text, ...typeOf(type, `${id}.${name}`) };
      });
    found.push({
      id,
      name: id,
      description: description.join(" "),
      parameters,
      result: typeOf(block[4], `${id} result`),
    });
  }
  return found;
}

function functionsJson() {
  const dir = join(excel, "src");
  const all = readdirSync(dir)
    .filter((file) => file.endsWith(".ts"))
    .sort()
    .flatMap((file) => parseSource(readFileSync(join(dir, file), "utf8")));
  const chunks = all.map((entry) =>
    JSON.stringify(entry, null, 2)
      .split("\n")
      .map((line) => `    ${line}`)
      .join("\n"),
  );
  const owners = chunks.flatMap((chunk, i) => chunk.split("\n").map(() => all[i].id));
  return { text: `{\n  "functions": [\n${chunks.join(",\n")}\n  ]\n}\n`, owners };
}

function runFunctionsJson() {
  const { text, owners } = functionsJson();
  const target = join(excel, "generated", "functions.json");
  if (!rest.includes("--check")) {
    mkdirSync(dirname(target), { recursive: true });
    writeFileSync(target, text);
    return;
  }
  const have = (existsSync(target) ? readFileSync(target, "utf8") : "").split("\n");
  const want = text.split("\n");
  const at = want.findIndex((line, i) => line !== have[i]);
  if (at < 0 && have.length === want.length) return;
  const line = Math.max(at, 0);
  const owner = owners[line - 3] ?? "file";
  fail(
    `functions.json differs at line ${line + 1} (function ${owner}): expected ${want[line]}, found ${have[line]}`,
  );
}

function manifestUrls(xml) {
  return [...xml.matchAll(/<bt:Url\s+id="([^"]+)"\s+DefaultValue="([^"]*)"/g)].map((m) => m[2]);
}

function outputNames() {
  return ["functions.html", "functions.json", "manifest.xml", ...scriptNames()];
}
const scriptNames = () => ["excel/src/register.js"];

function checkManifest() {
  const xml = readFileSync(join(excel, "manifest.xml"), "utf8");
  const stack = [];
  for (const m of xml.replace(/<!--[\s\S]*?-->/g, "").matchAll(/<(\/?)([\w:]+)[^>]*?(\/?)>/g)) {
    if (m[3] || m[0].startsWith("<?")) continue;
    if (!m[1]) stack.push(m[2]);
    else if (stack.pop() !== m[2]) fail(`manifest: unbalanced </${m[2]}>`);
  }
  if (stack.length > 0) fail(`manifest: unclosed <${stack.pop()}>`);
  const id = /<Id>([^<]*)<\/Id>/.exec(xml)?.[1] ?? "";
  if (!/^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i.test(id)) fail("manifest: Id is not a GUID");
  const space = /id="Functions\.Namespace"\s+DefaultValue="([^"]*)"/.exec(xml)?.[1];
  if (space !== "MATOPTICAL") fail(`manifest: namespace is ${space}, expected MATOPTICAL`);
  const version = JSON.parse(readFileSync(join(excel, "package.json"), "utf8")).version;
  const found = /<Version>([^<]*)<\/Version>/.exec(xml)?.[1];
  if (found !== `${version}.0`) fail(`manifest: Version ${found}, expected ${version}.0`);
  for (const url of manifestUrls(xml)) {
    const path = new URL(url).pathname.slice(1);
    if (!outputNames().includes(path)) fail(`manifest: ${url} is not a file the build writes`);
  }
}

function run(program, programArgs) {
  const result = spawnSync(program, programArgs, { stdio: "inherit" });
  if (result.status !== 0) fail(`${program} failed`);
}

function build() {
  const out = resolve(rest[0] ?? fail("build needs an output directory"));
  runFunctionsJson();
  checkManifest();
  run("tsc", [
    "-p",
    join(excel, "tsconfig.json"),
    "--outDir",
    out,
    "--rootDir",
    repo,
    "--noEmit",
    "false",
  ]);
  cpSync(join(repo, "wasm", "js"), join(out, "wasm", "js"), { recursive: true });
  const wasm = join(repo, "target", "wasm", "ricemath_materials_optical_wasm.wasm");
  if (existsSync(wasm)) cpSync(wasm, join(out, "ricemath_materials_optical_wasm.wasm"));
  else console.log("SKIPPED: wasm module is not built");
  cpSync(join(excel, "src", "functions.html"), join(out, "functions.html"));
  cpSync(join(excel, "generated", "functions.json"), join(out, "functions.json"));
  cpSync(join(excel, "manifest.xml"), join(out, "manifest.xml"));
  for (const name of outputNames())
    if (!existsSync(join(out, name))) fail(`build: ${name} missing`);
}

const commands = { "functions-json": runFunctionsJson, "check-manifest": checkManifest, build };
(
  commands[command] ??
  (() => fail("commands: functions-json [--check], check-manifest, build <out>"))
)();
