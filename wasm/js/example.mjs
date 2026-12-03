// Example of docs/wasm.md: node wasm/js/example.mjs <path of the .wasm file>
import { readFile } from 'node:fs/promises';
import { load, MaterialsOpticalError } from './materials-optical.js';

const m = await load(await readFile(process.argv[2]));
const show = (label, value) => console.log(`${label}: ${JSON.stringify(value)}`);

show('version', m.version);
show('photonEnergyEv(0.55)', m.f64.photonEnergyEv(0.55));
show('conrady(0.55, 1.5, 0.004, 0.0001)', m.f64.conrady(0.55, 1.5, 0.004, 0.0001));
show('nkFromPermittivity(2.25, 0.1)', m.f64.nkFromPermittivity(2.25, 0.1));
show('drude(2, 1, 9, 0.1)', m.f64.drude(2, 1, 9, 0.1));
show('f32 photonEnergyEv(0.55)', m.f32.photonEnergyEv(0.55));
try {
  m.f64.photonEnergyEv(-1);
} catch (e) {
  if (!(e instanceof MaterialsOpticalError)) throw e;
  console.log(`error: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
