import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const read = path => readFileSync(path, 'utf8');
const gate = read('ada/gate.sh');

test('Given no gprbuild when Ada gate runs then the step fails and names gprbuild', () => {
  const script = `set -euo pipefail
step() { :; }
fail() { echo "gate: ERROR: $*"; exit 1; }
missing_tool() { echo "MISSING TOOL: $*"; exit 1; }
command() { return 1; }
node() { :; }
${gate}
printf 'GATE GREEN\\n'`;
  const result = spawnSync('/bin/bash', ['-c', script], { encoding: 'utf8', timeout: 1000 });
  assert.equal(result.status, 1);
  assert.ok(result.stdout.includes('gprbuild'), result.stdout);
  assert.ok(!result.stdout.includes('SKIPPED'), result.stdout);
  assert.ok(!result.stdout.includes('GATE GREEN'), result.stdout);
});

test('Given gprbuild but no AUnit project when Ada gate runs then the step fails and names AUnit', () => {
  const script = `set -euo pipefail
step() { :; }
fail() { echo "gate: ERROR: $*"; exit 1; }
missing_tool() { echo "MISSING TOOL: $*"; exit 1; }
command() { [ "$2" = gprls ] && return 1; return 0; }
nice() { return 0; }
node() { :; }
${gate}
printf 'GATE GREEN\\n'`;
  const result = spawnSync('/bin/bash', ['-c', script], { encoding: 'utf8', timeout: 1000 });
  assert.equal(result.status, 1);
  assert.ok(result.stdout.includes('AUnit'), result.stdout);
  assert.ok(!result.stdout.includes('GATE GREEN'), result.stdout);
});

test('Given Alire manifests when versions and dependencies are read then library has no dependency', () => {
  const version = read('Cargo.toml').match(/^version = "([^"]+)"/m)[1];
  for (const file of ['ada/alire.toml', 'ada/tests/alire.toml']) {
    assert.equal(read(file).match(/^version = "([^"]+)"/m)[1], version);
  }
  assert.ok(!read('ada/alire.toml').includes('depends-on'));
  assert.ok(read('ada/tests/alire.toml').includes('aunit = "^26.0.0"'));
  assert.ok(!read('ada/tests/alire.toml').includes('aunit = "*"'));
});

// Coverage: each function with an uncertainty form in the C header has a
// Measured overload in ada/src, or is in one of the two lists below.
const header = read('capi/include/ricemath_materials_optical_uncertain.h');
const cNames = new Set(
  [...header.matchAll(/rm_materials_optical_([a-z0-9_]+?)(?:_f32)?_u\(/g)].map(m => m[1]),
);
const adaName = base => base.split('_').map(p => p[0].toUpperCase() + p.slice(1)).join('_');
const adaSources = ['optical', 'derived', 'cauchy', 'forms', 'oscillator', 'sellmeier', 'polynomial', 'tabulated', 'brendel_bormann']
  .map(m => read(`ada/src/ricemath_materials_optical-${m}.ads`))
  .join('\n');
const hasMeasured = base => {
  const re = new RegExp(`function ${adaName(base)}\\s*\\(([^)]*)\\)\\s*return`, 'gi');
  return [...adaSources.matchAll(re)].some(m => /\bMeasured(_4)?\b/.test(m[1]));
};
// Functions that cannot have an uncertainty form in Ada, each with its reason.
const cannotHave = {};
// Continuation list of the task MATOPT-UNCERTAIN-ALL-FUNCTIONS-ADA: functions
// whose Ada form is still to write. The test fails when one of them is
// written and left in this list, so the list can only shrink.
const continuation = ['conrady_derivatives', 'drude', 'tauc_lorentz', 'refractive_index'];

test('Given the C uncertainty header when ada/src is read then every function has a Measured form or a reason', () => {
  assert.ok(cNames.size >= 19, `header names: ${[...cNames]}`);
  const missing = [...cNames].filter(n => !hasMeasured(n) && !(n in cannotHave) && !continuation.includes(n));
  assert.deepEqual(missing, []);
  for (const n of Object.keys(cannotHave)) assert.ok(cannotHave[n].length > 10, `reason for ${n}`);
  const stale = continuation.filter(n => hasMeasured(n));
  assert.deepEqual(stale, [], 'remove written functions from the continuation list');
  for (const n of continuation) assert.ok(cNames.has(n), `${n} is not in the header`);
});
