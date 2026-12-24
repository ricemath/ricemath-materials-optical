//! WebAssembly module with a plain C ABI for optical material models (no import, no wasm-bindgen).
//!
//! The host writes an argument list of `f64` values, calls one numbered export and reads a result
//! list of `f64` values. The module has no formula of its own: it calls the Rust core.
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_materials_optical::{self as optical, Error, Float};
use ricemath_materials_optical_capi as capi;

mod uncertain;
pub use uncertain::call_u;

/// Status of a call with a wrong argument count, an unknown function number or a list that is too long.
pub const RM_MATERIALSOPTICAL_WASM_BAD_CALL: i32 = 100;
/// Largest number of values in the argument list.
const MAX_VALUES: usize = 16_777_216;

/// Function names; the index is the function number, in the order of the export lines of the C library.
pub const FUNCTION_NAMES: [&CStr; 46] = [
    c"brendel_bormann",
    c"cauchy",
    c"conrady",
    c"herzberger",
    c"cauchy_derivatives",
    c"conrady_derivatives",
    c"herzberger_derivatives",
    c"group_index",
    c"group_velocity_dispersion",
    c"dispersion_parameter",
    c"abbe_number",
    c"gas",
    c"retro",
    c"exotic",
    c"gas_derivatives",
    c"retro_derivatives",
    c"exotic_derivatives",
    c"parse_formula",
    c"parse_tabulated",
    c"nk_from_permittivity",
    c"permittivity_from_nk",
    c"absorption_coefficient",
    c"photon_energy_ev",
    c"wavelength_um",
    c"extinction_coefficient",
    c"wavenumber_per_cm",
    c"wavelength_from_wavenumber_um",
    c"frequency_thz",
    c"wavelength_from_frequency_um",
    c"drude",
    c"tauc_lorentz",
    c"lorentz",
    c"drude_lorentz",
    c"polynomial",
    c"polynomial_derivatives",
    c"sellmeier",
    c"sellmeier2",
    c"sellmeier_derivatives",
    c"formula4",
    c"formula4_derivatives",
    c"evaluate",
    c"material",
    c"find",
    c"refractive_index",
    c"interpolate_nk",
    c"kk_eps1",
];

/// Why a call gave no result.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The call is wrong: argument count, function number or list length (status 100).
    BadCall(&'static str),
    /// The core refused the values (status is the C code of the core error).
    Core(capi::Fault),
}

fn bad<R>(reason: &'static str) -> Result<R, Fault> {
    Err(Fault::BadCall(reason))
}

/// Map a core error to a fault; `names` are the C parameter names in C order.
fn core<R>(result: Result<R, Error>, names: &[&str]) -> Result<R, Fault> {
    result.map_err(|e| {
        let aliases: Vec<[&str; 1]> = names.iter().map(|n| [*n]).collect();
        let params: Vec<&[&str]> = aliases.iter().map(<[&str; 1]>::as_slice).collect();
        Fault::Core(capi::fault_of(&e, &params))
    })
}

fn one<T>(result: Result<T, Error>, names: &[&str]) -> Result<Vec<T>, Fault> {
    core(result.map(|v| vec![v]), names)
}

fn three<T>(result: Result<[T; 3], Error>, names: &[&str]) -> Result<Vec<T>, Fault> {
    core(result.map(Vec::from), names)
}

/// The first `N` values as floats, and the rest of the list.
fn head<T: Float, const N: usize>(args: &[f64]) -> Result<([T; N], &[f64]), Fault> {
    let Some((first, rest)) = args.split_at_checked(N) else {
        return bad("too few arguments");
    };
    let mut out = [T::from_f64(0.0); N];
    for (slot, value) in out.iter_mut().zip(first) {
        *slot = T::from_f64(*value);
    }
    Ok((out, rest))
}

/// Exactly `N` values.
fn fixed<T: Float, const N: usize>(args: &[f64]) -> Result<[T; N], Fault> {
    let (values, rest) = head::<T, N>(args)?;
    if rest.is_empty() {
        Ok(values)
    } else {
        bad("wrong argument count")
    }
}

/// The rest of the list as rows of `K` values.
fn rows<T: Float, const K: usize>(rest: &[f64]) -> Result<Vec<[T; K]>, Fault> {
    if !rest.chunks_exact(K).remainder().is_empty() {
        return bad("the list does not hold whole rows");
    }
    Ok(rest
        .chunks_exact(K)
        .filter_map(|c| head::<T, K>(c).ok().map(|(r, _)| r))
        .collect())
}

/// A non-negative integer below 2^25 that is held exactly by the value.
fn uint(value: f64) -> Option<u32> {
    let mut n = 0u32;
    for bit in (0..25).rev() {
        let trial = n | (1u32 << bit);
        if value >= f64::from(trial) {
            n = trial;
        }
    }
    f64::from(n).total_cmp(&value).is_eq().then_some(n)
}

