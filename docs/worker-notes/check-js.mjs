import { readFile } from 'node:fs/promises';
import { load, MaterialsOpticalError } from '../../wasm/js/materials-optical.js';

const m = await load(await readFile('target/wasm32-unknown-unknown/release/ricemath_materials_optical_wasm.wasm'));
console.log(m.version, m.f64.photonEnergyEv(0.5), m.f64.nkFromPermittivity(4, 0), m.f64.cauchyDerivatives(0.5, 1.5, [0.01, 2]));
for (const f of [() => m.f64.call('nope', []), () => m.f64.wavelengthUm(-1)]) {
  try { f(); } catch (e) { console.log(e instanceof MaterialsOpticalError, e.status, e.code, e.input); }
}
