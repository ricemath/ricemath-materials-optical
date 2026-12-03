# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` builds a WebAssembly module with a plain C ABI: no import, no
wasm-bindgen. It has no formula of its own. It calls the Rust core, and it uses the error codes and
the detail record of the C library `capi/`. The crate is not published.

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Module, call exports, calls of 19 functions (function numbers 0 to 18), this document | done |
| 2 | The other calls (function numbers 19 to 45) | open |
| 3 | JavaScript wrapper | open |
| 4 | Gate step: types check and fixture replay | open |
| 5 | Final document and example | open |

A call with a function number of part 2 gives status 100 until part 2 is done.

## Module ABI

All lists are `f64` values in the linear memory of the module. The `f32` call rounds each float
argument to `f32` and gives the result in `f64` slots. An integer wider than 53 bits travels as its
bit pattern in an `f64` slot (`f64::from_bits`); the wrapper gives a `BigInt` for it.

### Exports

| Export | Meaning |
| --- | --- |
| `rm_materialsoptical_wasm_args(count) -> u32` | Make room for `count` argument values, return their address (0 above 16777216 values). |
| `rm_materialsoptical_wasm_call(function) -> i32` | Call function number `function` in `f64`. Return the status. |
| `rm_materialsoptical_wasm_call_f32(function) -> i32` | The same, with float arguments rounded to `f32`. |
| `rm_materialsoptical_wasm_result_ptr() -> u32` | Address of the result list. |
| `rm_materialsoptical_wasm_result_len() -> u32` | Number of result values. |
| `rm_materialsoptical_wasm_error_ptr() -> u32` | Address of the detail record of the last call. |
| `rm_materialsoptical_wasm_function_count() -> u32` | Number of function numbers (46). |
| `rm_materialsoptical_wasm_function_name(function) -> u32` | Address of the nul-terminated name, 0 if unknown. |
| `rm_materialsoptical_wasm_status_name(status) -> u32` | Address of the nul-terminated status name. |
| `rm_materialsoptical_wasm_version() -> u32` | Address of the nul-terminated version text. |

### Call order

1. Call `args(count)`, and write the `count` argument values at the returned address.
2. Call `call` or `call_f32` with the function number.
3. Read the status. At status 0, read `result_len` values at `result_ptr`. At another status the
   result list is empty and `error_ptr` gives the detail record.

The addresses are valid until the next call of `args`, `call` or `call_f32`. Writing to the memory
can move it: read `memory.buffer` again after each call.

### Record layout

The detail record is `RmMaterialsopticalErrorDetail` of the C library (`docs/c-api.md`): `code`
(`i32`), `set` (`u32`), `expected`, `found`, `index` (`u64`), `expected_value`, `found_value`
(`f64`), `field` (32 bytes), `reason` (128 bytes). For status 100 only `code` and `reason` are set.

### Status codes

| Status | Name | Meaning |
| --- | --- | --- |
| 0 | `ok` | The call gave a result. |
| 1, 2, 5 and the codes with a position in the upper bits | `invalid_input`, `no_value`, `unknown_error` | The code of the core error, as in the C library. |
| 100 | `bad_call` | Wrong argument count, unknown function number, or a list above 16777216 values. |

### Function numbers

The number is the order of the export lines of `capi/src/lib.rs`. A "terms list" is the rest of the
argument list as rows of two values; a text is one byte per value.

| No | Function | Arguments | Result |
| --- | --- | --- | --- |
| 0 | `brendel_bormann` | omega, omega_p, f0, gamma0, then rows of four oscillator values | re, im |
| 1 | `cauchy` | lambda, a, terms list | n |
| 2 | `conrady` | lambda, a, b, c | n |
| 3 | `herzberger` | lambda, six coefficients | n |
| 4 | `cauchy_derivatives` | lambda, a, terms list | n, dn, d2n |
| 5 | `conrady_derivatives` | lambda, a, b, c | n, dn, d2n |
| 6 | `herzberger_derivatives` | lambda, six coefficients | n, dn, d2n |
| 7 | `group_index` | lambda, n, dn_dlambda | group index |
| 8 | `group_velocity_dispersion` | lambda, d2n_dlambda2 | value |
| 9 | `dispersion_parameter` | lambda, d2n_dlambda2 | value |
| 10 | `abbe_number` | n_d, n_f, n_c | value |
| 11 | `gas` | lambda, a, terms list `[b, c]` | n |
| 12 | `retro` | lambda, four coefficients | n |
| 13 | `exotic` | lambda, six coefficients | n |
| 14 | `gas_derivatives` | lambda, a, terms list | n, dn, d2n |
| 15 | `retro_derivatives` | lambda, four coefficients | n, dn, d2n |
| 16 | `exotic_derivatives` | lambda, six coefficients | n, dn, d2n |
| 17 | `parse_formula` | text bytes | formula, range (2), coefficients (17), count, reference bytes |
| 18 | `parse_tabulated` | row capacity, then text bytes | count, then count rows of three values |
| 19 to 45 | the other functions of the C library | part 2 | status 100 |