/// A text from values that are bytes.
fn text(args: &[f64], names: &[&str]) -> Result<String, Fault> {
    let bytes: Option<Vec<u8>> = args
        .iter()
        .map(|v| uint(*v).and_then(|n| u8::try_from(n).ok()))
        .collect();
    let Some(bytes) = bytes else {
        return bad("a text value is not a byte");
    };
    let invalid = Error::InvalidInput {
        name: if names.first() == Some(&"name") {
            "name"
        } else {
            "text"
        },
        reason: "must be valid UTF-8",
    };
    String::from_utf8(bytes).or_else(|_| core(Err(invalid), names))
}

fn float_of(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

fn compute<T: Float>(function: u32, args: &[f64]) -> Result<Vec<T>, Fault> {
    let l = ["lambda"];
    match function {
        0 => {
            let ([w, p, f, g], rest) = head::<T, 4>(args)?;
            let o = rows::<T, 4>(rest)?;
            let r = optical::brendel_bormann(w, p, f, g, &o).map(|z| vec![z.re, z.im]);
            core(
                r,
                &[
                    "omega",
                    "omega_p",
                    "f0",
                    "gamma0",
                    "oscillators",
                    "oscillators_len",
                    "out",
                ],
            )
        }
        1 | 4 | 11 | 14 => {
            let ([lambda, a], rest) = head::<T, 2>(args)?;
            let t = rows::<T, 2>(rest)?;
            let names = ["lambda", "a", "terms", "terms_len", "out"];
            match function {
                1 => one(optical::cauchy(lambda, a, &t), &names),
                4 => three(optical::cauchy::cauchy_derivatives(lambda, a, &t), &names),
                11 => one(optical::gas(lambda, a, &t), &names),
                _ => three(optical::forms::gas_derivatives(lambda, a, &t), &names),
            }
        }
        2 | 5 => {
            let [lambda, a, b, c] = fixed::<T, 4>(args)?;
            let names = ["lambda", "a", "b", "c", "out"];
            if function == 2 {
                one(optical::conrady(lambda, a, b, c), &names)
            } else {
                three(
                    optical::cauchy::conrady_derivatives(lambda, a, b, c),
                    &names,
                )
            }
        }
        3 | 6 | 13 | 16 => {
            let ([lambda], rest) = head::<T, 1>(args)?;
            let c = fixed::<T, 6>(rest)?;
            let names = [l[0], "c", "out"];
            match function {
                3 => one(optical::herzberger(lambda, &c), &names),
                6 => three(optical::cauchy::herzberger_derivatives(lambda, &c), &names),
                13 => one(optical::exotic(lambda, &c), &names),
                _ => three(optical::forms::exotic_derivatives(lambda, &c), &names),
            }
        }
        7 | 8 | 9 | 10 | 12 | 15 => short::<T>(function, args),
        17 => {
            let names = ["text", "text_len", "out"];
            let source = text(args, &names)?;
            let entry = core(optical::parse_formula::<T>(&source), &names)?;
            let mut out = vec![T::from_f64(f64::from(entry.formula))];
            out.extend(entry.range_um);
            out.extend(entry.coefficients);
            out.push(T::from_f64(float_of(entry.count)));
            out.extend(entry.references.bytes().map(|b| T::from_f64(f64::from(b))));
            Ok(out)
        }
        18 => tabulated::<T>(args),
        19..=45 => remaining::<T>(function, args),
        _ => bad("unknown function number"),
    }
}

fn pair<T: Float>(r: Result<optical::Complex<T>, Error>, names: &[&str]) -> Result<Vec<T>, Fault> {
    core(r.map(|z| vec![z.re, z.im]), names)
}
fn remaining<T: Float>(function: u32, args: &[f64]) -> Result<Vec<T>, Fault> {
    match function {
        19..=28 => optical_call::<T>(function, args),
        29 => {
            let [w, e, p, g] = fixed::<T, 4>(args)?;
            pair(
                optical::drude(w, e, p, g),
                &["omega", "eps_inf", "omega_p", "gamma"],
            )
        }
        30 => {
            let [e, i, a, b, c, g] = fixed::<T, 6>(args)?;
            pair(
                optical::oscillator::tauc_lorentz(e, i, a, b, c, g),
                &["energy", "eps_inf", "a", "e0", "c", "eg"],
            )
        }
        31 => {
            let ([w, e], rest) = head::<T, 2>(args)?;
            pair(
                optical::lorentz(w, e, &rows::<T, 3>(rest)?),
                &["omega", "eps_inf", "oscillators"],
            )
        }
        32 => {
            let ([w, p, f, g], rest) = head::<T, 4>(args)?;
            pair(
                optical::drude_lorentz(w, p, f, g, &rows::<T, 3>(rest)?),
                &["omega", "omega_p", "f0", "gamma0", "oscillators"],
            )
        }
        _ => model_call::<T>(function, args),
    }
}
fn model_call<T: Float>(function: u32, args: &[f64]) -> Result<Vec<T>, Fault> {
    use optical::{polynomial as p, sellmeier as s};
    match function {
        33..=37 => {
            let ([l, a], rest) = head::<T, 2>(args)?;
            let t = rows::<T, 2>(rest)?;
            let names = ["lambda", "a", "terms"];
            match function {
                33 => one(optical::polynomial(l, a, &t), &names),
                34 => three(p::polynomial_derivatives(l, a, &t), &names),
                35 => one(s::sellmeier(l, a, &t), &names),
                36 => one(optical::sellmeier2(l, a, &t), &names),
                _ => three(s::sellmeier_derivatives(l, a, &t), &names),
            }
        }
        38 | 39 => {
            let ([l], rest) = head::<T, 1>(args)?;
            let c = fixed::<T, 17>(rest)?;
            let names = ["lambda", "c"];
            if function == 38 {
                one(optical::formula4(l, &c), &names)
            } else {
                three(p::formula4_derivatives(l, &c), &names)
            }
        }
        40 => {
            let Some((&number, rest)) = args.split_first() else {
                return bad("too few arguments");
            };
            let Some(number) = uint(number).and_then(|n| u8::try_from(n).ok()) else {
                return bad("formula is not a byte");
            };
            let ([l], rest) = head::<T, 1>(rest)?;
            let c: Vec<T> = rest.iter().map(|v| T::from_f64(*v)).collect();
            one(
                optical::evaluate(number, &c, l),
                &["formula", "coefficients", "coefficients_len", "lambda"],
            )
        }
        43 => {
            let [index, lambda] = fixed::<f64, 2>(args)?;
            let Some(index) = uint(index).and_then(|n| usize::try_from(n).ok()) else {
                return bad("index is not an integer");
            };
            let names = ["material", "lambda_um"];
            let m = core(
                optical::material(index).ok_or(Error::InvalidInput {
                    name: "material",
                    reason: "unknown material index",
                }),
                &names,
            )?;
            one(optical::refractive_index(m, T::from_f64(lambda)), &names)
        }
        44 => {
            let ([l], rest) = head::<T, 1>(args)?;
            pair(
                optical::interpolate_nk(l, &rows::<T, 3>(rest)?),
                &["lambda", "table"],
            )
        }
        45 => {
            let ([e, i], rest) = head::<T, 2>(args)?;
            one(
                optical::tabulated::kk_eps1(e, i, &rows::<T, 2>(rest)?),
                &["energy", "eps_inf", "table"],
            )
        }
        _ => bad("unknown function number"),
    }
}
fn optical_call<T: Float>(function: u32, args: &[f64]) -> Result<Vec<T>, Fault> {
    use optical::optical as o;
    match function {
        19..=21 | 24 => {
            let [x, y] = fixed::<T, 2>(args)?;
            match function {
                19 => pair(
                    o::nk_from_permittivity(optical::Complex::new(x, y)),
                    &["eps"],
                ),
                20 => pair(o::permittivity_from_nk(x, y), &["n", "k"]),
                21 => one(o::absorption_coefficient(x, y), &["k", "lambda"]),
                _ => one(o::extinction_coefficient(x, y), &["alpha", "lambda"]),
            }
        }
        _ => {
            let [x] = fixed::<T, 1>(args)?;
            let (r, name) = match function {
                22 => (o::photon_energy_ev(x), "lambda_um"),
                23 => (o::wavelength_um(x), "energy_ev"),
                25 => (o::wavenumber_per_cm(x), "lambda_um"),
                26 => (o::wavelength_from_wavenumber_um(x), "wavenumber_per_cm"),
                27 => (o::frequency_thz(x), "lambda_um"),
                _ => (o::wavelength_from_frequency_um(x), "frequency_thz"),
            };
            one(r, &[name])
        }
    }
}
fn lookup(function: u32, args: &[f64]) -> Result<Vec<f64>, Fault> {
    let m = if function == 41 {
        let [index] = fixed::<f64, 1>(args)?;
        let Some(index) = uint(index).and_then(|n| usize::try_from(n).ok()) else {
            return bad("index is not an integer");
        };
        optical::material(index)
    } else {
        optical::find(&text(args, &["name", "name_len"])?)
    };
    let Some(m) = m else {
        return Ok(vec![0.0]);
    };
    let mut out = vec![1.0, f64::from(m.formula)];
    out.extend(m.range_um);
    out.push(float_of(m.coefficients.len()));
    out.extend(m.coefficients);
    out.push(float_of(m.name.len()));
    out.extend(m.name.bytes().map(f64::from));
    out.extend(m.references.bytes().map(f64::from));
    Ok(out)
}
/// `parse_tabulated`: the row capacity, then the text bytes; the result is the count and the rows.
fn tabulated<T: Float>(args: &[f64]) -> Result<Vec<T>, Fault> {
    let names = ["text", "text_len", "out", "out_len", "written"];
    let Some((&first, rest)) = args.split_first() else {
        return bad("too few arguments");
    };
    let capacity = uint(first).map(usize::try_from).and_then(Result::ok);
    let Some(capacity) = capacity.filter(|c| *c <= MAX_VALUES / 3) else {
        return bad("the row capacity is not valid");
    };
    let source = text(rest, &names)?;
    let mut table = vec![[T::from_f64(0.0); 3]; capacity];
    let n = core(optical::parse_tabulated(&source, &mut table), &names)?;
    let mut out = vec![T::from_f64(float_of(n))];
    out.extend(table.iter().take(n).flatten());
    Ok(out)
}

/// The calls with a fixed argument count (derived quantities and the retro form).
fn short<T: Float>(function: u32, args: &[f64]) -> Result<Vec<T>, Fault> {
    match function {
        7 | 10 => {
            let [x, y, z] = fixed::<T, 3>(args)?;
            if function == 7 {
                one(
                    optical::group_index(x, y, z),
                    &["lambda", "n", "dn_dlambda", "out"],
                )
            } else {
                one(optical::abbe_number(x, y, z), &["n_d", "n_f", "n_c", "out"])
            }
        }
        8 | 9 => {
            let [lambda, d2n] = fixed::<T, 2>(args)?;
            let names = ["lambda", "d2n_dlambda2", "out"];
            if function == 8 {
                one(optical::group_velocity_dispersion(lambda, d2n), &names)
            } else {
                one(optical::dispersion_parameter(lambda, d2n), &names)
            }
        }
        _ => {
            let ([lambda], rest) = head::<T, 1>(args)?;
            let c = fixed::<T, 4>(rest)?;
            let names = ["lambda", "c", "out"];
            if function == 12 {
                one(optical::retro(lambda, &c), &names)
            } else {
                three(optical::forms::retro_derivatives(lambda, &c), &names)
            }
        }
    }
}

/// Call a function by number with an argument list, and append its results to `out`.
///
/// # Errors
/// `Fault::BadCall` for a wrong count, an unknown number or a list above 16777216 values;
/// `Fault::Core` when the core gives an error.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if args.len() > MAX_VALUES {
        return bad("the list is too long");
    }
    if matches!(function, 41 | 42) {
        out.extend(lookup(function, args)?);
        return Ok(());
    }
    let values = compute::<T>(function, args)?;
    out.extend(values.iter().map(|v| v.to_f64()));
    Ok(())
}

