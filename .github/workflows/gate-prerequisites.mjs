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

test('Given the gate source, then only file guards skip outside Excel', () => {
  const excelAt = source.indexOf('step "Excel:');
  assert.ok(excelAt > 0, 'gate must contain the Excel steps');
  const before = source.slice(0, excelAt);
  const skips = before.split('\n').filter(line => line.includes('SKIPPED'));
  assert.equal(skips.length, 3);
  // The wheel step skips only when the Python build modules setuptools and wheel are missing.
  for (const line of skips) {
    assert.match(line, /SKIPPED: (no (C|JavaScript) files|setuptools or wheel is not installed)/);
  }
  const xllAt = source.indexOf('XLL_CC=');
  const excelSkips = source.slice(excelAt, xllAt).split('\n').filter(line => line.includes('SKIPPED'));
  assert.ok(excelSkips.length > 0);
  for (const line of excelSkips) {
    assert.match(line, /SKIPPED:.*(tsc|eslint|prettier|node|@types\/node)/);
  }
  assert.doesNotMatch(source, /\bhave(?:_go)?\b/);
  assert.match(source, /node --test \.github\/workflows\/gate-prerequisites\.mjs/);
});

test('Given missing Excel tools, when the Excel section runs, then it skips and ends green', () => {
  const marker = 'JS_TOOLS="${RICEMATH_JS_TOOLS:';
  const at = source.indexOf(marker);
  assert.ok(at > 0, 'gate must contain the Excel tool prefix');
  const result = spawnSync('/bin/bash', ['-c', `set -eu\nstep() { :; }\ncommand() { return 1; }\n${source.slice(at)}`], {
    encoding: 'utf8', timeout: 5000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  for (const tool of ['tsc', 'eslint', 'prettier', 'node']) {
    assert.match(result.stdout, new RegExp(`SKIPPED: .*${tool}`));
  }
  assert.ok(result.stdout.endsWith('GATE GREEN\n'), result.stdout);
});

const releaseStep = 'step "release files: CITATION.cff and .zenodo.json"\n';
function checkRelease(t, change = () => {}) {
  assert.ok(source.includes(releaseStep), 'gate must contain the release files step');
  const root = sandbox(t);
  const files = {
    citation: readFileSync(new URL('../../CITATION.cff', import.meta.url), 'utf8'),
    zenodo: readFileSync(new URL('../../.zenodo.json', import.meta.url), 'utf8'),
  };
  change(files);
  writeFileSync(join(root, 'CITATION.cff'), files.citation);
  writeFileSync(join(root, '.zenodo.json'), files.zenodo);
  const body = source.split(releaseStep)[1].split('\nstep "')[0];
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail\n${body}`], {
    cwd: root, encoding: 'utf8', timeout: 5000,
  });
}

test('Given the real release files, when the release step runs, then blank owner fields pass', t => {
  const result = checkRelease(t);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

for (const field of ['doi', 'publication_date', 'orcid']) {
  test(`Given filled Zenodo ${field}, when the release step runs, then it fails`, t => {
    const result = checkRelease(t, files => {
      const metadata = JSON.parse(files.zenodo);
      if (field === 'orcid') metadata.creators.push({ name: 'Test', orcid: 'filled' });
      else metadata[field] = 'filled';
      files.zenodo = JSON.stringify(metadata);
    });
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /gate: ERROR: release files:/);
  });
}

for (const field of ['doi', 'date-released', 'orcid']) {
  test(`Given filled citation ${field}, when the release step runs, then it fails`, t => {
    const result = checkRelease(t, files => {
      if (field === 'orcid') files.citation = files.citation.replace('    given-names: "Kevin J."', '    given-names: "Kevin J."\n    orcid: "filled"');
      else files.citation = `${field}: "filled"\n${files.citation}`;
    });
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /gate: ERROR: release files:/);
  });
}

test('Given explicitly empty citation owner fields, when the release step runs, then it passes', t => {
  const result = checkRelease(t, files => {
    files.citation = `doi: ""\ndate-released: ""\n${files.citation}`.replace('    given-names: "Kevin J."', '    given-names: "Kevin J."\n    orcid: ""');
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

for (const [name, change] of [
  ['invalid JSON', files => { files.zenodo = '{'; }],
  ['mismatched title', files => { files.zenodo = files.zenodo.replace('ricemath-materials-optical', 'different'); }],
  ['wrong Zenodo license', files => { files.zenodo = files.zenodo.replace('MIT OR Apache-2.0', 'MIT'); }],
  ['wrong citation license', files => { files.citation = files.citation.replace('MIT OR Apache-2.0', 'MIT'); }],
  ['wrong CFF version', files => { files.citation = files.citation.replace('1.2.0', '1.1.0'); }],
  ['missing title', files => { files.citation = files.citation.replace(/^title:.*\n/m, ''); }],
  ['missing Zenodo owner field', files => {
    const metadata = JSON.parse(files.zenodo);
    delete metadata.doi;
    files.zenodo = JSON.stringify(metadata);
  }],
]) {
  test(`Given ${name}, when the release step runs, then it fails`, t => {
    const result = checkRelease(t, change);
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /gate: ERROR: release files:/);
  });
}

test('Given CI, when pushes or pull requests run, then pinned actions prepare and run the gate', t => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  const result = checkWorkflow(t, workflow);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on: \[push, pull_request\]$/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /^  gate:\n    runs-on: ubuntu-24\.04$/m);
  assert.match(workflow, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt\n\s+rustup default 1\.100\.1/);
  assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
  assert.match(workflow, /node-version: 22/);
  assert.match(workflow, /go-version: '1\.26\.11'\n\s+cache: false/);
  const commands = [...workflow.matchAll(/^      - run: (.*)$/gm)].map(match => match[1]);
  assert.deepEqual(commands, [
    'bash .github/workflows/gate-setup.sh',
    'node --test .github/workflows/gate-prerequisites.mjs',
    'nice -n 10 tools/gate.sh',
  ]);
});
