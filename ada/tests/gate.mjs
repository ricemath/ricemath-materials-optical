import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const read = path => readFileSync(path, 'utf8');
const gate = read('tools/gate.sh').split('# Ada gate begin.')[1].split('# Ada gate end.')[0];

test('Given no gprbuild when Ada gate runs then all five steps skip and end green', () => {
  const script = `set -euo pipefail
step() { :; }
fail() { exit 1; }
command() { return 1; }
node() { :; }
${gate}
printf 'GATE GREEN\\n'`;
  const result = spawnSync('/bin/bash', ['-c', script], { encoding: 'utf8', timeout: 1000 });
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(result.stdout.trim().split('\n'), [
    'SKIPPED: gprbuild', 'SKIPPED: gnatformat', 'SKIPPED: gnatcheck',
    'SKIPPED: gnatprove', 'SKIPPED: AUnit', 'GATE GREEN',
  ]);
});

test('Given Rust public materials when Ada constants are read then all fields agree', () => {
  const rust = [...read('src/materials.rs').matchAll(/Material \{\s*name: "([^"]+)",\s*formula: (\d+),\s*coefficients: &\[([\s\S]*?)\],\s*range_um: \[([^\]]+)\],\s*references: "([^"]+)"/g)];
  const ada = read('ada/src/ricemath_materials_optical.ads');
  const numbers = text => text.split(',').map(x => x.trim()).filter(Boolean).map(x => Number(x.replaceAll('_', '')));
  assert.equal(rust.length, 13);
  rust.forEach(([, name, formula, coefficients, range, references], i) => {
    const field = suffix => ada.match(new RegExp(`M${i}_${suffix}\\s*: aliased constant [^:]+:=([\\s\\S]*?);`))[1];
    assert.equal(JSON.parse(field('Name').trim()), name);
    const text = [...field('References').matchAll(/"([^"]*)"/g)].map(x => x[1]).join('');
    assert.equal(text, references);
    assert.deepEqual(numbers(field('Coefficients').replace(/[\[\]]/g, '')), numbers(coefficients));
    const record = ada.match(new RegExp(`M${i}\\s*: aliased constant Material :=\\s*\\(M${i}_Name'Access,\\s*(\\d+),\\s*M${i}_Coefficients'Access,\\s*\\[([^\\]]+)\\],\\s*M${i}_References'Access\\)`));
    assert.equal(record[1], formula);
    assert.deepEqual(numbers(record[2]), numbers(range));
  });
});

test('Given Alire manifests when versions and dependencies are read then library has no dependency', () => {
  const version = read('Cargo.toml').match(/^version = "([^"]+)"/m)[1];
  for (const file of ['ada/alire.toml', 'ada/tests/alire.toml']) {
    assert.equal(read(file).match(/^version = "([^"]+)"/m)[1], version);
  }
  assert.ok(!read('ada/alire.toml').includes('depends-on'));
  assert.ok(read('ada/tests/alire.toml').includes('aunit = "*"'));
});
