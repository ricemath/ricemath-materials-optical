# @ricemath/materials-optical

JavaScript wrapper (ES module, Node 22 and browsers) of the optical materials WebAssembly module.
The package holds the `.wasm` file; the wrapper computes nothing, every number comes from the module.

```sh
npm install @ricemath/materials-optical
```

```js
import { load, MaterialsOpticalError } from '@ricemath/materials-optical';

const m = await load(); // loads the materials-optical.wasm file of the package
console.log(m.version);
try {
  console.log(m.f64.photonEnergyEv(0.55));
} catch (error) {
  if (error instanceof MaterialsOpticalError) console.error(error.code, error.reason);
}
```

`load(bytes)` still takes an `ArrayBuffer`, a typed array or a `WebAssembly.Module`.
The full API is in [docs/wasm.md](https://github.com/ricemath/ricemath-materials-optical-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
