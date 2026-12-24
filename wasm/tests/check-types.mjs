// Given the declarations and loaded module, every public value and member must agree.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import * as api from '../js/materials-optical.js';

const source = await readFile(new URL('../js/materials-optical.js', import.meta.url), 'utf8');
const types = await readFile(new URL('../js/materials-optical.d.ts', import.meta.url), 'utf8');
const names = text => [...text.matchAll(/^export (?:async )?(?:const|let|var|class|function) (\w+)/gm)].map(m => m[1]).sort();
assert.doesNotMatch(source, /export\s*(?:\{|default\b)/);
assert.doesNotMatch(types, /export\s*(?:\{|default\b)/);
assert.deepEqual(names(source), Object.keys(api).sort());
assert.deepEqual(names(types), Object.keys(api).sort());
const body = types.match(/export interface Functions\s*\{([^}]+)\}/s);
assert.ok(body, 'Functions interface is missing');
const listed = [...body[1].matchAll(/^\s*(\w+)\(/gm)].map(m => m[1]);
const members = [...new Set(listed)].sort();
// A plain overload comes first; the measured overload of a function follows it.
for (const name of members) {
  const lines = body[1].split('\n').filter(l => l.trim().startsWith(`${name}(`));
  assert.ok(lines.length <= 2, name);
  if (lines.length === 2) assert.ok(!lines[0].includes('Measured') && lines[1].includes('Measured'), `${name}: plain overload first`);
}
const m = await api.load(await readFile(process.argv[2] ?? 'target/wasm/ricemath_materials_optical_wasm.wasm'));
assert.deepEqual(['call', ...members].sort(), Object.keys(m.f64).sort());
assert.deepEqual(Object.keys(m.f32).sort(), Object.keys(m.f64).sort());
const pkg = JSON.parse(await readFile(new URL('../js/package.json', import.meta.url), 'utf8'));
assert.equal(Object.hasOwn(pkg, 'private'), false, 'package.json must have no private key');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  assert.deepEqual(Object.keys(pkg[key] ?? {}), [], key);
}
console.log(`types check: ${Object.keys(api).length} value exports, ${members.length} function members`);
