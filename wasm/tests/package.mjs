// Given the npm pack tarball of wasm/js/, when it is installed offline into a temporary folder,
// then load() with no argument and load(bytes) both give the recorded fixture bits.
// Run: node --test wasm/tests/package.mjs [fixture_results.tsv]
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { delimiter, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import test from 'node:test';

const root = fileURLToPath(new URL('../..', import.meta.url));
const jsDir = join(root, 'wasm', 'js');
const pkg = JSON.parse(readFileSync(join(jsDir, 'package.json'), 'utf8'));
const env = { ...process.env, PATH: `${join(homedir(), '.cargo', 'bin')}${delimiter}${process.env.PATH ?? ''}` };
const run = (cmd, args, cwd) => execFileSync(cmd, args, { cwd, env, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });
const rootCargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
const rootCargoField = key => (new RegExp(`^${key} = "([^"]+)"`, 'm')).exec(rootCargo)?.[1];
const cargoRepository = rootCargoField('repository');
const cargoVersion = rootCargoField('version');
const OLD_NAME = 'ricemath-materials-optical-rust';

test('npm package metadata: repository, homepage, bugs and version match the root Cargo.toml', () => {
  assert.ok(cargoRepository, 'root Cargo.toml has no repository field');
  assert.equal(pkg.repository?.url, `git+${cargoRepository}.git`, 'package.json field "repository.url" must be "git+" + Cargo.toml repository + ".git"');
  assert.equal(pkg.repository?.directory, 'wasm/js', 'package.json field "repository.directory" must be "wasm/js"');
  assert.ok(String(pkg.homepage ?? '').startsWith(cargoRepository), 'package.json field "homepage" must start with the Cargo.toml repository');
  assert.ok(String(pkg.bugs?.url ?? '').startsWith(cargoRepository), 'package.json field "bugs.url" must start with the Cargo.toml repository');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'package.json field "keywords" must be a non-empty list');
  assert.equal(pkg.version, cargoVersion, 'package.json field "version" must equal the Cargo.toml version');
});

const bitsOf = value => {
  const bytes = Buffer.alloc(8);
  bytes.writeDoubleLE(value);
  return bytes.readBigUInt64LE().toString(16).padStart(16, '0');
};
const valueOf = hex => {
  const bytes = Buffer.alloc(8);
  bytes.writeBigUInt64LE(BigInt(`0x${hex}`));
  return bytes.readDoubleLE();
};

/** The first successful f64 photon_energy_ev row of the recorded fixture results. */
function fixtureRow(functionNames) {
  let path = process.argv[2] && process.argv[2].endsWith('.tsv') ? process.argv[2] : join(root, 'target', 'wasm', 'fixture_results.tsv');
  if (!existsSync(path)) {
    path = join(mkdtempSync(join(tmpdir(), 'matopt-fixture-')), 'fixture_results.tsv');
    writeFileSync(path, run('cargo', ['run', '--locked', '--quiet', '-p', 'ricemath-materials-optical-wasm', '--example', 'fixture_results'], root));
  }
  const number = String(functionNames.indexOf('photon_energy_ev'));
  for (const line of readFileSync(path, 'utf8').trimEnd().split('\n')) {
    const [tag, type, n, , argBits, resultBits, status] = line.split('\t');
    if (tag === 'R' && type === 'f64' && n === number && status === '0' && argBits !== '-') {
      return { arg: valueOf(argBits.split(',')[0]), bits: resultBits.split(',')[0] };
    }
  }
  throw new Error(`no f64 photon_energy_ev row with status 0 in ${path}`);
}

test('npm package: pack, install offline, load() with no argument and load(bytes)', { timeout: 60_000 }, async () => {
  run('bash', [join(root, 'wasm', 'build-npm.sh')], root);
  for (const file of ['materials-optical.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(join(jsDir, file)), `build-npm.sh did not write wasm/js/${file}`);
  }
  const ignored = run('git', ['check-ignore', 'wasm/js/materials-optical.wasm', 'wasm/js/LICENSE-MIT', 'wasm/js/LICENSE-APACHE', 'wasm/js/NOTICE'], root);
  assert.equal(ignored.trim().split('\n').length, 4, 'the copied files must be git-ignored');

  const tmp = mkdtempSync(join(tmpdir(), 'matopt-npm-'));
  try {
    const [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', tmp], jsDir));
    const listed = packed.files.map(f => f.path).sort();
    assert.ok(listed.includes('materials-optical.wasm'), 'tarball must hold the .wasm file');
    const allowed = new Set([...pkg.files, 'package.json']);
    for (const file of listed) assert.ok(allowed.has(file), `tarball holds ${file}, outside the "files" list`);
    assert.deepEqual(listed, [...allowed].sort(), 'tarball must hold every file of the "files" list');

    const app = join(tmp, 'app');
    mkdirSync(app);
    writeFileSync(join(app, 'package.json'), '{"name":"matopt-npm-check","private":true,"type":"module"}\n');
    run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(tmp, packed.filename)], app);
    const installed = join(app, 'node_modules', '@ricemath', 'materials-optical');
    for (const file of listed) {
      const text = readFileSync(join(installed, file));
      assert.ok(!text.includes(OLD_NAME), `tarball file ${file} names the old repository ${OLD_NAME}`);
    }
    const api = await import(pathToFileURL(join(installed, 'materials-optical.js')).href);

    const m = await api.load();
    assert.equal(m.version, (/^version = "([^"]+)"/m).exec(readFileSync(join(root, 'Cargo.toml'), 'utf8'))?.[1]);
    const row = fixtureRow(m.functionNames);
    assert.equal(bitsOf(m.f64.photonEnergyEv(row.arg)), row.bits, 'load() result differs from the fixture');

    const fromBytes = await api.load(readFileSync(join(installed, 'materials-optical.wasm')));
    assert.equal(bitsOf(fromBytes.f64.photonEnergyEv(row.arg)), row.bits, 'load(bytes) result differs from the fixture');
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});
