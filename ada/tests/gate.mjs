import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const read = path => readFileSync(path, 'utf8');
const gate = read('ada/gate.sh');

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

test('Given Alire manifests when versions and dependencies are read then library has no dependency', () => {
  const version = read('Cargo.toml').match(/^version = "([^"]+)"/m)[1];
  for (const file of ['ada/alire.toml', 'ada/tests/alire.toml']) {
    assert.equal(read(file).match(/^version = "([^"]+)"/m)[1], version);
  }
  assert.ok(!read('ada/alire.toml').includes('depends-on'));
  assert.ok(read('ada/tests/alire.toml').includes('aunit = "*"'));
});
