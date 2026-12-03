// Given native result rows, the wrapper call path must preserve every ABI bit and error field.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, MaterialsOpticalError } from '../js/materials-optical.js';

const module = await WebAssembly.compile(await readFile(process.argv[3] ?? 'target/wasm/ricemath_materials_optical_wasm.wasm'));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module must have no imports');
const m = await load(module);
const ex = m.exports;
const u32 = name => ex[`rm_materialsoptical_wasm_${name}`]();
const decode = hex => {
  assert.match(hex, /^[0-9a-f]{16}$/);
  const bytes = Buffer.alloc(8);
  bytes.writeBigUInt64LE(BigInt(`0x${hex}`));
  return bytes.readDoubleLE();
};
const encode = value => {
  const bytes = Buffer.alloc(8);
  bytes.writeDoubleLE(value);
  return bytes.readBigUInt64LE().toString(16).padStart(16, '0');
};
const decoder = new TextDecoder();
let count = 0;
let differences = 0;
const seen = new Set();
const cases = new Set();
const difference = message => {
  if (differences < 20) console.error(message);
  differences += 1;
};
const lines = (await readFile(process.argv[2] ?? 'target/wasm/fixture_results.tsv', 'utf8')).trimEnd().split('\n');
const end = lines.pop();
assert.match(end, /^END [0-9]+$/);
for (const line of lines) {
  const [tag, type, number, id, argBits, resultBits, statusText, field, ...extra] = line.split('\t');
  assert.equal(tag, 'R');
  assert.equal(extra.length, 0);
  assert.ok(type === 'f64' || type === 'f32');
  assert.match(number, /^(0|[1-9][0-9]*)$/);
  assert.ok(Number(number) < m.functionNames.length);
  assert.match(id, /^[1-9][0-9]*$/);
  assert.ok(!cases.has(id), `duplicate case ${id}`);
  cases.add(id);
  seen.add(Number(number));
  const args = argBits === '-' ? [] : argBits.split(',').map(decode);
  const name = m.functionNames[Number(number)];
  let wrapperArgs = args;
  if (name === 'parse_formula' || name === 'find') wrapperArgs = [decoder.decode(Uint8Array.from(args))];
  if (name === 'parse_tabulated') wrapperArgs = [args[0], decoder.decode(Uint8Array.from(args.slice(1)))];
  let status = 0;
  let input = '-';
  try {
    m[type].call(name, wrapperArgs);
  } catch (error) {
    if (!(error instanceof MaterialsOpticalError)) throw error;
    status = error.status;
    input = error.input || '-';
  }
  // Read raw slots after call so NaNs and metadata are compared by bits, before object decoding.
  const ptr = u32('result_ptr');
  const length = u32('result_len');
  const view = new DataView(ex.memory.buffer);
  const actual = Array.from({ length }, (_, i) => view.getBigUint64(ptr + i * 8, true).toString(16).padStart(16, '0')).join(',') || '-';
  if (status !== Number(statusText) || input !== field || actual !== resultBits) {
    difference(`${type} ${name} case ${id}: status ${status}/${statusText}, field ${input}/${field}, bits ${actual}/${resultBits}`);
  }
  count += 1;
}
if (count !== Number(end.slice(4))) difference(`END count differs: ${count}/${end}`);
for (let i = 0; i < m.functionNames.length; i += 1) {
  if (!seen.has(i)) difference(`no row for function ${i} (${m.functionNames[i]})`);
}
for (const type of ['f64', 'f32']) {
  for (const [member, name, args] of [
    ['photonEnergyEv', 'photon_energy_ev', [0.5]],
    ['cauchyDerivatives', 'cauchy_derivatives', [0.7, 1.5, [0.01, -2]]],
    ['nkFromPermittivity', 'nk_from_permittivity', [2, 0.1]],
  ]) {
    const bits = value => typeof value === 'number' ? encode(value) : Object.fromEntries(Object.entries(value).map(([key, v]) => [key, encode(v)]));
    assert.deepEqual(bits(m[type][member](...args)), bits(m[type].call(name, args)));
  }
}
if (differences) {
  console.error(`wasm replay: ${differences} differences in ${count} rows`);
  process.exitCode = 1;
} else {
  console.log(`wasm replay: ${count} fixture rows with equal bits`);
}
