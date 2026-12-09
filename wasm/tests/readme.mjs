// Given wasm/js/README.md, when this test runs, then the first Node example runs on the built package
// and prints the output of its comments, the sections are in order, every link starts with https://,
// and no line names the old repository name.
// Run: node --test wasm/tests/readme.mjs  (needs target/wasm/ricemath_materials_optical_wasm.wasm)
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = fileURLToPath(new URL('../..', import.meta.url));
const jsDir = join(root, 'wasm', 'js');
const readme = readFileSync(join(jsDir, 'README.md'), 'utf8');
const OLD_NAME = 'ricemath-materials-optical-rust';
const SECTIONS = [
  '# @ricemath/materials-optical', '## Install', '## Example (Node)', '## Example (browser)',
  '## Functions', '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence',
];

const headings = text => {
  let fenced = false;
  const found = [];
  for (const line of text.split('\n')) {
    if (line.startsWith('```')) fenced = !fenced;
    else if (!fenced && line.startsWith('#')) found.push(line);
  }
  return found;
};

test('sections are in the order of the row', () => {
  assert.deepEqual(headings(readme), SECTIONS);
});

test('every link starts with https://', () => {
  const targets = [...readme.matchAll(/\]\(([^)]*)\)/g)].map(match => match[1]);
  assert.ok(targets.length > 0, 'README has no link');
  for (const target of targets) assert.ok(target.startsWith('https://'), `link is not absolute https: ${target}`);
  for (const target of readme.match(/https?:\/\/[^\s)`]+/g) ?? []) assert.ok(target.startsWith('https://'), `link is not https: ${target}`);
});

test('no line names the old repository name', () => {
  readme.split('\n').forEach((line, index) => {
    assert.ok(!line.includes(OLD_NAME), `line ${index + 1} names ${OLD_NAME}: ${line}`);
  });
});

test('the first Node example runs on the built package and prints the expected output', () => {
  const section = readme.slice(readme.indexOf('## Example (Node)'));
  const block = /```js\n([\s\S]*?)```/.exec(section)?.[1];
  assert.ok(block, 'no js block in the Node example');
  const expected = block.split('\n').filter(line => line.startsWith('// > ')).map(line => line.slice(5));
  assert.ok(expected.length > 0, 'the example has no expected output comments');
  const wasm = [join(root, 'target', 'wasm', 'ricemath_materials_optical_wasm.wasm'), join(jsDir, 'materials-optical.wasm')].find(existsSync);
  assert.ok(wasm, 'no built .wasm file: run the WebAssembly build step first');
  const dir = mkdtempSync(join(tmpdir(), 'readme-example-'));
  copyFileSync(join(jsDir, 'materials-optical.js'), join(dir, 'materials-optical.js'));
  copyFileSync(wasm, join(dir, 'materials-optical.wasm'));
  writeFileSync(join(dir, 'package.json'), '{"type":"module"}\n');
  writeFileSync(join(dir, 'example.mjs'), block.replace("'@ricemath/materials-optical'", "'./materials-optical.js'"));
  const actual = execFileSync('node', [join(dir, 'example.mjs')], { encoding: 'utf8' }).trimEnd().split('\n');
  assert.deepEqual(actual, expected);
});