#[derive(Default)]
struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: capi::RmMaterialsopticalErrorDetail,
}

std::thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

fn detail_of(fault: &Fault) -> capi::RmMaterialsopticalErrorDetail {
    match fault {
        Fault::Core(f) => f.detail(),
        Fault::BadCall(reason) => {
            let mut d = capi::RmMaterialsopticalErrorDetail {
                code: RM_MATERIALSOPTICAL_WASM_BAD_CALL,
                ..Default::default()
            };
            for (slot, b) in d.reason.iter_mut().zip(reason.bytes().take(127)) {
                *slot = c_char::from_ne_bytes([b]);
            }
            d
        }
    }
}

fn invoke<T: Float>(function: u32) -> i32 {
    invoke_with(function, call::<T>)
}

/// A call by number: the argument list, and the list that receives the results.
type Runner = fn(u32, &[f64], &mut Vec<f64>) -> Result<(), Fault>;

fn invoke_with(function: u32, run: Runner) -> i32 {
    STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let state = &mut *guard;
        state.result.clear();
        match run(function, &state.args, &mut state.result) {
            Ok(()) => {
                state.detail = capi::RmMaterialsopticalErrorDetail::default();
                0
            }
            Err(fault) => {
                state.result.clear();
                state.detail = detail_of(&fault);
                state.detail.code
            }
        }
    })
}

