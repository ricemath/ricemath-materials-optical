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
  'aarch64-linux-gnu-gcc', 'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'dotnet', 'g++', 'gcc', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'nm', 'node', 'perl',
  'perlcritic', 'perltidy', 'prove', 'python3', 'qemu-aarch64', 'ruff', 'rustup', 'staticcheck', 'tsc',
];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'aarch64-unknown-linux-gnu'];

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
  assert.equal(skips.length, 2);
  // The pyo3 wheel step never skips: only the C and JavaScript file guards may skip here.
  for (const line of skips) {
    assert.match(line, /SKIPPED: no (C|JavaScript) files/);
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
  assert.match(workflow, /^on:\n {2}push:\n {4}branches: \[main, 'dev-\*', 'release\/\*\*'\]\n {4}tags: \['\*\*'\]\n {2}pull_request:\nconcurrency:\n {2}group: gate-\$\{\{ github\.ref \}\}\n {2}cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}\n/m);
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

const packageStep = 'step "crates.io package: file list and size"\n';
const repoRoot = fileURLToPath(new URL('../../', import.meta.url));
let repoList;
function realPackageList() {
  if (repoList === undefined) {
    const listed = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
      cwd: repoRoot, encoding: 'utf8', timeout: 30000,
    });
    assert.ifError(listed.error);
    assert.equal(listed.status, 0, listed.stderr);
    repoList = listed.stdout.split('\n').filter(Boolean);
  }
  return repoList;
}
function checkPackage(t, { list = realPackageList(), exitCode = 0 } = {}) {
  assert.ok(source.includes(packageStep), 'gate must contain the crates.io package step');
  const root = sandbox(t);
  writeFileSync(join(root, 'list.txt'), list.map(line => `${line}\n`).join(''));
  writeFileSync(join(root, 'bin/cargo'), `#!/bin/sh\ncat "${join(root, 'list.txt')}"\nexit ${exitCode}\n`, { mode: 0o755 });
  const body = source.split(packageStep)[1].split('\nstep "')[0];
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail\n${body}`], {
    cwd: root, encoding: 'utf8', timeout: 10000,
    env: { ...process.env, PATH: `${join(root, 'bin')}:${process.env.PATH}` },
  });
}

test('Given the package list of this repository, when the package step runs, then it passes', t => {
  const result = checkPackage(t);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});

test('Given an extra path tools/gate.sh, when the package step runs, then it fails and names it', t => {
  const result = checkPackage(t, { list: [...realPackageList(), 'tools/gate.sh'] });
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gate: ERROR: crates\.io package: path not allowed in the package: tools\/gate\.sh/);
});

test('Given a list without LICENSE-MIT, when the package step runs, then it fails', t => {
  const result = checkPackage(t, { list: realPackageList().filter(path => path !== 'LICENSE-MIT') });
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gate: ERROR: crates\.io package: required path missing from the package: LICENSE-MIT/);
});

test('Given a cargo that exits 1, when the package step runs, then it fails', t => {
  const result = checkPackage(t, { exitCode: 1 });
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gate: ERROR: crates\.io package: cargo package --list failed/);
});

function checkReleaseWorkflow(t, workflow) {
  const pins = checkWorkflow(t, workflow);
  assert.ifError(pins.error);
  assert.equal(pins.status, 0, pins.stdout + pins.stderr);
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n/m);
  assert.match(workflow, /^permissions:\n {2}contents: read\n/m);
  assert.doesNotMatch(workflow, /secrets\./, 'release.yml must not reference any secret');
  assert.equal((workflow.match(/CARGO_REGISTRY_TOKEN/g) ?? []).length, 1, 'exactly one token reference');
  const [, check, publish] = workflow.split(/^ {2}(?=check:|publish-crate:)/m);
  assert.match(check, /^check:\n {4}runs-on: ubuntu-24\.04\n/m);
  assert.doesNotMatch(check, /id-token/, 'id-token must not be in the check job');
  assert.doesNotMatch(check, /tools\/gate\.sh|gate-setup\.sh/, 'the check job must not run the full gate');
  assert.match(check, /cargo test --workspace --locked --release/);
  assert.match(check, /cargo package --locked/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /if: startsWith\(github\.ref, 'refs\/tags\/'\)/);
  assert.match(publish, /^publish-crate:\n {4}needs: check\n {4}if: startsWith\(github\.ref, 'refs\/tags\/v'\)\n {4}runs-on: ubuntu-24\.04\n {4}environment: crates-io\n {4}permissions:\n {6}contents: read\n {6}id-token: write\n/m);
  for (const line of workflow.match(/^\s*(?:- )?uses: .*$/gm)) {
    assert.match(line, /@[0-9a-f]{40} # (v\S+|stable)$/, line);
  }
  assert.match(publish, /id: exists[\s\S]*curl -sf "https:\/\/index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}"/);
  const publishSteps = publish.split(/^ {6}- /m).slice(1);
  const cargoSteps = publishSteps.filter(step => step.startsWith('run: cargo publish --locked\n'));
  assert.equal(cargoSteps.length, 1, 'exactly one cargo publish step');
  assert.match(cargoSteps[0], /^run: cargo publish --locked\n {8}if: steps\.exists\.outputs\.found == 'false'\n {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n\s*$/, 'token comes only from the auth step, in the cargo publish step env');
}

test('Given release.yml, when checked, then a v* tag publishes by trusted publishing and no secret is used', t => {
  checkReleaseWorkflow(t, readFileSync(new URL('./release.yml', import.meta.url), 'utf8'));
});

const releaseMutations = [
  ['a secret token at job level', text => text.replace('  publish-crate:\n', '  publish-crate:\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n')],
  ['a secret token in the cargo publish step', text => text.replace('CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}', 'CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}')],
  ['id-token moved to the check job', text => text.replace('      id-token: write\n', '').replace('  check:\n    runs-on: ubuntu-24.04\n', '  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n')],
  ['the environment removed', text => text.replace('    environment: crates-io\n', '')],
  ['the full gate run in the check job', text => text.replace('      - run: cargo fetch --locked\n', '      - run: cargo fetch --locked\n      - run: nice -n 10 tools/gate.sh\n')],
];
for (const [name, mutate] of releaseMutations) {
  test(`Given ${name} in release.yml, when the release workflow is checked, then it fails`, t => {
    const workflow = readFileSync(new URL('./release.yml', import.meta.url), 'utf8');
    const mutated = mutate(workflow);
    assert.notEqual(mutated, workflow, 'mutation must change the workflow');
    assert.throws(() => checkReleaseWorkflow(t, mutated));
  });
}

const setupSource = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
const lockfiles = spawnSync('git', ['ls-files', 'Cargo.lock', '**/Cargo.lock'], {
  cwd: repoRoot, encoding: 'utf8', timeout: 5000,
});
assert.ifError(lockfiles.error);
assert.equal(lockfiles.status, 0, lockfiles.stderr);
const manifests = lockfiles.stdout.trim().split('\n').map(path => path.replace(/Cargo\.lock$/, 'Cargo.toml'));

function runSetup(t, text = setupSource, locks = lockfiles.stdout) {
  const root = sandbox(t);
  mkdirSync(join(root, '.github/workflows'), { recursive: true });
  const script = join(root, '.github/workflows/gate-setup.sh');
  writeFileSync(script, text);
  for (const tool of ['sudo', 'npm', 'python3', 'rustup', 'go', 'cargo']) {
    writeFileSync(join(root, 'bin', tool), `#!/bin/bash\nprintf '%s\\0' '${tool}' "$@"\nprintf '\\n'\n`, { mode: 0o755 });
  }
  writeFileSync(join(root, 'bin/git'), '#!/bin/bash\nprintf "%s" "$TEST_LOCKFILES"\n', { mode: 0o755 });
  symlinkSync('/bin/dirname', join(root, 'bin/dirname'));
  symlinkSync('/usr/bin/nice', join(root, 'bin/nice'));
  writeFileSync(join(root, 'bin/mktemp'), '#!/bin/bash\nprintf \"%s\\n\" \"$TEST_APT_SOURCES\"\n', { mode: 0o755 });
  const result = spawnSync('/bin/bash', [script], {
    env: { HOME: root, PATH: join(root, 'bin'), TEST_LOCKFILES: locks, GITHUB_PATH: join(root, 'github-path'), TEST_APT_SOURCES: join(root, 'apt.sources') },
    encoding: 'utf8', timeout: 5000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.equal(readFileSync(join(root, 'github-path'), 'utf8'),
    `${root}/.local/share/ricemath-js-tools/node_modules/.bin\n`,
    'setup must expose the npm tools to later workflow steps');
  return result.stdout.trim().split('\n').map(line => line.split('\0').filter(Boolean));
}

test('Given all repository lockfiles, when setup runs, then every manifest is fetched locked', t => {
  const calls = runSetup(t);
  for (const manifest of manifests) {
    assert.ok(calls.some(args => args[0] === 'cargo' && args.includes('fetch') &&
      args.includes('--locked') && args.includes('--manifest-path') && args.includes(manifest)),
    `setup must fetch ${manifest} with --locked`);
  }
});

// These commands are part of the Ubuntu image or the pinned language toolchains.
const imageTools = new Set([
  'awk', 'bash', 'basename', 'cat', 'cmp', 'cp', 'cut', 'date', 'diff', 'dirname',
  'env', 'find', 'git', 'grep', 'ls', 'mkdir', 'mktemp', 'nice', 'rm', 'sed', 'sort',
  'tail', 'tar', 'cargo', 'rustc', 'rustup', 'go', 'node', 'perl', 'prove', 'podchecker', 'python3',
]);
const aptTools = {
  dotnet: 'dotnet-sdk-10.0', nm: 'binutils', ld: 'binutils', as: 'binutils', ar: 'binutils', 'aarch64-linux-gnu-gcc': 'gcc-aarch64-linux-gnu', 'qemu-aarch64': 'qemu-user', 'c++': 'build-essential', cc: 'build-essential',
  'g++': 'build-essential', gcc: 'build-essential', 'clang-tidy': 'clang-tidy', cppcheck: 'cppcheck',
  perlcritic: 'libperl-critic-perl', perltidy: 'perltidy',
  octave: 'octave', mkoctfile: 'liboctave-dev',
  'x86_64-w64-mingw32-gcc': 'gcc-mingw-w64-x86-64', wine: 'wine',
};
const pythonTools = {
  ruff: 'ruff==0.17.6', pytest: 'pytest==9.2.0',
  mh_style: 'miss-hit==0.9.44', mh_lint: 'miss-hit==0.9.44', mh_metric: 'miss-hit==0.9.44',
  maturin: 'maturin==1.16.0', pip: 'pip==25.1.1',
};
const npmTools = {
  tsc: 'typescript@5.9.3', eslint: 'eslint@9.39.5',
  'typescript-eslint': 'typescript-eslint@8.74.0', prettier: 'prettier@3.10.1',
  '@types/node': '@types/node@22.20.7',
};
const goTools = {
  gofumpt: 'mvdan.cc/gofumpt@v0.8.0', goimports: 'golang.org/x/tools/cmd/goimports@v0.31.0',
  staticcheck: 'honnef.co/go/tools/cmd/staticcheck@v0.8.2',
  'golangci-lint': 'github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0',
};

function validateSetup(calls, gateText = source) {
  const installed = (command, token) => calls.some(args => {
    if (args[0] !== command || !args.includes(token)) return false;
    if (command === 'rustup') return args[1] === 'target' && args[2] === 'add';
    if (command === 'sudo') return args[1] === 'apt-get' && args.includes('install');
    return args.includes('install');
  });
  const required = new Set([
    ...[...gateText.matchAll(/for tool in ([^;]+); do/g)].flatMap(match => match[1].split(/\s+/)),
    ...[...gateText.matchAll(/command -v ([\w+.-]+)/g)].map(match => match[1]),
    ...Object.keys(pythonTools), ...Object.keys(npmTools), ...Object.keys(goTools),
    'x86_64-w64-mingw32-gcc', 'wine',
  ]);
  const missing = [];
  for (const tool of required) {
    if (imageTools.has(tool)) continue;
    const ok = aptTools[tool] ? installed('sudo', aptTools[tool]) :
      pythonTools[tool] ? installed('python3', pythonTools[tool]) :
        npmTools[tool] ? installed('npm', npmTools[tool]) :
          goTools[tool] ? installed('go', goTools[tool]) : false;
    if (!ok) missing.push(tool);
  }
  assert.deepEqual(missing, [], `setup must install ${missing.join(', ')}`);
  for (const [module, pkg] of [
    ['FFI::Platypus', 'libffi-platypus-perl'], ['Test2::V0', 'libtest2-suite-perl'],
    ['venv', 'python3-venv'], ['Python headers', 'python3-dev'], ['pip bootstrap', 'python3-pip'],
  ]) assert.ok(installed('sudo', pkg), `setup must install ${module}`);
  const requiredTargets = new Set([
    ...[...gateText.matchAll(/^require_target (\S+)$/gm)].map(match => match[1]),
    ...[...gateText.matchAll(/^XLL_TARGET=(\S+)$/gm)].map(match => match[1]),
    ...[...gateText.matchAll(/--target ([a-z0-9]+(?:-[a-z0-9]+){2,})/g)].map(match => match[1]),
  ]);
  for (const target of requiredTargets) {
    assert.ok(installed('rustup', target), `setup must install ${target}`);
  }
}

test('Given gate prerequisites, when setup runs, then every provider and target is installed', t => {
  validateSetup(runSetup(t));
});

for (const [tool, token] of Object.entries({ ...aptTools, ...pythonTools, ...npmTools, ...goTools })) {
  test(`Given ${tool} removed from setup, when coverage is checked, then it fails and names ${tool}`, t => {
    const calls = runSetup(t, setupSource.replaceAll(token, 'removed-prerequisite'));
    assert.throws(() => validateSetup(calls), error => error.message.includes(tool));
  });
}

test('Given a new gate tool, when setup has no provider, then coverage fails and names it', t => {
  assert.throws(() => validateSetup(runSetup(t), `${source}\nfor tool in new-gate-tool; do\n`), /new-gate-tool/);
});

test('Given another independent lockfile, when setup runs, then its manifest is fetched too', t => {
  const calls = runSetup(t, setupSource, `${lockfiles.stdout}nested/new crate/Cargo.lock\n`);
  assert.ok(calls.some(args => args.join(' ') === 'cargo fetch --locked --manifest-path nested/new crate/Cargo.toml'));
});

test('Given setup, when package versions are checked, then the signed apt snapshot and language pins are fixed', () => {
  assert.match(setupSource, /https:\/\/snapshot\.ubuntu\.com\/ubuntu\/20261201T000000Z noble /);
  assert.match(setupSource, /Dir::Etc::sourcelist=/);
  assert.match(setupSource, /Dir::Etc::sourceparts=-/);
  assert.doesNotMatch(setupSource, /trusted=yes|AllowUnauthenticated/);
  for (const file of ['ci.yml']) {
    const text = readFileSync(new URL(file, import.meta.url), 'utf8');
    assert.match(text, /node-version: 22\.22\.1/);
    assert.match(text, /go-version: '1\.26\.11'/);
    assert.match(text, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt/);
  }
});

test('Given setup and gate scripts, when syntax is checked, then Bash and Node accept them', () => {
  for (const file of [gate, fileURLToPath(new URL('./gate-setup.sh', import.meta.url))]) {
    const result = spawnSync('bash', ['-n', file], { encoding: 'utf8', timeout: 5000 });
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stderr);
  }
  const result = spawnSync(process.execPath, ['--check', fileURLToPath(import.meta.url)], { encoding: 'utf8', timeout: 5000 });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
});

