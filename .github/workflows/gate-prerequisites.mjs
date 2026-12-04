import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const gate = fileURLToPath(new URL('../../tools/gate.sh', import.meta.url));
const source = readFileSync(gate, 'utf8');
const tools = [
  'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'nm', 'node', 'perl',
  'perlcritic', 'perltidy', 'prove', 'python3', 'ruff', 'rustup', 'staticcheck', 'tsc',
];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown'];

function sandbox(t) {
  const root = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  mkdirSync(join(root, 'bin'));
  return root;
}

function runGate(t, { missingTool, missingTarget, rustupFails = false, missingModule, missingComponent } = {}) {
  const root = sandbox(t);
  const bin = join(root, 'bin');
  symlinkSync('/bin/dirname', join(bin, 'dirname'));
  for (const tool of tools) {
    if (tool === missingTool) continue;
    let body = 'exit 0';
    if (tool === 'cargo') {
      body = missingComponent ? `if [[ "$2" == --version && ( "$1" == fmt || "$1" == clippy ) ]]; then
  [[ "$1" != '${missingComponent ?? ''}' ]]
  exit $?
fi
echo 'unexpected cargo invocation' >&2
exit 73` : "echo 'unexpected cargo invocation' >&2\nexit 73";
    } else if (tool === 'rustup') {
      body = rustupFails ? 'exit 9' : `printf '%s\\n' ${targets.filter(target => target !== missingTarget).map(target => `'${target}'`).join(' ')}`;
    } else if (tool === 'perl' || tool === 'python3') {
      body = `[[ "$*" != *'${missingModule ?? 'no-missing-module'}'* ]]`;
    }
    writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
  }
  return spawnSync('/bin/bash', [gate], {
    env: { HOME: root, PATH: bin }, encoding: 'utf8', timeout: 5000,
  });
}

function rejected(result, message) {
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`Given missing ${tool}, when the gate starts, then it fails before builds`, t => {
    rejected(runGate(t, { missingTool: tool }), `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`Given missing ${target}, when the gate starts, then it fails before builds`, t => {
    rejected(runGate(t, { missingTarget: target }),
      `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}
test('Given failing rustup, when targets are checked, then the gate explains the failure', t => {
  rejected(runGate(t, { rustupFails: true }), 'cannot list installed Rust targets');
});
for (const module of ['FFI::Platypus', 'Test2::V0', 'pytest']) {
  test(`Given missing ${module}, when modules are checked, then the gate fails`, t => {
    rejected(runGate(t, { missingModule: module }),
      `required ${module === 'pytest' ? 'Python' : 'Perl'} module ${module} is missing`);
  });
}
for (const [component, command] of [['rustfmt', 'fmt'], ['clippy', 'clippy']]) {
  test(`Given missing ${component}, when components are checked, then the gate fails`, t => {
    rejected(runGate(t, { missingComponent: command }), `required Rust component ${component} is not installed`);
  });
}

const pinStep = 'step "workflow actions are pinned by full commit hash"\n';
function checkWorkflow(t, contents) {
  const root = sandbox(t);
  if (contents !== undefined) {
    mkdirSync(join(root, '.github/workflows'), { recursive: true });
    writeFileSync(join(root, '.github/workflows/ci.yml'), contents);
  }
  assert.ok(source.includes(pinStep), 'gate must contain the workflow pin step');
  const body = source.split(pinStep)[1].split('\nstep "')[0];
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nfail() { printf 'gate: ERROR: %s\\n' "$*" >&2; exit 1; }\n${body}`], {
    cwd: root, encoding: 'utf8', timeout: 5000,
  });
}
for (const [name, contents, status] of [
  ['no workflow folder', undefined, 0],
  ['unpinned action', '    - uses: actions/checkout@v4\n', 1],
  ['pinned action', `    - uses: actions/checkout@${'a'.repeat(40)} # v4\n`, 0],
  ['missing tag comment', `    - uses: actions/checkout@${'a'.repeat(40)}\n`, 1],
  ['short hash', `    - uses: actions/checkout@${'a'.repeat(39)} # v4\n`, 1],
  ['nonhex hash', `    - uses: actions/checkout@${'z'.repeat(40)} # v4\n`, 1],
  ['action subpath', `    uses: owner/repo/path@${'A'.repeat(40)} # v1\n`, 0],
]) {
  test(`Given ${name}, when workflow pins are checked, then status is ${status}`, t => {
    const result = checkWorkflow(t, contents);
    assert.ifError(result.error);
    assert.equal(result.status, status, result.stdout + result.stderr);
    if (status !== 0) assert.match(result.stderr, /gate: ERROR:.*full commit hash/);
  });
}

test('Given the gate source, then only repository file guards can skip steps', () => {
  const skips = source.split('\n').filter(line => line.includes('SKIPPED'));
  assert.equal(skips.length, 2);
  for (const line of skips) assert.match(line, /SKIPPED: no (C|JavaScript) files/);
  assert.doesNotMatch(source, /\bhave(?:_go)?\b/);
  assert.match(source, /node --test \.github\/workflows\/gate-prerequisites\.mjs/);
});