/// An address in the linear memory; zero if it does not fit.
fn address<P>(pointer: *const P) -> u32 {
    u32::try_from(pointer as usize).unwrap_or(0)
}

/// Make room for `count` argument values and return their address (0 above 16777216 values).
#[unsafe(no_mangle)]
pub extern "C" fn rm_materialsoptical_wasm_args(count: u32) -> u32 {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        state.args.clear();
        let n = usize::try_from(count).unwrap_or(usize::MAX);
        if n > MAX_VALUES {
            return 0;
        }
        state.args.resize(n, 0.0);
        address(state.args.as_ptr())
    })
}

/// Call a function in `f64`; the status is 0, a C code of a core error, or 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_materialsoptical_wasm_call(function: u32) -> i32 {
    invoke::<f64>(function)
}

/// Call a function with each float argument rounded to `f32`; the status is as in the `f64` call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_materialsoptical_wasm_call_f32(function: u32) -> i32 {
    invoke::<f32>(function)
}

/// Measured call in `f64`: arguments are the nominal values, then the standard deviations.
/// The result list holds `value, std_dev, note, gradient...` for each output.
#[unsafe(no_mangle)]
pub extern "C" fn rm_materialsoptical_wasm_call_u(function: u32) -> i32 {
    invoke_with(function, call_u::<f64>)
}

