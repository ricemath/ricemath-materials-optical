step "WebAssembly: number-form catalogue examples and boundaries"
node --test wasm/tests/number-forms.mjs
tsc --strict --noEmit --target es2022 --module nodenext --moduleResolution nodenext wasm/tests/number-forms-types.ts