for (const target of [...targets, 'x86_64-pc-windows-gnu']) {
  test(`Given ${target} removed from setup, when coverage runs, then it names the target`, t => {
    assert.throws(() => validateSetup(runSetup(t, setupSource.replaceAll(target, 'removed-target'))),
      error => error.message.includes(target));
  });
}

test('Given a failed cargo fetch, when setup runs, then it stops at that manifest', t => {
  const root = sandbox(t);
  const script = join(root, 'setup.sh');
  const at = setupSource.indexOf('while IFS= read -r lockfile; do');
  assert.ok(at > 0);
  writeFileSync(script, `set -euo pipefail\n${setupSource.slice(at)}`);
  writeFileSync(join(root, 'bin/git'), '#!/bin/bash\nprintf "%s\\n" Cargo.lock python/pyo3/Cargo.lock\n', { mode: 0o755 });
  writeFileSync(join(root, 'bin/cargo'), '#!/bin/bash\nprintf "%s\\n" "$*"\nexit 42\n', { mode: 0o755 });
  const result = spawnSync('/bin/bash', [script], {
    env: { PATH: join(root, 'bin') }, encoding: 'utf8', timeout: 5000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 42, result.stdout + result.stderr);
  assert.match(result.stdout, /fetch --locked --manifest-path Cargo.toml/);
  assert.doesNotMatch(result.stdout, /python\/pyo3/);
});