/// Measured call with each float argument rounded to `f32`; the status is as in the `f64` call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_materialsoptical_wasm_call_f32_u(function: u32) -> i32 {
    invoke_with(function, call_u::<f32>)
}

/// Address of the result list of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_materialsoptical_wasm_result_ptr() -> u32 {
    STATE.with(|cell| address(cell.borrow().result.as_ptr()))
}

/// Number of values in the result list of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_materialsoptical_wasm_result_len() -> u32 {
    STATE.with(|cell| u32::try_from(cell.borrow().result.len()).unwrap_or(0))
}

/// Address of the detail record (`RmMaterialsopticalErrorDetail` of the C library) of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_materialsoptical_wasm_error_ptr() -> u32 {
    STATE.with(|cell| address(&raw const cell.borrow().detail))
}

/// Number of function numbers.
#[unsafe(no_mangle)]
pub extern "C" fn rm_materialsoptical_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}

/// Address of the nul-terminated name of a function (0 for an unknown number).
#[unsafe(no_mangle)]
pub extern "C" fn rm_materialsoptical_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|i| FUNCTION_NAMES.get(i))
        .map_or(0, |name| address(name.as_ptr()))
}

/// Address of the nul-terminated name of a status (`bad_call` for 100).
#[unsafe(no_mangle)]
pub extern "C" fn rm_materialsoptical_wasm_status_name(status: i32) -> u32 {
    if status == RM_MATERIALSOPTICAL_WASM_BAD_CALL {
        address(c"bad_call".as_ptr())
    } else {
        address(capi::rm_materialsoptical_error_kind_name(status))
    }
}

