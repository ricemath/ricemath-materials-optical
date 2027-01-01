// Given wasm/js/README.md, when this test runs, then the sections are in order, every member of the package
// has a section with all its parts, every link is absolute, no line names the old repository name, and
// every example block runs on the built package and prints the text block that follows it.
// Run: node --test wasm/tests/readme.mjs  (needs target/wasm/ricemath_materials_optical_wasm.wasm)
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';
import { load } from '../js/materials-optical.js';

const root = fileURLToPath(new URL('../..', import.meta.url));
const jsDir = join(root, 'wasm', 'js');
const readme = readFileSync(join(jsDir, 'README.md'), 'utf8');
const OLD_NAME = 'ricemath-materials-optical-rust';
const SECTIONS = [
  '# @ricemath/materials-optical, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions', '## Uncertain inputs',
  '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes',
];
const PARTS = ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method', 'Single precision'];

const wasm = [join(root, 'target', 'wasm', 'ricemath_materials_optical_wasm.wasm'), join(jsDir, 'materials-optical.wasm')].find(existsSync);

const headings = (text, levels) => {
  let fenced = false;
  const found = [];
  for (const line of text.split('\n')) {
    if (line.startsWith('```')) fenced = !fenced;
    else if (!fenced && levels.some(level => line.startsWith(`${level} `))) found.push(line);
  }
  return found;
};

test('sections are in the order of the row', () => {
  assert.deepEqual(headings(readme, ['#', '##']), SECTIONS);
});

test('the Languages line comes first and the start has a description and the install steps before the functions', () => {
  const at = text => readme.indexOf(text);
  assert.ok(at('**Languages:**') < at('This library calculates how light moves'));
  assert.ok(at('This library calculates how light moves') < at('## Install'));
  assert.ok(at('## Install') < at('npm install @ricemath/materials-optical'));
  assert.ok(at('npm install @ricemath/materials-optical') < at('## Functions'));
});

test('every link starts with https://', () => {
  const targets = [...readme.matchAll(/\]\(([^)]*)\)/g)].map(match => match[1]);
  assert.ok(targets.length > 0, 'README has no link');
  for (const target of targets) assert.ok(target.startsWith('https://') || target.startsWith('#'), `link is not absolute https: ${target}`);
  for (const target of readme.match(/https?:\/\/[^\s)`]+/g) ?? []) assert.ok(target.startsWith('https://'), `link is not https: ${target}`);
});

test('every link to a section of the page has a heading', () => {
  const anchors = new Set(headings(readme, ['###']).map(line => line.slice(4).replaceAll('`', '').toLowerCase().replaceAll(' ', '-')));
  for (const [, target] of readme.matchAll(/\]\(#([^)]*)\)/g)) assert.ok(anchors.has(target), `no section for #${target}`);
});

test('no line names the old repository name', () => {
  readme.split('\n').forEach((line, index) => {
    assert.ok(!line.includes(OLD_NAME), `line ${index + 1} names ${OLD_NAME}: ${line}`);
  });
});

test('every function of the package has its own section with all parts', async () => {
  assert.ok(wasm, 'no built .wasm file: run the WebAssembly build step first');
  const m = await load(await WebAssembly.compile(readFileSync(wasm)));
  // Suffix forms share the Number types section and catalogue tests.
  const names = Object.keys(m.f64).filter(name => name !== 'call' && !/(F32|Ratio|I64)$/.test(name));
  assert.ok(names.length >= 45, `only ${names.length} members`);
  for (const name of names) {
    const start = readme.indexOf(`\n### \`${name}\`\n`);
    assert.ok(start >= 0, `no section for ${name}`);
    const rest = readme.slice(start + 1);
    const end = rest.slice(4).search(/\n#{1,3} /);
    const section = end < 0 ? rest : rest.slice(0, end + 4);
    for (const part of PARTS) assert.ok(section.includes(`- **${part}:**`), `${name}: no ${part}`);
    assert.ok(section.includes('```js'), `${name}: no example`);
    assert.ok(section.includes(`m.f32.${name}`), `${name}: no single precision text`);
  }
});

test('every example block runs on the built package and prints the block after it', () => {
  assert.ok(wasm, 'no built .wasm file: run the WebAssembly build step first');
  const dir = mkdtempSync(join(tmpdir(), 'readme-example-'));
  copyFileSync(join(jsDir, 'materials-optical.js'), join(dir, 'materials-optical.js'));
  copyFileSync(wasm, join(dir, 'materials-optical.wasm'));
  writeFileSync(join(dir, 'package.json'), '{"type":"module"}\n');
  const blocks = [...readme.matchAll(/```js\n((?:(?!```)[\s\S])*)```\n\n```text\n((?:(?!```)[\s\S])*)```/g)];
  assert.ok(blocks.length >= 45, `only ${blocks.length} example blocks`);
  const preamble = "import { load } from './materials-optical.js';\nconst m = await load();\n";
  blocks.forEach(([, code, expected], index) => {
    const program = code.startsWith('import')
      ? code.replace("'@ricemath/materials-optical'", "'./materials-optical.js'")
      : preamble + code;
    writeFileSync(join(dir, `example${index}.mjs`), program);
    const actual = execFileSync('node', [join(dir, `example${index}.mjs`)], { encoding: 'utf8' });
    assert.equal(actual.trimEnd(), expected.trimEnd(), `example ${index}: ${code.split('\n')[0]}`);
  });
});
