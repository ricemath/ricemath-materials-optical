import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const gate = fileURLToPath(new URL('../../tools/gate.sh', import.meta.url));
const source = readFileSync(gate, 'utf8');
const tools = source.match(/^require_tools ([\s\S]*?)\ncd /m)[1].replaceAll('\\\n', ' ').trim().split(/\s+/);
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'aarch64-unknown-linux-gnu', 'x86_64-pc-windows-gnu'];

function sandbox(t) {
  const root = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  mkdirSync(join(root, 'bin'));
  return root;
}

function runGate(t, { missingTool, missingTools = [], missingTarget, rustupFails = false, missingModule, missingComponent, missingToolchain = false, programOnlyMaturin = false, relocatedTool } = {}) {
  const root = sandbox(t);
  const bin = join(root, 'bin');
  for (const tool of tools) {
    if (tool === missingTool || missingTools.includes(tool)) continue;
    if (tool === 'dirname') { symlinkSync('/bin/dirname', join(bin, tool)); continue; }
    let body = 'exit 0';
    if (tool === 'cargo') {
      body = missingComponent ? `if [[ "$2" == --version && ( "$1" == fmt || "$1" == clippy ) ]]; then
  [[ "$1" != '${missingComponent ?? ''}' ]]
  exit $?
fi
echo 'unexpected cargo invocation' >&2
exit 73` : '[[ "$2" == --version ]] || { echo "unexpected cargo invocation" >&2; exit 73; }';
    } else if (tool === 'rustup') {
      body = rustupFails ? 'exit 9' : `if [[ \"$1\" == run ]]; then ${missingToolchain ? 'exit 1' : 'exit 0'}; fi\nprintf '%s\\n' ${targets.filter(target => target !== missingTarget).map(target => `'${target}'`).join(' ')}`;
    } else if (tool === 'perl' || tool === 'python3' || tool === 'Rscript' || tool === 'node') {
      body = `[[ \"$*\" != *'${missingModule ?? 'no-missing-module'}'* ]]`;
      if (tool === 'python3') body = `if [[ \"$1\" == -I ]]; then echo PREFLIGHT-PASSED; exit 71; fi\n${body}\n${programOnlyMaturin ? `[[ \"$*\" != *maturin* ]]` : ''}`;
    }
    const folder = tool === relocatedTool ? join(root, tool === 'gnatcheck' ? '.local/opt/gnatcheck/gate-bin' : '.local/share/ricemath-js-tools/node_modules/.bin') : bin;
    mkdirSync(folder, { recursive: true });
    writeFileSync(join(folder, tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
  }
  return spawnSync('/bin/bash', [gate], {
    env: { HOME: root, PATH: bin }, encoding: 'utf8', timeout: 5000,
  });
}

function rejected(result, message) {
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`MISSING TOOL: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`Given missing ${tool}, when the gate starts, then it fails before builds`, t => {
    rejected(runGate(t, { missingTool: tool }), tool);
  });
}
for (const target of targets) {
  test(`Given missing ${target}, when the gate starts, then it fails before builds`, t => {
    rejected(runGate(t, { missingTarget: target }),
      target);
  });
}
test('Given failing rustup, when targets are checked, then the gate explains the failure', t => {
  rejected(runGate(t, { rustupFails: true }), 'rustup target list --installed');
});
for (const module of ['FFI::Platypus', 'Test2::V0', 'pytest', 'pip', 'venv', 'testthat']) {
  test(`Given missing ${module}, when modules are checked, then the gate fails`, t => {
    rejected(runGate(t, { missingModule: module }),
      module);
  });
}
for (const [component, command] of [['rustfmt', 'fmt'], ['clippy', 'clippy']]) {
  test(`Given missing ${component}, when components are checked, then the gate fails`, t => {
    rejected(runGate(t, { missingComponent: command }), component);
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

for (const tool of ['gnatcheck', 'eslint']) {
  test(`Given ${tool} in its configured tool folder, when preflight runs, then it finds it`, t => {
    const result = runGate(t, { relocatedTool: tool });
    assert.ifError(result.error);
    assert.equal(result.status, 71, result.stdout + result.stderr);
  });
}

for (const programOnlyMaturin of [false, true]) {
  test(`Given installed prerequisites and program-only maturin=${programOnlyMaturin}, when checked, then builds may start`, t => {
    const result = runGate(t, { programOnlyMaturin });
    assert.ifError(result.error);
    assert.equal(result.status, 71, result.stdout + result.stderr);
    assert.match(result.stdout, /PREFLIGHT-PASSED/);
    assert.doesNotMatch(result.stderr, /MISSING TOOL/);
  });
}
for (const module of ['@types/node/package.json', 'typescript-eslint', 'codetools']) {
  test(`Given missing ${module}, when preflight runs, then it fails`, t => {
    rejected(runGate(t, { missingModule: module }), module);
  });
}
test('Given no minimum Rust toolchain, when preflight runs, then it fails', t => {
  rejected(runGate(t, { missingToolchain: true }), 'Rust toolchain');
});

for (const [language, tool] of [['kotlin', 'kotlinc'], ['php', 'php'], ['swift', 'swift'], ['vb', 'dotnet']]) {
  test(`Given no ${tool}, when the standalone ${language} gate runs, then it fails`, t => {
    const root = sandbox(t);
    const bin = join(root, 'bin');
    symlinkSync('/bin/dirname', join(bin, 'dirname'));
    const result = spawnSync('/bin/bash', [fileURLToPath(new URL(`../../${language}/gate.sh`, import.meta.url))], {
      env: { HOME: root, PATH: bin }, encoding: 'utf8', timeout: 5000,
    });
    rejected(result, tool);
  });
}

test('Given no Ruff, when the standalone lint checker runs, then it fails with a tool diagnostic', t => {
  const root = sandbox(t);
  const python = spawnSync('python3', ['-c', 'import sys; print(sys.executable)'], { encoding: 'utf8' });
  assert.ifError(python.error);
  assert.equal(python.status, 0, python.stderr);
  const result = spawnSync(python.stdout.trim(), ['-I', fileURLToPath(new URL('../../tools/lint/check_lints.py', import.meta.url))], {
    env: { ...process.env, PATH: join(root, 'bin') }, encoding: 'utf8', timeout: 5000,
  });
  rejected(result, 'ruff');
});

test('Given several missing tools, when the gate starts, then it names all of them', t => {
  const result = runGate(t, { missingTools: ['cargo', 'maturin', 'gnatcheck'] });
  for (const tool of ['cargo', 'maturin', 'gnatcheck']) rejected(result, tool);
});

test('Given the scripts of the gate, when searched for SKIPPED, then no missing tool is skipped', () => {
  for (const path of ['tools/gate.sh', 'ada/gate.sh', 'kotlin/gate.sh', 'php/gate.sh', 'swift/gate.sh', 'vb/gate.sh', 'tools/gate.d/12-number-forms.sh', 'tools/gate.d/50-language-functions.sh', 'tools/gate.d/60-lint-script.sh']) {
    const text = readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');
    assert.doesNotMatch(text, /(?:echo|printf).*SKIPPED/, path);
  }
  assert.match(source, /node --test \.github\/workflows\/gate-prerequisites\.mjs/);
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
  return result.stdout.trim().split('\n').map(line => line.split('\0').filter(Boolean));
}

test('Given all repository lockfiles, when setup runs, then every manifest is fetched locked', t => {
  const calls = runSetup(t);
  for (const manifest of manifests) {
    assert.ok(calls.some(args => args[0] === 'cargo' && args.includes('fetch') &&
      args.includes('--locked') && args.includes('--manifest-path') &&
      args.some(arg => arg.replace(/^\.\//, '') === manifest)),
    `setup must fetch ${manifest} with --locked`);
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
test('Given a failed cargo fetch, when setup runs, then it stops at that manifest', t => {
  const root = sandbox(t);
  const script = join(root, 'setup.sh');
  const at = setupSource.indexOf('for lock in');
  assert.ok(at > 0);
  writeFileSync(script, `set -euo pipefail\n${setupSource.slice(at)}`);
  writeFileSync(join(root, 'bin/git'), '#!/bin/bash\nprintf "%s\\n" Cargo.lock python/pyo3/Cargo.lock\n', { mode: 0o755 });
  writeFileSync(join(root, 'bin/cargo'), '#!/bin/bash\nprintf "%s\\n" "$*"\nexit 42\n', { mode: 0o755 });
  symlinkSync('/bin/dirname', join(root, 'bin/dirname'));
  const result = spawnSync('/bin/bash', [script], {
    env: { PATH: join(root, 'bin') }, encoding: 'utf8', timeout: 5000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 42, result.stdout + result.stderr);
  assert.match(result.stdout, /fetch --locked --manifest-path \.?\/?Cargo\.toml/);
  assert.doesNotMatch(result.stdout, /python\/pyo3/);
});

const ciWorkflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
const setupWithoutComments = setupSource.split('\n').filter(line => !line.trimStart().startsWith('#')).join('\n');

test('Given CI, when pushes or pull requests run, then the gate job keeps its triggers and name', t => {
  const result = checkWorkflow(t, ciWorkflow);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(ciWorkflow, /^name: gate$/m);
  assert.match(ciWorkflow, /^on:\n {2}push:\n {4}branches: \[main, 'dev-\*', 'release\/\*\*'\]\n {4}tags: \['\*\*'\]\n {2}pull_request:\nconcurrency:\n {2}group: gate-\$\{\{ github\.ref \}\}\n {2}cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}\n/m);
  assert.match(ciWorkflow, /^permissions:\n  contents: read$/m);
  assert.match(ciWorkflow, /^  gate:\n    runs-on: ubuntu-24\.04$/m);
});

test('Given the gate job, when the image is checked, then it uses the gate image by its sha256 digest', () => {
  assert.match(ciWorkflow, /^    container:\n {6}image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}$/m);
  assert.match(ciWorkflow, /^ {6}image: ghcr\.io\/ricemath\/ricemath-gate@sha256:5557d1f9c22cd1d53578b69a0788a82005e1a154366be87cf82aa0eedaad706c$/m);
  assert.doesNotMatch(ciWorkflow, /ricemath-gate:(?!.*@sha256)/);
});

test('Given the gate job checkout, when it runs, then fetch-depth is 0', () => {
  assert.match(ciWorkflow, /uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n {8}with:\n {10}fetch-depth: 0\n/);
});

test('Given the gate job, when git runs in the workspace, then the safe.directory line is there', () => {
  assert.match(ciWorkflow, /^ {6}- run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"$/m);
});

test('Given the gate job, when its steps are listed, then only setup, prerequisites and the gate run', () => {
  const commands = [...ciWorkflow.matchAll(/^      - run: (.*)$/gm)].map(match => match[1]);
  assert.deepEqual(commands, [
    'git config --global --add safe.directory "$GITHUB_WORKSPACE"',
    'bash .github/workflows/gate-setup.sh',
    'node --test .github/workflows/gate-prerequisites.mjs',
    'nice -n 10 tools/gate.sh',
  ]);
  assert.doesNotMatch(ciWorkflow, /rustup|setup-node|setup-go|dtolnay|apt-get|pip install/);
});

test('Given gate-setup.sh, when its commands are read, then it installs no tool', () => {
  assert.doesNotMatch(setupWithoutComments, /\b(sudo|apt-get|apt|pip|pip3|npm|go|rustup|python3|install|snap|brew|dotnet)\b/);
  assert.match(setupWithoutComments, /cargo fetch --locked --manifest-path/);
});