/// Address of the nul-terminated version text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_materialsoptical_wasm_version() -> u32 {
    address(capi::rm_materialsoptical_version())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set_args(values: &[f64]) {
        STATE.with(|c| c.borrow_mut().args = values.to_vec());
    }
    fn result() -> Vec<u64> {
        STATE.with(|c| c.borrow().result.iter().map(|v| v.to_bits()).collect())
    }
    fn detail() -> capi::RmMaterialsopticalErrorDetail {
        STATE.with(|c| c.borrow().detail)
    }
    fn field(d: &capi::RmMaterialsopticalErrorDetail) -> String {
        d.field
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| char::from(c.to_ne_bytes()[0]))
            .collect()
    }
    fn bits<T: Float>(v: &[T]) -> Vec<u64> {
        v.iter().map(|x| x.to_f64().to_bits()).collect()
    }
    fn text_args(prefix: &[f64], s: &str) -> Vec<f64> {
        prefix
            .iter()
            .copied()
            .chain(s.bytes().map(f64::from))
            .collect()
    }
    fn bad_values(core: Result<impl Sized, Error>) -> Error {
        core.err().unwrap_or(Error::NoValue {
            reason: "the call gave a value",
        })
    }

    /// One valid argument list per function number of this part.
    fn cases() -> Vec<Vec<f64>> {
        let c6 = [1.2, 0.01, 0.002, 0.0003, 0.00004, 0.000_005];
        let mut v = vec![vec![1.5, 9.0, 0.5, 0.1, 0.3, 0.2, 2.0, 0.5]];
        v.push(vec![0.55, 1.5, 0.004, 2.0]);
        v.push(vec![0.55, 1.5, 0.004, 0.0003]);
        v.push([&[0.55][..], &c6].concat());
        v.push(vec![0.55, 1.5, 0.004, 2.0]);
        v.push(vec![0.55, 1.5, 0.004, 0.0003]);
        v.push([&[0.55][..], &c6].concat());
        v.extend([
            vec![0.55, 1.5, -0.02],
            vec![0.55, 0.01],
            vec![0.55, 0.01],
            vec![1.52, 1.53, 1.51],
        ]);
        v.push(vec![0.55, 0.0001, 0.003, 0.2]);
        v.push(vec![0.55, 0.1, 0.1, 0.01, 0.01]);
        v.push([&[0.55][..], &c6].concat());
        v.push(vec![0.55, 0.0001, 0.003, 0.2]);
        v.push(vec![0.55, 0.1, 0.1, 0.01, 0.01]);
        v.push([&[0.55][..], &c6].concat());
        v
    }

    fn expected<T: Float>(n: u32, a: &[f64]) -> Option<Vec<T>> {
        let x = |i: usize| T::from_f64(a.get(i).copied().unwrap_or(0.0));
        let c6 = [x(1), x(2), x(3), x(4), x(5), x(6)];
        let t = [[x(2), x(3)]];
        let (l, p, q) = (x(0), x(1), x(2));
        Some(match n {
            0 => {
                let z =
                    optical::brendel_bormann(l, p, q, x(3), &[[x(4), x(5), x(6), x(7)]]).ok()?;
                vec![z.re, z.im]
            }
            1 => vec![optical::cauchy(l, p, &t).ok()?],
            2 => vec![optical::conrady(l, p, q, x(3)).ok()?],
            3 => vec![optical::herzberger(l, &c6).ok()?],
            4 => optical::cauchy::cauchy_derivatives(l, p, &t).ok()?.to_vec(),
            5 => optical::cauchy::conrady_derivatives(l, p, q, x(3))
                .ok()?
                .to_vec(),
            6 => optical::cauchy::herzberger_derivatives(l, &c6)
                .ok()?
                .to_vec(),
            7 => vec![optical::group_index(l, p, q).ok()?],
            8 => vec![optical::group_velocity_dispersion(l, p).ok()?],
            9 => vec![optical::dispersion_parameter(l, p).ok()?],
            10 => vec![optical::abbe_number(l, p, q).ok()?],
            11 => vec![optical::gas(l, p, &t).ok()?],
            12 => vec![optical::retro(l, &[p, q, x(3), x(4)]).ok()?],
            13 => vec![optical::exotic(l, &c6).ok()?],
            14 => optical::forms::gas_derivatives(l, p, &t).ok()?.to_vec(),
            15 => optical::forms::retro_derivatives(l, &[p, q, x(3), x(4)])
                .ok()?
                .to_vec(),
            16 => optical::forms::exotic_derivatives(l, &c6).ok()?.to_vec(),
            _ => return None,
        })
    }

    #[test]
    fn each_function_gives_the_core_bits() {
        for (n, args) in (0u32..).zip(cases()) {
            set_args(&args);
            assert_eq!(rm_materialsoptical_wasm_call(n), 0, "f64 function {n}");
            assert_eq!(
                result(),
                bits(&expected::<f64>(n, &args).unwrap_or_default()),
                "f64 function {n}"
            );
            assert_eq!(rm_materialsoptical_wasm_call_f32(n), 0, "f32 function {n}");
            let rounded: Vec<f64> = args.iter().map(|v| f64::from(f32::from_f64(*v))).collect();
            assert_eq!(
                result(),
                bits(&expected::<f32>(n, &rounded).unwrap_or_default()),
                "f32 function {n}"
            );
        }
    }

    #[test]
    fn loader_functions_give_the_core_bits() {
        let formula =
            "DATA:\n- type: formula 2\n  wavelength_range: 0.3 2.5\n  coefficients: 0 1.5 0.01\n";
        set_args(&text_args(&[], formula));
        assert_eq!(rm_materialsoptical_wasm_call(17), 0);
        let entry = optical::parse_formula::<f64>(formula).ok();
        let mut want = vec![entry.map_or(0.0, |e| f64::from(e.formula))];
        want.extend(
            entry
                .iter()
                .flat_map(|e| e.range_um.into_iter().chain(e.coefficients)),
        );
        want.extend(entry.map(|e| float_of(e.count)));
        want.extend(
            entry
                .iter()
                .flat_map(|e| e.references.bytes().map(f64::from)),
        );
        assert_eq!(result(), bits(&want));
        let table =
            "DATA:\n- type: tabulated nk\n  data: |\n    0.4 1.5 0.001\n    0.5 1.6 0.002\n";
        set_args(&text_args(&[4.0], table));
        assert_eq!(rm_materialsoptical_wasm_call(18), 0);
        let mut rows = [[0.0f64; 3]; 4];
        let n = optical::parse_tabulated(table, &mut rows).unwrap_or(0);
        let mut want = vec![f64::from(u32::try_from(n).unwrap_or(0))];
        want.extend(rows.iter().take(n).flatten());
        assert_eq!(result(), bits(&want));
    }

    #[test]
    fn one_core_error_per_module_gives_its_code_and_field() {
        let nan = f64::NAN;
        let cases: [(u32, Vec<f64>, i32, &str); 4] = [
            (
                0,
                vec![nan, 9.0, 0.5, 0.1, 0.3, 0.2, 2.0, 0.5],
                257,
                "omega",
            ),
            (1, vec![nan, 1.5, 0.004, 2.0], 257, "lambda"),
            (7, vec![nan, 1.5, -0.02], 257, "lambda"),
            (11, vec![0.55, nan, 0.0001, 0.003], 513, "a"),
        ];
        for (n, args, code, name) in cases {
            set_args(&args);
            assert_eq!(rm_materialsoptical_wasm_call(n), code, "function {n}");
            assert_eq!(detail().code, code);
            assert_eq!(field(&detail()), name);
            assert_eq!(result(), Vec::<u64>::new());
        }
        set_args(&text_args(&[], "x"));
        let e = bad_values(optical::parse_formula::<f64>("x"));
        assert_eq!(
            rm_materialsoptical_wasm_call(17),
            capi::error_code(&e, &[&["text"], &["text_len"], &["out"]])
        );
    }

    #[test]
    fn a_wrong_call_gives_status_100_and_an_empty_result() {
        for n in (0..17).chain([18, 19, 45, 46, 1000]) {
            set_args(&[]);
            assert_eq!(rm_materialsoptical_wasm_call(n), 100, "function {n}");
            assert_eq!(rm_materialsoptical_wasm_call_f32(n), 100, "function {n}");
            assert_eq!(result(), Vec::<u64>::new());
            assert_eq!(detail().code, 100);
        }
        set_args(&[0.55, 1.5, 0.004]);
        assert_eq!(rm_materialsoptical_wasm_call(1), 100);
        let mut out = Vec::new();
        let long = vec![0.0; MAX_VALUES + 1];
        assert!(matches!(
            call::<f64>(1, &long, &mut out),
            Err(Fault::BadCall(_))
        ));
        assert_eq!(out, Vec::<f64>::new());
    }

    #[test]
    fn function_names_match_the_export_lines_of_the_c_library() {
        let source = include_str!("../../capi/src/lib.rs");
        let names: Vec<&str> = source
            .lines()
            .filter(|l| l.starts_with("export!("))
            .filter_map(|l| l.split(", rm_materialsoptical_").nth(1))
            .filter_map(|r| r.split(',').next())
            .collect();
        assert_eq!(names.len(), FUNCTION_NAMES.len());
        assert_eq!(rm_materialsoptical_wasm_function_count(), 46);
        for (name, listed) in names.iter().zip(FUNCTION_NAMES) {
            assert_eq!(listed.to_bytes(), name.as_bytes());
        }
    }
    fn parity<T: Float>(n: u32, args: &[f64], want: Result<Vec<T>, Error>) {
        assert!(want.is_ok(), "core function {n}");
        set_args(args);
        assert_eq!(invoke::<T>(n), 0, "function {n}");
        assert_eq!(result(), bits(&want.unwrap_or_default()), "function {n}");
    }
    macro_rules! scalar {
        ($n:expr, $args:expr, $want:expr) => {
            parity($n, &$args, $want.map(|v| vec![v]));
        };
    }
    macro_rules! complex {
        ($n:expr, $args:expr, $want:expr) => {
            parity($n, &$args, $want.map(|z| vec![z.re, z.im]));
        };
    }
    fn optical_parity<T: Float>() {
        use optical::optical as o;
        let x = T::from_f64;
        complex!(
            19,
            [2.3, 0.2],
            o::nk_from_permittivity(optical::Complex::new(x(2.3), x(0.2)))
        );
        complex!(20, [1.5, 0.2], o::permittivity_from_nk(x(1.5), x(0.2)));
        scalar!(21, [0.2, 0.55], o::absorption_coefficient(x(0.2), x(0.55)));
        scalar!(22, [0.55], o::photon_energy_ev(x(0.55)));
        scalar!(23, [2.3], o::wavelength_um(x(2.3)));
        scalar!(24, [0.2, 0.55], o::extinction_coefficient(x(0.2), x(0.55)));
        scalar!(25, [0.55], o::wavenumber_per_cm(x(0.55)));
        scalar!(26, [20000.0], o::wavelength_from_wavenumber_um(x(20000.0)));
        scalar!(27, [0.55], o::frequency_thz(x(0.55)));
        scalar!(28, [500.0], o::wavelength_from_frequency_um(x(500.0)));
    }
    fn oscillator_parity<T: Float>() {
        use optical::oscillator as o;
        let x = T::from_f64;
        complex!(
            29,
            [1.2, 2.3, 4.5, 0.2],
            o::drude(x(1.2), x(2.3), x(4.5), x(0.2))
        );
        complex!(
            30,
            [1.2, 2.3, 4.5, 3.1, 0.2, 0.5],
            o::tauc_lorentz(x(1.2), x(2.3), x(4.5), x(3.1), x(0.2), x(0.5))
        );
        let o = [[x(0.3), x(2.1), x(0.2)], [x(0.4), x(3.2), x(0.1)]];
        complex!(
            31,
            [1.2, 2.3, 0.3, 2.1, 0.2, 0.4, 3.2, 0.1],
            o::lorentz(x(1.2), x(2.3), &o)
        );
        complex!(
            32,
            [1.2, 4.5, 0.6, 0.2, 0.3, 2.1, 0.2, 0.4, 3.2, 0.1],
            o::drude_lorentz(x(1.2), x(4.5), x(0.6), x(0.2), &o)
        );
    }
    fn model_parity<T: Float>() {
        use optical::{polynomial as p, sellmeier as s};
        let x = T::from_f64;
        let t = [[x(0.3), x(0.1)]];
        let a = [0.55, 1.2, 0.3, 0.1];
        let (l, v) = (x(0.55), x(1.2));
        scalar!(33, a, p::polynomial(l, v, &t));
        parity(34, &a, p::polynomial_derivatives(l, v, &t).map(Vec::from));
        scalar!(35, a, s::sellmeier(l, v, &t));
        scalar!(36, a, s::sellmeier2(l, v, &t));
        parity(37, &a, s::sellmeier_derivatives(l, v, &t).map(Vec::from));
        let c = core::array::from_fn(|i| x(if i == 0 { 2.3 } else { 0.0 }));
        let mut args = vec![0.55];
        args.extend(c.iter().map(|v| v.to_f64()));
        scalar!(38, args, p::formula4(x(0.55), &c));
        parity(
            39,
            &args,
            p::formula4_derivatives(x(0.55), &c).map(Vec::from),
        );
        scalar!(
            40,
            [2.0, 0.55, 1.2, 0.3, 0.1],
            optical::evaluate(2, &[x(1.2), x(0.3), x(0.1)], x(0.55))
        );
        let m = optical::material(0);
        assert!(m.is_some());
        if let Some(m) = m {
            scalar!(43, [0.0, 0.55], optical::refractive_index(m, x(0.55)));
        }
    }
    fn table_parity<T: Float>() {
        use optical::tabulated as t;
        let x = T::from_f64;
        let rows = [[x(0.4), x(1.5), x(0.01)], [x(0.8), x(1.6), x(0.02)]];
        complex!(
            44,
            [0.55, 0.4, 1.5, 0.01, 0.8, 1.6, 0.02],
            t::interpolate_nk(x(0.55), &rows)
        );
        let rows = [[x(1.0), x(0.2)], [x(2.0), x(0.3)], [x(3.0), x(0.1)]];
        scalar!(
            45,
            [0.5, 1.2, 1.0, 0.2, 2.0, 0.3, 3.0, 0.1],
            t::kk_eps1(x(0.5), x(1.2), &rows)
        );
    }
    #[test]
    fn remaining_functions_give_core_bits_in_both_modes() {
        optical_parity::<f64>();
        optical_parity::<f32>();
        oscillator_parity::<f64>();
        oscillator_parity::<f32>();
        model_parity::<f64>();
        model_parity::<f32>();
        table_parity::<f64>();
        table_parity::<f32>();
    }
    #[test]
    fn remaining_module_errors_and_bad_counts() {
        for (n, args, code, name) in [
            (22, vec![0.0], 257, "lambda_um"),
            (29, vec![0.0, 1.0, 2.0, 0.1], 257, "omega"),
            (33, vec![0.0, 1.0], 257, "lambda"),
            (35, vec![0.0, 1.0], 257, "lambda"),
            (40, vec![0.0, 0.55], 257, "formula"),
            (43, vec![0.0, 0.0], 513, "lambda_um"),
            (44, vec![0.0], 257, "lambda"),
        ] {
            set_args(&args);
            for run in [
                rm_materialsoptical_wasm_call,
                rm_materialsoptical_wasm_call_f32,
            ] {
                assert_eq!(run(n), code, "function {n}");
                assert_eq!(detail().code, code);
                assert_eq!(field(&detail()), name);
                assert_eq!(result(), Vec::<u64>::new());
            }
        }
        for n in (19..=41).chain(43..=46) {
            set_args(&[]);
            assert_eq!(invoke::<f64>(n), 100, "function {n}");
            assert_eq!(invoke::<f32>(n), 100, "function {n}");
            assert_eq!(result(), Vec::<u64>::new());
        }
        for (n, count) in [19, 31, 33, 38, 40, 41, 42, 43, 44, 45]
            .into_iter()
            .zip([3, 3, 3, 2, 2, 1, 1, 2, 2, 3])
        {
            set_args(&vec![0.5; count]);
            assert_eq!(invoke::<f64>(n), 100, "function {n}");
            assert_eq!(invoke::<f32>(n), 100, "function {n}");
            assert_eq!(result(), Vec::<u64>::new());
        }
    }
    #[test]
    fn material_lookup_preserves_core_records() {
        for (index, m) in optical::materials::MATERIALS.iter().enumerate() {
            assert_eq!(optical::find(m.name), optical::material(index));
            let mut want = vec![1.0, f64::from(m.formula)];
            want.extend(m.range_um);
            want.push(float_of(m.coefficients.len()));
            want.extend(m.coefficients);
            want.push(float_of(m.name.len()));
            want.extend(m.name.bytes().map(f64::from));
            want.extend(m.references.bytes().map(f64::from));
            for (n, args) in [(41, vec![float_of(index)]), (42, text_args(&[], m.name))] {
                set_args(&args);
                assert_eq!(invoke::<f64>(n), 0);
                assert_eq!(result(), bits(&want));
                assert_eq!(invoke::<f32>(n), 0);
                assert_eq!(result(), bits(&want));
            }
        }
        for (n, args) in [(41, vec![100.0]), (42, text_args(&[], "absent"))] {
            set_args(&args);
            assert_eq!(invoke::<f64>(n), 0);
            assert_eq!(result(), bits(&[0.0]));
        }
        set_args(&[255.0]);
        assert_eq!(invoke::<f64>(42), 257);
        assert_eq!(field(&detail()), "name");
    }
}
