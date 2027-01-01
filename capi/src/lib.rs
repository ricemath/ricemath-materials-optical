//! Stateless C boundary for optical material models. Frequencies use one common unit.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
use core::mem::size_of_val;
use ricemath_materials_optical::{self as optical, Error};
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
/// Successful call.
pub const RM_MATERIALSOPTICAL_OK: i32 = 0;
/// Core `Error::InvalidInput`.
pub const RM_MATERIALSOPTICAL_INVALID_INPUT: i32 = 1;
/// Core `Error::NoValue`.
pub const RM_MATERIALSOPTICAL_NO_VALUE: i32 = 2;
/// Required pointer is null.
pub const RM_MATERIALSOPTICAL_NULL_POINTER: i32 = 3;
/// Internal panic caught at the boundary.
pub const RM_MATERIALSOPTICAL_PANIC: i32 = 4;
/// Unrecognized core error variant.
pub const RM_MATERIALSOPTICAL_UNKNOWN_ERROR: i32 = 5;
/// Expected integer is present.
pub const RM_MATERIALSOPTICAL_DETAIL_EXPECTED: u32 = 1;
/// Found integer is present.
pub const RM_MATERIALSOPTICAL_DETAIL_FOUND: u32 = 2;
/// Index is present.
pub const RM_MATERIALSOPTICAL_DETAIL_INDEX: u32 = 4;
/// Expected floating value is present.
pub const RM_MATERIALSOPTICAL_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Found floating value is present.
pub const RM_MATERIALSOPTICAL_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned error description; unused fields are zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMaterialsopticalErrorDetail {
    /// Encoded return code.
    pub code: i32,
    /// Presence bits for numeric fields.
    pub set: u32,
    /// Expected integer.
    pub expected: u64,
    /// Found integer.
    pub found: u64,
    /// Element index.
    pub index: u64,
    /// Expected floating value.
    pub expected_value: f64,
    /// Found floating value.
    pub found_value: f64,
    /// Nul-terminated core field name (C argument name for null pointers).
    pub field: [c_char; 32],
    /// Nul-terminated reason.
    pub reason: [c_char; 128],
}
impl Default for RmMaterialsopticalErrorDetail {
    fn default() -> Self {
        Self {
            code: 0,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        }
    }
}
/// C-layout complex result, with unchanged core component bits.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmMaterialsopticalComplex<T> {
    /// Real component.
    pub re: T,
    /// Imaginary component.
    pub im: T,
}
impl<T> From<optical::Complex<T>> for RmMaterialsopticalComplex<T> {
    fn from(z: optical::Complex<T>) -> Self {
        Self { re: z.re, im: z.im }
    }
}
/// C-layout formula entry; references borrow the input UTF-8 bytes for their stated length.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMaterialsopticalFormulaEntry<T> {
    /// Formula number, 1 through 9.
    pub formula: u8,
    /// Wavelength interval in micrometres.
    pub range_um: [T; 2],
    /// Zero-padded coefficients C1 through C17.
    pub coefficients: [T; 17],
    /// Number of supplied coefficients.
    pub count: usize,
    /// Borrowed reference bytes, without a terminating nul.
    pub references: *const u8,
    /// Length of the borrowed reference bytes.
    pub references_len: usize,
}
impl<T> From<optical::loader::FormulaEntry<'_, T>> for RmMaterialsopticalFormulaEntry<T> {
    fn from(e: optical::loader::FormulaEntry<'_, T>) -> Self {
        Self {
            formula: e.formula,
            range_um: e.range_um,
            coefficients: e.coefficients,
            count: e.count,
            references: e.references.as_ptr(),
            references_len: e.references.len(),
        }
    }
}
/// Stateless description of a failed call.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}
impl Fault {
    /// Copy the fault into a complete, zero-filled C detail value.
    #[must_use]
    pub fn detail(&self) -> RmMaterialsopticalErrorDetail {
        let mut d = RmMaterialsopticalErrorDetail {
            code: self.code,
            ..Default::default()
        };
        copy_text(self.field, &mut d.field);
        copy_text(self.reason, &mut d.reason);
        d
    }
}
fn copy_text(text: &str, out: &mut [c_char]) {
    let mut end = text.len().min(out.len().saturating_sub(1));
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    for (slot, byte) in out.iter_mut().zip(text.bytes().take(end)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
}
fn positioned(kind: i32, position: Option<usize>) -> i32 {
    position
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(kind))
        .unwrap_or(kind)
}
/// Encode a core error using aliases for each C parameter, in C signature order.
#[must_use]
pub fn error_code(e: &Error, params: &[&[&str]]) -> i32 {
    fault_of(e, params).code
}
/// Preserve core error text and associate an invalid field with its C position.
#[must_use]
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    let (code, field, reason) = match *e {
        Error::InvalidInput { name, reason } => (
            positioned(1, params.iter().position(|p| p.contains(&name))),
            name,
            reason,
        ),
        Error::NoValue { reason } => (2, "", reason),
        _ => (5, "", "unknown error"),
    };
    Fault {
        code,
        field,
        reason,
    }
}
fn run<T>(
    checks: &[(&'static str, bool)],
    params: &[&[&str]],
    call: impl FnOnce() -> Result<T, Error>,
) -> Result<T, Fault> {
    if let Some((position, &(field, _))) = checks.iter().enumerate().find(|(_, (_, bad))| *bad) {
        return Err(Fault {
            code: positioned(RM_MATERIALSOPTICAL_NULL_POINTER, Some(position)),
            field,
            reason: "the pointer is null",
        });
    }
    #[cfg(feature = "std")]
    let result =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).map_err(|_| Fault {
            code: RM_MATERIALSOPTICAL_PANIC,
            field: "",
            reason: "the library had an internal error",
        })?;
    #[cfg(not(feature = "std"))]
    let result = call();
    result.map_err(|e| fault_of(&e, params))
}
unsafe fn put<T>(result: Result<(*mut T, T), Fault>) -> Result<(), Fault> {
    let (out, value) = result?;
    // SAFETY: the export caller guarantees writable, aligned output; run checked null.
    unsafe {
        out.write(value);
    }
    Ok(())
}
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmMaterialsopticalErrorDetail) -> i32 {
    let d = result
        .err()
        .map_or_else(RmMaterialsopticalErrorDetail::default, |f| f.detail());
    if !detail.is_null() {
        // SAFETY: the export caller guarantees writable, aligned, disjoint detail storage.
        unsafe {
            detail.write(d);
        }
    }
    d.code
}
/// C argument rules, kept by every export of this crate:
/// `f64` is `double`; the generic float type gives an f64 function and an `_f32` twin with `float`;
/// integers keep their width (`u64` `uint64_t`, `i64` `int64_t`, `usize` `size_t`, `u32` `uint32_t`);
/// `bool` is `int32_t` 0 or 1; a slice is a pointer and a `size_t` length (an empty slice is a
/// pointer that is not null with length 0); a result struct is a `#[repr(C)]` mirror with a `From`
/// of the core struct; an `Option` result is the value and an `int32_t` flag; a `Vec` result is a
/// caller buffer, its capacity and a written count; a callback is a C function pointer with a
/// `void *ctx`; an enum without data is an `int32_t` code. Outputs come last, then `detail`.
/// Kinds: `real` value, `len` slice length, `rows2` slice of pairs, `rows4` slice of quadruples,
/// `arr4` and `arr6` pointers to fixed arrays, `out` scalar output, `out3` output of three values,
/// `complex` complex output; `value_complex` complex input by value; `text` UTF-8 byte pointer
/// with a following `len`; `formula` formula output; `buffer` caller rows with capacity;
/// `written` row-count output. Formula references borrow text and are not nul-terminated.
macro_rules! abi {
    (rows3, $t:ty) => { *const [$t; 3] };
    (arr17, $t:ty) => { *const [$t; 17] };
    (byte, $t:ty) => { u8 };
    (values, $t:ty) => { *const $t };
    (material, $t:ty) => { *const RmMaterialsopticalMaterial };
    (optional_material, $t:ty) => { *mut RmMaterialsopticalOptionalMaterial };
    (real, $t:ty) => { $t };
    (value_complex, $t:ty) => { RmMaterialsopticalComplex<$t> };
    (text, $t:ty) => { *const u8 };
    (formula, $t:ty) => { *mut RmMaterialsopticalFormulaEntry<$t> };
    (buffer, $t:ty) => { *mut [$t; 3] };
    (written, $t:ty) => { *mut usize };
    (rows4, $t:ty) => { *const [$t; 4] };
    (rows2, $t:ty) => { *const [$t; 2] };
    (arr4, $t:ty) => { *const [$t; 4] };
    (arr6, $t:ty) => { *const [$t; 6] };
    (len, $t:ty) => { usize };
    (out, $t:ty) => { *mut $t };
    (out3, $t:ty) => { *mut [$t; 3] };
    (complex, $t:ty) => { *mut RmMaterialsopticalComplex<$t> };
}
macro_rules! null {
    ($p:ident, byte) => {
        false
    };
    ($p:ident, value_complex) => {
        false
    };
    ($p:ident, real) => {
        false
    };
    ($p:ident, len) => {
        false
    };
    ($p:ident, $kind:ident) => {
        $p.is_null()
    };
}
macro_rules! names {
    ($p:ident, $kind:ident) => {
        &[stringify!($p)]
    };
}
macro_rules! export {
    ($doc:literal, $f:ident, $f32:ident, ($($p:ident: $kind:ident),*), $body:expr) => {
        #[doc = $doc]
        /// # Safety
        /// Nonnull pointers must be aligned and valid for their stated lengths; outputs and detail must be writable and disjoint from all other arguments. Null detail is allowed. Input row storage must fit in `isize::MAX` bytes.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($p: abi!($kind, f64)),*, detail: *mut RmMaterialsopticalErrorDetail) -> i32 {
            let result = run(&[$((stringify!($p), null!($p, $kind))),*], &[$(names!($p, $kind)),*], || ($body)($($p),*));
            // SAFETY: run checked required pointers; caller guarantees remaining pointer invariants.
            let result = unsafe { put(result) };
            // SAFETY: caller guarantees detail storage when nonnull, disjoint from the output.
            unsafe { finish(result, detail) }
        }
        #[doc = $doc]
        /// # Safety
        /// Nonnull pointers must be aligned and valid for their stated lengths; outputs and detail must be writable and disjoint from all other arguments. Null detail is allowed. Input row storage must fit in `isize::MAX` bytes.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f32($($p: abi!($kind, f32)),*, detail: *mut RmMaterialsopticalErrorDetail) -> i32 {
            let result = run(&[$((stringify!($p), null!($p, $kind))),*], &[$(names!($p, $kind)),*], || ($body)($($p),*));
            // SAFETY: run checked required pointers; caller guarantees remaining pointer invariants.
            let result = unsafe { put(result) };
            // SAFETY: caller guarantees detail storage when nonnull, disjoint from the output.
            unsafe { finish(result, detail) }
        }
    };
}
/// Extract the low-byte error kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_materialsoptical_error_kind(code: i32) -> i32 {
    code & 255
}
/// Static nul-terminated name of an error kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_materialsoptical_error_kind_name(code: i32) -> *const c_char {
    match rm_materialsoptical_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"no_value",
        3 => c"null_pointer",
        4 => c"panic",
        5 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
static VERSION: &[u8] = concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes();
/// Static nul-terminated crate version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_materialsoptical_version() -> *const c_char {
    VERSION.as_ptr().cast()
}
/// Static text for an uncertainty note: 0, or kind + 256 * (zero-based input position + 1).
#[unsafe(no_mangle)]
pub extern "C" fn rm_materials_optical_note_text(note: i32) -> *const c_char {
    let text: &'static [u8] = if note == 0 {
        b"no warning\0"
    } else if note < 0 || note / 256 == 0 {
        b"unknown note\0"
    } else {
        match note % 256 {
            1 => b"near_limit: the two-standard-deviation interval crosses a limit or seam\0",
            2 => b"unavailable: no finite single linear uncertainty\0",
            _ => b"unknown note\0",
        }
    };
    text.as_ptr().cast()
}
export!("Brendel-Bormann permittivity; all frequencies use one common unit.", rm_materialsoptical_brendel_bormann, rm_materialsoptical_brendel_bormann_f32,
(omega: real, omega_p: real, f0: real, gamma0: real, oscillators: rows4, oscillators_len: len, out: complex),
|omega, omega_p, f0, gamma0, oscillators, oscillators_len, out| {
    if oscillators_len > isize::MAX.unsigned_abs() / size_of_val(&[omega; 4]) {
        return Err(Error::InvalidInput { name: "oscillators", reason: "the slice length exceeds isize::MAX bytes" });
    }
    // SAFETY: run checked null; length bound was checked and caller guarantees readable aligned rows.
    let rows = unsafe { core::slice::from_raw_parts(oscillators, oscillators_len) };
    optical::brendel_bormann(omega, omega_p, f0, gamma0, rows)
        .map(|z| (out, RmMaterialsopticalComplex { re: z.re, im: z.im }))
});
/// Check the byte size of a slice of pairs and borrow it.
unsafe fn pairs<'a, T>(p: *const [T; 2], n: usize) -> Result<&'a [[T; 2]], Error> {
    if n > isize::MAX.unsigned_abs() / size_of::<[T; 2]>() {
        return Err(Error::InvalidInput {
            name: "terms",
            reason: "the slice length exceeds isize::MAX bytes",
        });
    }
    // SAFETY: the length bound was checked; the caller guarantees readable aligned pairs.
    Ok(unsafe { core::slice::from_raw_parts(p, n) })
}
/// Borrow a fixed array behind a checked non-null pointer.
unsafe fn array<'a, T, const N: usize>(p: *const [T; N]) -> &'a [T; N] {
    // SAFETY: run checked null; the caller guarantees a readable aligned array.
    unsafe { &*p }
}
export!("Cauchy index with power terms `[coefficient, power]`.", rm_materialsoptical_cauchy, rm_materialsoptical_cauchy_f32,
(lambda: real, a: real, terms: rows2, terms_len: len, out: out),
|lambda, a, terms, terms_len, out| {
    // SAFETY: run checked null; the caller guarantees readable aligned pairs.
    let rows = unsafe { pairs(terms, terms_len) }?;
    optical::cauchy(lambda, a, rows).map(|v| (out, v))
});
export!("Conrady index.", rm_materialsoptical_conrady, rm_materialsoptical_conrady_f32,
(lambda: real, a: real, b: real, c: real, out: out),
|lambda, a, b, c, out| optical::conrady(lambda, a, b, c).map(|v| (out, v)));
export!("Herzberger index from six coefficients.", rm_materialsoptical_herzberger, rm_materialsoptical_herzberger_f32,
(lambda: real, c: arr6, out: out),
|lambda, c, out| {
    // SAFETY: run checked null; the caller guarantees six readable values.
    optical::herzberger(lambda, unsafe { array(c) }).map(|v| (out, v))
});
export!("Cauchy index and wavelength derivatives `[n, dn, d2n]`.", rm_materialsoptical_cauchy_derivatives, rm_materialsoptical_cauchy_derivatives_f32,
(lambda: real, a: real, terms: rows2, terms_len: len, out: out3),
|lambda, a, terms, terms_len, out| {
    // SAFETY: run checked null; the caller guarantees readable aligned pairs.
    let rows = unsafe { pairs(terms, terms_len) }?;
    optical::cauchy::cauchy_derivatives(lambda, a, rows).map(|v| (out, v))
});
export!("Conrady index and wavelength derivatives `[n, dn, d2n]`.", rm_materialsoptical_conrady_derivatives, rm_materialsoptical_conrady_derivatives_f32,
(lambda: real, a: real, b: real, c: real, out: out3),
|lambda, a, b, c, out| optical::cauchy::conrady_derivatives(lambda, a, b, c).map(|v| (out, v)));
export!("Herzberger index and wavelength derivatives `[n, dn, d2n]`.", rm_materialsoptical_herzberger_derivatives, rm_materialsoptical_herzberger_derivatives_f32,
(lambda: real, c: arr6, out: out3),
|lambda, c, out| {
    // SAFETY: run checked null; the caller guarantees six readable values.
    optical::cauchy::herzberger_derivatives(lambda, unsafe { array(c) }).map(|v| (out, v))
});
export!("Group index.", rm_materialsoptical_group_index, rm_materialsoptical_group_index_f32,
(lambda: real, n: real, dn_dlambda: real, out: out),
|lambda, n, dn, out| optical::group_index(lambda, n, dn).map(|v| (out, v)));
export!("Group velocity dispersion.", rm_materialsoptical_group_velocity_dispersion, rm_materialsoptical_group_velocity_dispersion_f32,
(lambda: real, d2n_dlambda2: real, out: out),
|lambda, d2n, out| optical::group_velocity_dispersion(lambda, d2n).map(|v| (out, v)));
export!("Dispersion parameter.", rm_materialsoptical_dispersion_parameter, rm_materialsoptical_dispersion_parameter_f32,
(lambda: real, d2n_dlambda2: real, out: out),
|lambda, d2n, out| optical::dispersion_parameter(lambda, d2n).map(|v| (out, v)));
export!("Abbe number.", rm_materialsoptical_abbe_number, rm_materialsoptical_abbe_number_f32,
(n_d: real, n_f: real, n_c: real, out: out),
|n_d, n_f, n_c, out| optical::abbe_number(n_d, n_f, n_c).map(|v| (out, v)));
export!("Gas refractivity form with terms `[b, c]`.", rm_materialsoptical_gas, rm_materialsoptical_gas_f32,
(lambda: real, a: real, terms: rows2, terms_len: len, out: out),
|lambda, a, terms, terms_len, out| {
    // SAFETY: run checked null; the caller guarantees readable aligned pairs.
    let rows = unsafe { pairs(terms, terms_len) }?;
    optical::gas(lambda, a, rows).map(|v| (out, v))
});
export!("Retro form with four coefficients.", rm_materialsoptical_retro, rm_materialsoptical_retro_f32,
(lambda: real, c: arr4, out: out),
|lambda, c, out| {
    // SAFETY: run checked null; the caller guarantees four readable values.
    optical::retro(lambda, unsafe { array(c) }).map(|v| (out, v))
});
export!("Exotic form with six coefficients.", rm_materialsoptical_exotic, rm_materialsoptical_exotic_f32,
(lambda: real, c: arr6, out: out),
|lambda, c, out| {
    // SAFETY: run checked null; the caller guarantees six readable values.
    optical::exotic(lambda, unsafe { array(c) }).map(|v| (out, v))
});
export!("Gas form and wavelength derivatives `[n, dn, d2n]`.", rm_materialsoptical_gas_derivatives, rm_materialsoptical_gas_derivatives_f32,
(lambda: real, a: real, terms: rows2, terms_len: len, out: out3),
|lambda, a, terms, terms_len, out| {
    // SAFETY: run checked null; the caller guarantees readable aligned pairs.
    let rows = unsafe { pairs(terms, terms_len) }?;
    optical::forms::gas_derivatives(lambda, a, rows).map(|v| (out, v))
});
export!("Retro form and wavelength derivatives `[n, dn, d2n]`.", rm_materialsoptical_retro_derivatives, rm_materialsoptical_retro_derivatives_f32,
(lambda: real, c: arr4, out: out3),
|lambda, c, out| {
    // SAFETY: run checked null; the caller guarantees four readable values.
    optical::forms::retro_derivatives(lambda, unsafe { array(c) }).map(|v| (out, v))
});
export!("Exotic form and wavelength derivatives `[n, dn, d2n]`.", rm_materialsoptical_exotic_derivatives, rm_materialsoptical_exotic_derivatives_f32,
(lambda: real, c: arr6, out: out3),
|lambda, c, out| {
    // SAFETY: run checked null; the caller guarantees six readable values.
    optical::forms::exotic_derivatives(lambda, unsafe { array(c) }).map(|v| (out, v))
});
unsafe fn input_text<'a>(p: *const u8, n: usize) -> Result<&'a str, Error> {
    if p.is_null() {
        return Err(Error::InvalidInput {
            name: "text",
            reason: "the pointer is null",
        });
    }
    if n > isize::MAX.unsigned_abs() {
        return Err(Error::InvalidInput {
            name: "text",
            reason: "the slice length exceeds isize::MAX bytes",
        });
    }
    // SAFETY: run checked null; byte length was checked and caller guarantees readable input.
    let bytes = unsafe { core::slice::from_raw_parts(p, n) };
    core::str::from_utf8(bytes).map_err(|_| Error::InvalidInput {
        name: "text",
        reason: "must be valid UTF-8",
    })
}
unsafe fn load_table<T: optical::Float>(
    text: &str,
    out: *mut [T; 3],
    capacity: usize,
) -> Result<usize, Error> {
    if capacity > isize::MAX.unsigned_abs() / size_of::<[T; 3]>() {
        return Err(Error::InvalidInput {
            name: "out",
            reason: "the slice length exceeds isize::MAX bytes",
        });
    }
    // SAFETY: run checked null; length was checked and caller guarantees writable disjoint rows.
    let rows = unsafe { core::slice::from_raw_parts_mut(out, capacity) };
    optical::loader::parse_tabulated(text, rows)
}
export!("Parse the first formula from UTF-8 bytes; references borrow text.", rm_materialsoptical_parse_formula, rm_materialsoptical_parse_formula_f32,
(text: text, text_len: len, out: formula),
|text, text_len, out| {
    // SAFETY: run checked null; caller guarantees readable bytes.
    let text = unsafe { input_text(text, text_len) }?;
    optical::loader::parse_formula(text).map(|v| (out, RmMaterialsopticalFormulaEntry::from(v)))
});
export!("Parse UTF-8 table bytes into caller rows and write their count.", rm_materialsoptical_parse_tabulated, rm_materialsoptical_parse_tabulated_f32,
(text: text, text_len: len, out: buffer, out_len: len, written: written),
|text, text_len, out, out_len, written| {
    // SAFETY: run checked null; caller guarantees readable bytes.
    let text = unsafe { input_text(text, text_len) }?;
    // SAFETY: run checked null; caller guarantees writable disjoint rows.
    unsafe { load_table(text, out, out_len) }.map(|n| (written, n))
});
export!("Refractive index n + i k from permittivity.", rm_materialsoptical_nk_from_permittivity, rm_materialsoptical_nk_from_permittivity_f32,
(eps: value_complex, out: complex),
|eps: RmMaterialsopticalComplex<_>, out| optical::optical::nk_from_permittivity(optical::Complex { re: eps.re, im: eps.im }).map(|z| (out, RmMaterialsopticalComplex::from(z))));
export!("Permittivity from n and k.", rm_materialsoptical_permittivity_from_nk, rm_materialsoptical_permittivity_from_nk_f32,
(n: real, k: real, out: complex),
|n, k, out| optical::optical::permittivity_from_nk(n, k).map(|z| (out, RmMaterialsopticalComplex::from(z))));
export!("Absorption coefficient in inverse wavelength units.", rm_materialsoptical_absorption_coefficient, rm_materialsoptical_absorption_coefficient_f32,
(k: real, lambda: real, out: out),
|k, lambda, out| optical::optical::absorption_coefficient(k, lambda).map(|v| (out, v)));
export!("Photon energy in eV from wavelength in um.", rm_materialsoptical_photon_energy_ev, rm_materialsoptical_photon_energy_ev_f32,
(lambda_um: real, out: out),
|lambda_um, out| optical::optical::photon_energy_ev(lambda_um).map(|v| (out, v)));
export!("Wavelength in um from photon energy in eV.", rm_materialsoptical_wavelength_um, rm_materialsoptical_wavelength_um_f32,
(energy_ev: real, out: out),
|energy_ev, out| optical::optical::wavelength_um(energy_ev).map(|v| (out, v)));
export!("Extinction coefficient from absorption and wavelength.", rm_materialsoptical_extinction_coefficient, rm_materialsoptical_extinction_coefficient_f32,
(alpha: real, lambda: real, out: out),
|alpha, lambda, out| optical::optical::extinction_coefficient(alpha, lambda).map(|v| (out, v)));
export!("Wavenumber per cm from wavelength in um.", rm_materialsoptical_wavenumber_per_cm, rm_materialsoptical_wavenumber_per_cm_f32,
(lambda_um: real, out: out),
|lambda_um, out| optical::optical::wavenumber_per_cm(lambda_um).map(|v| (out, v)));
export!("Wavelength in um from wavenumber per cm.", rm_materialsoptical_wavelength_from_wavenumber_um, rm_materialsoptical_wavelength_from_wavenumber_um_f32,
(wavenumber_per_cm: real, out: out),
|wavenumber_per_cm, out| optical::optical::wavelength_from_wavenumber_um(wavenumber_per_cm).map(|v| (out, v)));
export!("Frequency in THz from wavelength in um.", rm_materialsoptical_frequency_thz, rm_materialsoptical_frequency_thz_f32,
(lambda_um: real, out: out),
|lambda_um, out| optical::optical::frequency_thz(lambda_um).map(|v| (out, v)));
export!("Wavelength in um from frequency in THz.", rm_materialsoptical_wavelength_from_frequency_um, rm_materialsoptical_wavelength_from_frequency_um_f32,
(frequency_thz: real, out: out),
|frequency_thz, out| optical::optical::wavelength_from_frequency_um(frequency_thz).map(|v| (out, v)));
/// C-layout material record; byte strings and coefficients borrow readable storage.
// PartialEq compares the pointer addresses, not the contents; tests compare contents with `same_material`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMaterialsopticalMaterial {
    /// Name bytes, without a terminating nul.
    pub name: *const u8,
    /// Name byte length.
    pub name_len: usize,
    /// Formula number.
    pub formula: u8,
    /// Paper coefficients, always f64 as in the core record.
    pub coefficients: *const f64,
    /// Coefficient count.
    pub coefficients_len: usize,
    /// Inclusive wavelength interval in micrometres.
    pub range_um: [f64; 2],
    /// Reference bytes, without a terminating nul.
    pub references: *const u8,
    /// Reference byte length.
    pub references_len: usize,
}
impl Default for RmMaterialsopticalMaterial {
    fn default() -> Self {
        Self {
            name: core::ptr::null(),
            name_len: 0,
            formula: 0,
            coefficients: core::ptr::null(),
            coefficients_len: 0,
            range_um: [0.0; 2],
            references: core::ptr::null(),
            references_len: 0,
        }
    }
}
impl From<&optical::materials::Material> for RmMaterialsopticalMaterial {
    fn from(m: &optical::materials::Material) -> Self {
        Self {
            name: m.name.as_ptr(),
            name_len: m.name.len(),
            formula: m.formula,
            coefficients: m.coefficients.as_ptr(),
            coefficients_len: m.coefficients.len(),
            range_um: m.range_um,
            references: m.references.as_ptr(),
            references_len: m.references.len(),
        }
    }
}
/// Optional material: present is 1 for a record, 0 for an absent, zero-filled value.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmMaterialsopticalOptionalMaterial {
    /// Borrowed material record.
    pub value: RmMaterialsopticalMaterial,
    /// Integer presence flag.
    pub present: i32,
}
impl From<Option<&optical::materials::Material>> for RmMaterialsopticalOptionalMaterial {
    fn from(m: Option<&optical::materials::Material>) -> Self {
        m.map_or_else(Self::default, |m| Self {
            value: m.into(),
            present: 1,
        })
    }
}
unsafe fn borrowed<'a, T>(p: *const T, n: usize, name: &'static str) -> Result<&'a [T], Error> {
    if p.is_null() || n > isize::MAX.unsigned_abs() / size_of::<T>() {
        return Err(Error::InvalidInput {
            name,
            reason: "requires a nonnull pointer and a length within isize::MAX bytes",
        });
    }
    // SAFETY: null and byte bounds were checked; caller guarantees aligned readable storage.
    Ok(unsafe { core::slice::from_raw_parts(p, n) })
}
unsafe fn material_value(
    p: *const RmMaterialsopticalMaterial,
) -> Result<optical::materials::Material, Error> {
    // SAFETY: run checked null; caller guarantees a readable aligned record.
    let m = unsafe { &*p };
    // SAFETY: caller guarantees readable name bytes for the call.
    let name = unsafe { input_text(m.name, m.name_len) }?;
    // SAFETY: caller guarantees readable reference bytes for the call.
    let references = unsafe { input_text(m.references, m.references_len) }?;
    // SAFETY: caller guarantees readable coefficient storage for the call.
    let coefficients = unsafe { borrowed(m.coefficients, m.coefficients_len, "coefficients") }?;
    Ok(optical::materials::Material {
        name,
        formula: m.formula,
        coefficients,
        range_um: m.range_um,
        references,
    })
}
export!("Drude permittivity.", rm_materialsoptical_drude, rm_materialsoptical_drude_f32,
(omega: real, eps_inf: real, omega_p: real, gamma: real, out: complex),
|omega, eps_inf, omega_p, gamma, out| {
    optical::oscillator::drude(omega, eps_inf, omega_p, gamma).map(|z| (out, z.into()))
});
export!("Tauc-Lorentz permittivity.", rm_materialsoptical_tauc_lorentz, rm_materialsoptical_tauc_lorentz_f32,
(energy: real, eps_inf: real, a: real, e0: real, c: real, eg: real, out: complex),
|energy, eps_inf, a, e0, c, eg, out| {
    optical::oscillator::tauc_lorentz(energy, eps_inf, a, e0, c, eg).map(|z| (out, z.into()))
});
export!("Oscillator permittivity with triples.", rm_materialsoptical_lorentz, rm_materialsoptical_lorentz_f32,
(omega: real, eps_inf: real, oscillators: rows3, oscillators_len: len, out: complex),
|omega, eps_inf, oscillators, oscillators_len, out| {
    // SAFETY: run checked null; caller guarantees readable aligned triples.
    let rows = unsafe { borrowed(oscillators, oscillators_len, "oscillators") }?;
    optical::oscillator::lorentz(omega, eps_inf, rows).map(|z| (out, z.into()))
});
export!("Oscillator permittivity with triples.", rm_materialsoptical_drude_lorentz, rm_materialsoptical_drude_lorentz_f32,
(omega: real, omega_p: real, f0: real, gamma0: real, oscillators: rows3, oscillators_len: len, out: complex),
|omega, omega_p, f0, gamma0, oscillators, oscillators_len, out| {
    // SAFETY: run checked null; caller guarantees readable aligned triples.
    let rows = unsafe { borrowed(oscillators, oscillators_len, "oscillators") }?;
    optical::oscillator::drude_lorentz(omega, omega_p, f0, gamma0, rows).map(|z| (out, z.into()))
});
export!("Index model; derivatives return `[n, dn, d2n]`.", rm_materialsoptical_polynomial, rm_materialsoptical_polynomial_f32,
(lambda: real, a: real, terms: rows2, terms_len: len, out: out),
|lambda, a, terms, terms_len, out| {
    // SAFETY: run checked null; caller guarantees readable aligned pairs.
    let rows = unsafe { pairs(terms, terms_len) }?;
    optical::polynomial::polynomial(lambda, a, rows).map(|v| (out, v))
});
export!("Index model; derivatives return `[n, dn, d2n]`.", rm_materialsoptical_polynomial_derivatives, rm_materialsoptical_polynomial_derivatives_f32,
(lambda: real, a: real, terms: rows2, terms_len: len, out: out3),
|lambda, a, terms, terms_len, out| {
    // SAFETY: run checked null; caller guarantees readable aligned pairs.
    let rows = unsafe { pairs(terms, terms_len) }?;
    optical::polynomial::polynomial_derivatives(lambda, a, rows).map(|v| (out, v))
});
export!("Index model; derivatives return `[n, dn, d2n]`.", rm_materialsoptical_sellmeier, rm_materialsoptical_sellmeier_f32,
(lambda: real, a: real, terms: rows2, terms_len: len, out: out),
|lambda, a, terms, terms_len, out| {
    // SAFETY: run checked null; caller guarantees readable aligned pairs.
    let rows = unsafe { pairs(terms, terms_len) }?;
    optical::sellmeier::sellmeier(lambda, a, rows).map(|v| (out, v))
});
export!("Index model; derivatives return `[n, dn, d2n]`.", rm_materialsoptical_sellmeier2, rm_materialsoptical_sellmeier2_f32,
(lambda: real, a: real, terms: rows2, terms_len: len, out: out),
|lambda, a, terms, terms_len, out| {
    // SAFETY: run checked null; caller guarantees readable aligned pairs.
    let rows = unsafe { pairs(terms, terms_len) }?;
    optical::sellmeier::sellmeier2(lambda, a, rows).map(|v| (out, v))
});
export!("Index model; derivatives return `[n, dn, d2n]`.", rm_materialsoptical_sellmeier_derivatives, rm_materialsoptical_sellmeier_derivatives_f32,
(lambda: real, a: real, terms: rows2, terms_len: len, out: out3),
|lambda, a, terms, terms_len, out| {
    // SAFETY: run checked null; caller guarantees readable aligned pairs.
    let rows = unsafe { pairs(terms, terms_len) }?;
    optical::sellmeier::sellmeier_derivatives(lambda, a, rows).map(|v| (out, v))
});
export!("Formula 4 with 17 coefficients.", rm_materialsoptical_formula4, rm_materialsoptical_formula4_f32,
(lambda: real, c: arr17, out: out),
|lambda, c, out| {
    // SAFETY: run checked null; caller guarantees 17 readable coefficients.
    optical::polynomial::formula4(lambda, unsafe { array(c) }).map(|v| (out, v))
});
export!("Formula 4 with 17 coefficients.", rm_materialsoptical_formula4_derivatives, rm_materialsoptical_formula4_derivatives_f32,
(lambda: real, c: arr17, out: out3),
|lambda, c, out| {
    // SAFETY: run checked null; caller guarantees 17 readable coefficients.
    optical::polynomial::formula4_derivatives(lambda, unsafe { array(c) }).map(|v| (out, v))
});
export!("Evaluate a numbered formula.", rm_materialsoptical_evaluate, rm_materialsoptical_evaluate_f32,
(formula: byte, coefficients: values, coefficients_len: len, lambda: real, out: out),
|formula, coefficients, coefficients_len, lambda, out| {
    // SAFETY: run checked null; caller guarantees readable coefficients.
    let c = unsafe { borrowed(coefficients, coefficients_len, "coefficients") }?;
    optical::formula::evaluate(formula, c, lambda).map(|v| (out, v))
});
export!("Look up a built-in material; absent records have present = 0.", rm_materialsoptical_material, rm_materialsoptical_material_f32,
(index: len, out: optional_material),
|index, out| {
    Ok((out, optical::materials::material(index).into()))
});
export!("Find a material by exact UTF-8 name; absent records have present = 0.", rm_materialsoptical_find, rm_materialsoptical_find_f32,
(name: text, name_len: len, out: optional_material),
|name, name_len, out| {
    // SAFETY: run checked null; caller guarantees readable UTF-8 bytes.
    let name = unsafe { input_text(name, name_len) }?;
    Ok((out, optical::materials::find(name).into()))
});
export!("Evaluate a material record at a wavelength in micrometres.", rm_materialsoptical_refractive_index, rm_materialsoptical_refractive_index_f32,
(material: material, lambda_um: real, out: out),
|material, lambda_um, out| {
    // SAFETY: run checked null; caller guarantees the record and its borrowed storage for this call.
    let m = unsafe { material_value(material) }?;
    optical::materials::refractive_index(&m, lambda_um).map(|v| (out, v))
});
export!("Interpolate wavelength, n, k triples.", rm_materialsoptical_interpolate_nk, rm_materialsoptical_interpolate_nk_f32,
(lambda: real, table: rows3, table_len: len, out: complex),
|lambda, table, table_len, out| {
    // SAFETY: run checked null; caller guarantees readable aligned triples.
    let rows = unsafe { borrowed(table, table_len, "table") }?;
    optical::tabulated::interpolate_nk(lambda, rows).map(|z| (out, z.into()))
});
export!("Kramers-Kronig real permittivity from energy, eps2 pairs.", rm_materialsoptical_kk_eps1, rm_materialsoptical_kk_eps1_f32,
(energy: real, eps_inf: real, table: rows2, table_len: len, out: out),
|energy, eps_inf, table, table_len, out| {
    // SAFETY: run checked null; caller guarantees readable aligned pairs.
    let rows = unsafe { borrowed(table, table_len, "table") }?;
    optical::tabulated::kk_eps1(energy, eps_inf, rows).map(|v| (out, v))
});
#[cfg(test)]
mod tests {
    use super::*;
    use RmMaterialsopticalComplex as Z;
    use RmMaterialsopticalErrorDetail as D;
    use core::mem::{offset_of, size_of};
    use core::ptr::{null, null_mut};
    use rm_materialsoptical_brendel_bormann as bb64;
    use rm_materialsoptical_brendel_bormann_f32 as bb32;
    macro_rules! boundary_test {
        ($test:ident, $t:ty, $fun:ident, $fixture:literal) => {
            #[test]
            fn $test() {
                let row = include_str!($fixture)
                    .lines()
                    .find(|s| s.starts_with("brendel_bormann\t"))
                    .unwrap();
                let mut args = row.split('\t').nth(1).unwrap().split(',');
                let a: [$t; 12] = core::array::from_fn(|_| args.next().unwrap().parse().unwrap());
                let [w, wp, f0, g, f1, w1, g1, s1, f2, w2, g2, s2] = a;
                let rows = [[f1, w1, g1, s1], [f2, w2, g2, s2]];
                let want = optical::brendel_bormann(w, wp, f0, g, &rows).unwrap();
                let mut out = RmMaterialsopticalComplex { re: 17.0, im: 19.0 };
                let mut d = fault_of(&Error::NoValue { reason: "old" }, &[]).detail();
                let call = |w, p, n, o, d| {
                    // SAFETY: test buffers are live, aligned and disjoint; null and oversized cases are checked by the export.
                    unsafe { $fun(w, wp, f0, g, p, n, o, d) }
                };
                assert_eq!(call(w, rows.as_ptr(), 2, &raw mut out, &raw mut d), 0);
                assert_eq!(
                    (out.re.to_bits(), out.im.to_bits()),
                    (want.re.to_bits(), want.im.to_bits())
                );
                assert_eq!(d, RmMaterialsopticalErrorDetail::default());
                let saved = out;
                assert_eq!(call(0.0, rows.as_ptr(), 2, &raw mut out, &raw mut d), 257);
                assert_eq!(d.code, 257);
                assert_eq!(text(&d.field), "omega");
                assert_eq!(text(&d.reason), "must be finite and greater than 0");
                assert_eq!(call(0.0, rows.as_ptr(), 2, &raw mut out, null_mut()), 257);
                assert_eq!(call(0.0, rows.as_ptr(), 2, null_mut(), &raw mut d), 1795);
                assert_eq!(text(&d.field), "out");
                assert_eq!(text(&d.reason), "the pointer is null");
                assert_eq!(call(w, null(), 0, null_mut(), null_mut()), 1283);
                assert_eq!(
                    call(w, rows.as_ptr(), usize::MAX, &raw mut out, null_mut()),
                    1281
                );
                assert_eq!(out, saved);
                assert_eq!(size_of::<Z<$t>>(), 2 * size_of::<$t>());
                assert_eq!(offset_of!(Z<$t>, re), 0);
                assert_eq!(offset_of!(Z<$t>, im), size_of::<$t>());
            }
        };
    }
    fn text(chars: &[c_char]) -> String {
        let bytes = chars.iter().flat_map(|c| c.to_ne_bytes()).collect();
        let text = String::from_utf8(bytes).unwrap();
        text.trim_end_matches('\0').into()
    }
    boundary_test!(boundary_f64, f64, bb64, "../../tests/fixtures/values.tsv");
    boundary_test!(f32_bits, f32, bb32, "../../tests/fixtures/values_f32.tsv");
    trait Bits {
        fn bits(&self) -> Vec<u64>;
    }
    impl Bits for f64 {
        fn bits(&self) -> Vec<u64> {
            vec![self.to_bits()]
        }
    }
    impl Bits for f32 {
        fn bits(&self) -> Vec<u64> {
            vec![u64::from(self.to_bits())]
        }
    }
    impl<T: Bits> Bits for [T; 3] {
        fn bits(&self) -> Vec<u64> {
            self.iter().flat_map(Bits::bits).collect()
        }
    }
    fn fixture_args<T: core::str::FromStr>(src: &str, name: &str, error: bool) -> (Vec<T>, String)
    where
        T::Err: core::fmt::Debug,
    {
        let row = src
            .lines()
            .map(|l| l.split('\t').collect::<Vec<_>>())
            .find(|c| {
                c.first() == Some(&name)
                    && c.get(2).is_some_and(|e| {
                        if error {
                            e.starts_with("InvalidInput:")
                        } else {
                            *e == "-"
                        }
                    })
            })
            .unwrap();
        let args = row.get(1).unwrap().split(',').map(|s| s.parse().unwrap());
        let field = row.get(2).unwrap().split(':').nth(1).unwrap_or("");
        (args.collect(), field.to_string())
    }
    fn pair_rows<T: Copy>(s: &[T]) -> Vec<[T; 2]> {
        s.chunks_exact(2).map(|c| c.try_into().unwrap()).collect()
    }
    /// One check shared by all functions: core bits, error detail, null out, null detail.
    fn exercise<T, O>(
        src: &str,
        name: &str,
        out_pos: i32,
        init: O,
        evaluate_core: impl Fn(&[T]) -> Result<O, Error>,
        call: impl Fn(&[T], *mut O, *mut D) -> i32,
    ) where
        T: core::str::FromStr,
        T::Err: core::fmt::Debug,
        O: Bits + Copy + PartialEq + core::fmt::Debug,
    {
        let (a, _) = fixture_args::<T>(src, name, false);
        let want = evaluate_core(&a).unwrap();
        let mut out = init;
        let mut d = fault_of(&Error::NoValue { reason: "old" }, &[]).detail();
        assert_eq!(call(&a, &raw mut out, &raw mut d), 0);
        assert_eq!(out.bits(), want.bits());
        assert_eq!(d, D::default());
        let (e, field) = fixture_args::<T>(src, name, true);
        let Err(Error::InvalidInput { reason, .. }) = evaluate_core(&e) else {
            panic!("the error row must fail");
        };
        let mut out = init;
        let code = call(&e, &raw mut out, &raw mut d);
        assert_eq!((code & 255, d.code), (1, code));
        assert!(code >= 256);
        assert_eq!(
            (text(&d.field), text(&d.reason)),
            (field, reason.to_string())
        );
        assert_eq!(out, init);
        assert_eq!(call(&e, &raw mut out, null_mut()), code);
        let null_code = (out_pos + 1) * 256 + 3;
        assert_eq!(call(&a, null_mut(), &raw mut d), null_code);
        assert_eq!(
            (text(&d.field), text(&d.reason)),
            ("out".into(), "the pointer is null".into())
        );
        assert_eq!(call(&a, null_mut(), null_mut()), null_code);
        assert_eq!(out, init);
    }
    macro_rules! shape_c {
        (s2, $f:ident) => {
            |a: &[_], o, d| {
                let [x, y] = a.try_into().unwrap();
                // SAFETY: test buffers are live, aligned and disjoint.
                unsafe { $f(x, y, o, d) }
            }
        };
        (s3, $f:ident) => {
            |a: &[_], o, d| {
                let [x, y, z] = a.try_into().unwrap();
                // SAFETY: test buffers are live, aligned and disjoint.
                unsafe { $f(x, y, z, o, d) }
            }
        };
        (s4, $f:ident) => {
            |a: &[_], o, d| {
                let [x, y, z, w] = a.try_into().unwrap();
                // SAFETY: test buffers are live, aligned and disjoint.
                unsafe { $f(x, y, z, w, o, d) }
            }
        };
        (terms, $f:ident) => {
            |a: &[_], o, d| {
                let (h, r) = a.split_at(2);
                let v = pair_rows(r);
                // SAFETY: test buffers are live, aligned and disjoint.
                unsafe {
                    $f(
                        *h.first().unwrap(),
                        *h.last().unwrap(),
                        v.as_ptr(),
                        v.len(),
                        o,
                        d,
                    )
                }
            }
        };
        (arr4, $f:ident) => {
            |a: &[_], o, d| {
                let (h, r) = a.split_at(1);
                let c: &[_; 4] = r.try_into().unwrap();
                // SAFETY: test buffers are live, aligned and disjoint.
                unsafe { $f(*h.first().unwrap(), c, o, d) }
            }
        };
        (arr6, $f:ident) => {
            |a: &[_], o, d| {
                let (h, r) = a.split_at(1);
                let c: &[_; 6] = r.try_into().unwrap();
                // SAFETY: test buffers are live, aligned and disjoint.
                unsafe { $f(*h.first().unwrap(), c, o, d) }
            }
        };
    }
    macro_rules! shape_core {
        (s2, $f:path) => {
            |a: &[_]| {
                let [x, y] = a.try_into().unwrap();
                $f(x, y)
            }
        };
        (s3, $f:path) => {
            |a: &[_]| {
                let [x, y, z] = a.try_into().unwrap();
                $f(x, y, z)
            }
        };
        (s4, $f:path) => {
            |a: &[_]| {
                let [x, y, z, w] = a.try_into().unwrap();
                $f(x, y, z, w)
            }
        };
        (terms, $f:path) => {
            |a: &[_]| {
                let (h, r) = a.split_at(2);
                $f(*h.first().unwrap(), *h.last().unwrap(), &pair_rows(r))
            }
        };
        (arr4, $f:path) => {
            |a: &[_]| {
                let (h, r) = a.split_at(1);
                $f(*h.first().unwrap(), r.try_into().unwrap())
            }
        };
        (arr6, $f:path) => {
            |a: &[_]| {
                let (h, r) = a.split_at(1);
                $f(*h.first().unwrap(), r.try_into().unwrap())
            }
        };
    }
    macro_rules! case {
        ($name:ident, $core:path, $kind:ident, $pos:literal, $init:expr, $file:literal, $file32:literal, $c64:ident, $c32:ident) => {
            #[test]
            fn $name() {
                exercise::<f64, _>(
                    include_str!($file),
                    stringify!($name),
                    $pos,
                    $init,
                    shape_core!($kind, $core),
                    shape_c!($kind, $c64),
                );
                exercise::<f32, _>(
                    include_str!($file32),
                    stringify!($name),
                    $pos,
                    $init,
                    shape_core!($kind, $core),
                    shape_c!($kind, $c32),
                );
            }
        };
    }
    // Register each shape once; case! applies the same boundary checks to both float widths.
    macro_rules! values {
        ($($name:ident, $kind:ident, $pos:literal, $c64:ident, $c32:ident);+ $(;)?) => {
            $(case!($name, optical::$name, $kind, $pos, 17.0,
                "../../tests/fixtures/values.tsv", "../../tests/fixtures/values_f32.tsv",
                $c64, $c32);)+
        };
    }
    macro_rules! derivatives {
        ($module:ident, $file:literal, $file32:literal;
            $($name:ident, $kind:ident, $pos:literal, $c64:ident, $c32:ident);+ $(;)?) => {
            $(case!($name, optical::$module::$name, $kind, $pos, [17.0, 19.0, 23.0],
                $file, $file32, $c64, $c32);)+
        };
    }
    values! {
        cauchy, terms, 4, rm_materialsoptical_cauchy, rm_materialsoptical_cauchy_f32;
        conrady, s4, 4, rm_materialsoptical_conrady, rm_materialsoptical_conrady_f32;
        herzberger, arr6, 2, rm_materialsoptical_herzberger, rm_materialsoptical_herzberger_f32;
        group_index, s3, 3, rm_materialsoptical_group_index, rm_materialsoptical_group_index_f32;
        group_velocity_dispersion, s2, 2, rm_materialsoptical_group_velocity_dispersion, rm_materialsoptical_group_velocity_dispersion_f32;
        dispersion_parameter, s2, 2, rm_materialsoptical_dispersion_parameter, rm_materialsoptical_dispersion_parameter_f32;
        abbe_number, s3, 3, rm_materialsoptical_abbe_number, rm_materialsoptical_abbe_number_f32;
        gas, terms, 4, rm_materialsoptical_gas, rm_materialsoptical_gas_f32;
        retro, arr4, 2, rm_materialsoptical_retro, rm_materialsoptical_retro_f32;
        exotic, arr6, 2, rm_materialsoptical_exotic, rm_materialsoptical_exotic_f32;
    }
    derivatives! { cauchy, "../../tests/data/cauchy_derivatives.tsv", "../../tests/data/cauchy_derivatives_f32.tsv";
        cauchy_derivatives, terms, 4, rm_materialsoptical_cauchy_derivatives, rm_materialsoptical_cauchy_derivatives_f32;
        conrady_derivatives, s4, 4, rm_materialsoptical_conrady_derivatives, rm_materialsoptical_conrady_derivatives_f32;
        herzberger_derivatives, arr6, 2, rm_materialsoptical_herzberger_derivatives, rm_materialsoptical_herzberger_derivatives_f32;
    }
    derivatives! { forms, "../../tests/data/forms_derivatives.tsv", "../../tests/data/forms_derivatives_f32.tsv";
        gas_derivatives, terms, 4, rm_materialsoptical_gas_derivatives, rm_materialsoptical_gas_derivatives_f32;
        retro_derivatives, arr4, 2, rm_materialsoptical_retro_derivatives, rm_materialsoptical_retro_derivatives_f32;
        exotic_derivatives, arr6, 2, rm_materialsoptical_exotic_derivatives, rm_materialsoptical_exotic_derivatives_f32;
    }
    impl<T: Bits> Bits for Z<T> {
        fn bits(&self) -> Vec<u64> {
            self.re.bits().into_iter().chain(self.im.bits()).collect()
        }
    }
    macro_rules! optical_tests {
        ($t:ty, $file:literal, $units:literal; $($name:ident, $fun:ident, $shape:ident, $pos:literal);+ $(;)?) => {
            $(#[test] fn $name() { exercise::<$t, _>(&[include_str!($file), include_str!($units)].join("\n"), stringify!($name), $pos,
                Default::default(), optical_core!($shape, $name), optical_call!($shape, $fun));
                let a: Vec<$t> = vec![-1.0; $pos + usize::from(stringify!($shape) == "z1")];
                let err = optical_core!($shape, $name)(&a).unwrap_err();
                let mut out = Default::default();
                let mut d = D::default();
                assert_eq!(optical_call!($shape, $fun)(&a, &raw mut out, &raw mut d), 257);
                assert_eq!(d, fault_of(&err, &[&["eps", "n", "k", "lambda_um", "energy_ev", "alpha", "wavenumber_per_cm", "frequency_thz"]]).detail());
            })+
        };
    }
    macro_rules! optical_core {
        (s1, $f:ident) => {
            |a: &[_]| optical::optical::$f(*a.first().unwrap())
        };
        (s2, $f:ident) => {
            shape_core!(s2, optical::optical::$f)
        };
        (z2, $f:ident) => {
            |a: &[_]| shape_core!(s2, optical::optical::$f)(a).map(|z| Z { re: z.re, im: z.im })
        };
        (z1, $f:ident) => {
            |a: &[_]| {
                let [re, im] = a.try_into().unwrap();
                optical::optical::$f(optical::Complex { re, im }).map(|z| Z { re: z.re, im: z.im })
            }
        };
    }
    macro_rules! optical_call {
        (s1, $f:ident) => {
            |a: &[_], o, d| {
                // SAFETY: test buffers are live, aligned and disjoint.
                unsafe { $f(*a.first().unwrap(), o, d) }
            }
        };
        (s2, $f:ident) => {
            shape_c!(s2, $f)
        };
        (z2, $f:ident) => {
            shape_c!(s2, $f)
        };
        (z1, $f:ident) => {
            |a: &[_], o, d| {
                let [re, im] = a.try_into().unwrap();
                // SAFETY: test buffers are live, aligned and disjoint.
                unsafe { $f(Z { re, im }, o, d) }
            }
        };
    }
    macro_rules! loader_tests {
        ($test:ident, $t:ty, $formula:ident, $table:ident) => {
            mod $test {
                use super::*;
                fn formula(input: &str) {
                    let mut out = RmMaterialsopticalFormulaEntry::<$t> {
                        formula: 0,
                        range_um: [0.0; 2],
                        coefficients: [0.0; 17],
                        count: 0,
                        references: null(),
                        references_len: 0,
                    };
                    let saved = out;
                    let mut d = D::default();
                    let call = |p, n, o, d| {
                        // SAFETY: test buffers are live and disjoint; invalid lengths are rejected.
                        unsafe { $formula(p, n, o, d) }
                    };
                    let code = call(input.as_ptr(), input.len(), &raw mut out, &raw mut d);
                    match optical::loader::parse_formula::<$t>(input) {
                        Ok(want) => {
                            assert_eq!(code, 0);
                            assert_eq!((out.formula, out.count), (want.formula, want.count));
                            for (a, b) in out
                                .range_um
                                .iter()
                                .chain(&out.coefficients)
                                .zip(want.range_um.iter().chain(&want.coefficients))
                            {
                                assert_eq!(a.to_bits(), b.to_bits());
                            }
                            assert_eq!(
                                (out.references, out.references_len),
                                (want.references.as_ptr(), want.references.len())
                            );
                            assert_eq!(d, D::default());
                        }
                        Err(e) => {
                            assert_eq!(d, fault_of(&e, &[&["text"]]).detail());
                            assert_eq!(code, d.code);
                            assert_eq!(out, saved);
                        }
                    }
                    assert_eq!(
                        call(input.as_ptr(), input.len(), &raw mut out, null_mut()),
                        code
                    );
                    let saved = out;
                    assert_eq!(
                        call(input.as_ptr(), input.len(), null_mut(), &raw mut d),
                        771
                    );
                    assert_eq!(
                        (text(&d.field), text(&d.reason)),
                        ("out".into(), "the pointer is null".into())
                    );
                    assert_eq!(call(null(), 0, &raw mut out, null_mut()), 259);
                    assert_eq!(
                        call(input.as_ptr(), usize::MAX, &raw mut out, null_mut()),
                        257
                    );
                    assert_eq!(call([255_u8].as_ptr(), 1, &raw mut out, null_mut()), 257);
                    assert_eq!(out, saved);
                }
                fn table(input: &str, capacity: usize) {
                    let mut out = vec![[<$t>::from(17_u8); 3]; capacity];
                    let saved = out.clone();
                    let mut want = saved.clone();
                    let mut written = usize::MAX;
                    let mut d = D::default();
                    let call = |p, n, o, len, w, d| {
                        // SAFETY: test buffers are live and disjoint; invalid lengths are rejected.
                        unsafe { $table(p, n, o, len, w, d) }
                    };
                    let invoke = |out: &mut Vec<[$t; 3]>, w, d| {
                        call(
                            input.as_ptr(),
                            input.len(),
                            out.as_mut_ptr(),
                            capacity,
                            w,
                            d,
                        )
                    };
                    let code = invoke(&mut out, &raw mut written, &raw mut d);
                    match optical::loader::parse_tabulated::<$t>(input, &mut want) {
                        Ok(n) => {
                            assert_eq!((code, written), (0, n));
                            assert_eq!(d, D::default());
                            for (a, b) in out.iter().flatten().zip(want.iter().flatten()) {
                                assert_eq!(a.to_bits(), b.to_bits());
                            }
                        }
                        Err(e) => {
                            assert_eq!(d, fault_of(&e, &[&["text"], &[], &["out"]]).detail());
                            assert_eq!(code, d.code);
                            assert_eq!(written, usize::MAX);
                            assert_eq!(out, saved);
                        }
                    }
                    assert_eq!(invoke(&mut out, &raw mut written, null_mut()), code);
                    let saved = out.clone();
                    let count = written;
                    assert_eq!(
                        call(
                            input.as_ptr(),
                            input.len(),
                            null_mut(),
                            capacity,
                            &raw mut written,
                            &raw mut d
                        ),
                        771
                    );
                    assert_eq!(
                        (text(&d.field), text(&d.reason)),
                        ("out".into(), "the pointer is null".into())
                    );
                    assert_eq!(invoke(&mut out, null_mut(), &raw mut d), 1283);
                    assert_eq!(text(&d.field), "written");
                    assert_eq!(
                        call(
                            input.as_ptr(),
                            input.len(),
                            out.as_mut_ptr(),
                            usize::MAX,
                            &raw mut written,
                            null_mut()
                        ),
                        769
                    );
                    assert_eq!((out, written), (saved, count));
                }
                #[test]
                fn fixtures_and_layout() {
                    type F = RmMaterialsopticalFormulaEntry<$t>;
                    for row in include_str!("../../tests/fixtures/exact.tsv").lines() {
                        let mut columns = row.split('\t');
                        let name = columns.next().unwrap();
                        if !matches!(name, "parse_formula" | "parse_tabulated") {
                            continue;
                        }
                        let args = columns.next().unwrap();
                        let (capacity, escaped) = if name == "parse_tabulated" {
                            let (n, s) = args.split_once(',').unwrap();
                            (n.parse::<usize>().unwrap(), s)
                        } else {
                            (0, args)
                        };
                        let input = escaped
                            .replace("\\n", "\n")
                            .replace("\\r", "\r")
                            .replace("\\t", "\t")
                            .replace("\\\\", "\\");
                        if name == "parse_formula" {
                            formula(&input);
                        } else {
                            table(&input, capacity);
                        }
                    }
                    let float = size_of::<$t>();
                    assert_eq!(offset_of!(F, formula), 0);
                    assert_eq!(offset_of!(F, range_um), float);
                    assert_eq!(offset_of!(F, coefficients), 3 * float);
                    let count = (20 * float).next_multiple_of(core::mem::align_of::<usize>());
                    assert_eq!(offset_of!(F, count), count);
                    assert_eq!(offset_of!(F, references), count + size_of::<usize>());
                    assert_eq!(
                        offset_of!(F, references_len),
                        count + 2 * size_of::<usize>()
                    );
                    assert_eq!(size_of::<F>(), count + 3 * size_of::<usize>());
                }
            }
        };
    }
    loader_tests!(
        loader_f64,
        f64,
        rm_materialsoptical_parse_formula,
        rm_materialsoptical_parse_tabulated
    );
    loader_tests!(
        loader_f32,
        f32,
        rm_materialsoptical_parse_formula_f32,
        rm_materialsoptical_parse_tabulated_f32
    );
    mod optical_f64 {
        use super::*;
        optical_tests!(f64, "../../tests/fixtures/values.tsv", "../../tests/data/optical_units.tsv";
            nk_from_permittivity, rm_materialsoptical_nk_from_permittivity, z1, 1;
            permittivity_from_nk, rm_materialsoptical_permittivity_from_nk, z2, 2;
            absorption_coefficient, rm_materialsoptical_absorption_coefficient, s2, 2;
            photon_energy_ev, rm_materialsoptical_photon_energy_ev, s1, 1;
            wavelength_um, rm_materialsoptical_wavelength_um, s1, 1;
            extinction_coefficient, rm_materialsoptical_extinction_coefficient, s2, 2;
            wavenumber_per_cm, rm_materialsoptical_wavenumber_per_cm, s1, 1;
            wavelength_from_wavenumber_um, rm_materialsoptical_wavelength_from_wavenumber_um, s1, 1;
            frequency_thz, rm_materialsoptical_frequency_thz, s1, 1;
            wavelength_from_frequency_um, rm_materialsoptical_wavelength_from_frequency_um, s1, 1;
        );
    }
    mod optical_f32 {
        use super::*;
        optical_tests!(f32, "../../tests/fixtures/values_f32.tsv", "../../tests/data/optical_units_f32.tsv";
            nk_from_permittivity, rm_materialsoptical_nk_from_permittivity_f32, z1, 1;
            permittivity_from_nk, rm_materialsoptical_permittivity_from_nk_f32, z2, 2;
            absorption_coefficient, rm_materialsoptical_absorption_coefficient_f32, s2, 2;
            photon_energy_ev, rm_materialsoptical_photon_energy_ev_f32, s1, 1;
            wavelength_um, rm_materialsoptical_wavelength_um_f32, s1, 1;
            extinction_coefficient, rm_materialsoptical_extinction_coefficient_f32, s2, 2;
            wavenumber_per_cm, rm_materialsoptical_wavenumber_per_cm_f32, s1, 1;
            wavelength_from_wavenumber_um, rm_materialsoptical_wavelength_from_wavenumber_um_f32, s1, 1;
            frequency_thz, rm_materialsoptical_frequency_thz_f32, s1, 1;
            wavelength_from_frequency_um, rm_materialsoptical_wavelength_from_frequency_um_f32, s1, 1;
        );
    }
    #[test]
    fn layouts_of_new_outputs() {
        assert_eq!(size_of::<[f64; 3]>(), 24);
        assert_eq!(size_of::<[f32; 3]>(), 12);
        assert_eq!(size_of::<[[f64; 2]; 2]>(), 4 * size_of::<f64>());
    }
    #[test]
    fn detail_layout_and_mapping() {
        assert_eq!(size_of::<RmMaterialsopticalErrorDetail>(), 208);
        assert_eq!(
            [
                offset_of!(D, code),
                offset_of!(D, set),
                offset_of!(D, expected),
                offset_of!(D, found),
                offset_of!(D, index),
                offset_of!(D, expected_value),
                offset_of!(D, found_value),
                offset_of!(D, field),
                offset_of!(D, reason)
            ],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
        let e = Error::InvalidInput {
            name: "alias",
            reason: "bad",
        };
        assert_eq!(error_code(&e, &[&[], &["x", "alias"]]), 513);
        assert_eq!(error_code(&e, &[]), 1);
        assert_eq!(error_code(&Error::NoValue { reason: "pole" }, &[]), 2);
        let d = Fault {
            code: 1,
            field: "é".repeat(20).leak(),
            reason: "é".repeat(80).leak(),
        }
        .detail();
        assert_eq!((text(&d.field).len(), text(&d.reason).len()), (30, 126));
        assert_eq!((d.field.last(), d.reason.last()), (Some(&0), Some(&0)));
    }

    // Given fixture inputs, each precision preserves core bits and boundary failures.
    macro_rules! model_case {
        ($name:ident, $t:ty, $src:expr, $params:expr, $f:ident, $pos:literal, $init:expr, $a:ident, $o:ident, $d:ident, [$($setup:tt)*], $core:expr, $call:expr) => {
            #[test] fn $name() {
                exercise::<$t,_>($src, stringify!($name), $pos, $init,
                    |$a: &[$t]| { $($setup)* $core },
                    |$a: &[$t], $o, $d| { $($setup)*
                        // SAFETY: live aligned buffers are disjoint; null outputs are checked by the export.
                        unsafe { $call }
                    });
                let ($a, _) = fixture_args::<$t>($src, stringify!($name), true);
                let $a = $a.as_slice();
                $($setup)*
                let error = $core.unwrap_err();
                let mut output = $init;
                let $o = &raw mut output;
                let mut detail = D::default();
                let $d = &raw mut detail;
                // SAFETY: live aligned buffers are disjoint.
                let code = unsafe { $call };
                let params: &[&[&str]] = $params;
                assert_eq!((code, detail), (error_code(&error, params), fault_of(&error, params).detail()));
            }
        };
    }
    mod models_f64 {
        use super::*;
        model_case!(drude, f64, include_str!("../../tests/fixtures/values.tsv"), &[&["omega"], &["eps_inf"], &["omega_p"], &["gamma"]], rm_materialsoptical_drude, 4, Z::default(), a, o, d, [let [w,e,p,g] = a.try_into().unwrap();], optical::oscillator::drude(w,e,p,g).map(Z::from), rm_materialsoptical_drude(w,e,p,g,o,d));
        model_case!(lorentz, f64, include_str!("../../tests/fixtures/values.tsv"), &[&["omega"], &["eps_inf"], &["oscillators"]], rm_materialsoptical_lorentz, 4, Z::default(), a, o, d, [let (h,r)=a.split_at(2); let rows: Vec<[_;3]>=r.chunks_exact(3).map(|r| r.try_into().unwrap()).collect();], optical::oscillator::lorentz(*h.first().unwrap(),*h.get(1).unwrap(),&rows).map(Z::from), rm_materialsoptical_lorentz(*h.first().unwrap(),*h.get(1).unwrap(),rows.as_ptr(),rows.len(),o,d));
        model_case!(drude_lorentz, f64, include_str!("../../tests/fixtures/values.tsv"), &[&["omega"], &["omega_p"], &["f0"], &["gamma0"], &["oscillators"]], rm_materialsoptical_drude_lorentz, 6, Z::default(), a, o, d, [let (h,r)=a.split_at(4); let rows: Vec<[_;3]>=r.chunks_exact(3).map(|r| r.try_into().unwrap()).collect();], optical::oscillator::drude_lorentz(*h.first().unwrap(),*h.get(1).unwrap(),*h.get(2).unwrap(),*h.get(3).unwrap(),&rows).map(Z::from), rm_materialsoptical_drude_lorentz(*h.first().unwrap(),*h.get(1).unwrap(),*h.get(2).unwrap(),*h.get(3).unwrap(),rows.as_ptr(),rows.len(),o,d));
        model_case!(tauc_lorentz, f64, include_str!("../../tests/data/tauc_lorentz.tsv"), &[&["energy"], &["eps_inf"], &["a"], &["e0"], &["c"], &["eg"]], rm_materialsoptical_tauc_lorentz, 6, Z::default(), a, o, d, [let [e,i,a,b,c,g]=a.try_into().unwrap();], optical::oscillator::tauc_lorentz(e,i,a,b,c,g).map(Z::from), rm_materialsoptical_tauc_lorentz(e,i,a,b,c,g,o,d));
        model_case!(evaluate, f64, include_str!("../../tests/fixtures/values.tsv"), &[&["formula"], &["coefficients"], &[], &["lambda"]], rm_materialsoptical_evaluate, 4, 17.0, a, o, d, [let (h,r)=a.split_at(2); let n=h.first().unwrap().to_string().parse::<u8>().unwrap();], optical::formula::evaluate(n,r,*h.get(1).unwrap()), rm_materialsoptical_evaluate(n,r.as_ptr(),r.len(),*h.get(1).unwrap(),o,d));
        model_case!(interpolate_nk, f64, include_str!("../../tests/fixtures/values.tsv"), &[&["lambda"], &["table"]], rm_materialsoptical_interpolate_nk, 3, Z::default(), a, o, d, [let (h,r)=a.split_at(1); let rows: Vec<[_;3]>=r.chunks_exact(3).map(|r| r.try_into().unwrap()).collect();], optical::tabulated::interpolate_nk(*h.first().unwrap(),&rows).map(Z::from), rm_materialsoptical_interpolate_nk(*h.first().unwrap(),rows.as_ptr(),rows.len(),o,d));
        model_case!(kk_eps1, f64, include_str!("../../tests/data/kk_table.tsv"), &[&["energy"], &["eps_inf"], &["table"]], rm_materialsoptical_kk_eps1, 4, 17.0, a, o, d, [let (h,r)=a.split_at(2); let rows=pair_rows(r);], optical::tabulated::kk_eps1(*h.first().unwrap(),*h.get(1).unwrap(),&rows), rm_materialsoptical_kk_eps1(*h.first().unwrap(),*h.get(1).unwrap(),rows.as_ptr(),rows.len(),o,d));
        model_case!(polynomial, f64, include_str!("../../tests/fixtures/values.tsv"), &[&["lambda"], &["a"], &["terms"]], rm_materialsoptical_polynomial, 4, 17.0, a, o, d, [let (h,r)=a.split_at(2); let rows=pair_rows(r);], optical::polynomial::polynomial(*h.first().unwrap(),*h.get(1).unwrap(),&rows), rm_materialsoptical_polynomial(*h.first().unwrap(),*h.get(1).unwrap(),rows.as_ptr(),rows.len(),o,d));
        model_case!(polynomial_derivatives, f64, include_str!("../../tests/data/polynomial_derivatives.tsv"), &[&["lambda"], &["a"], &["terms"]], rm_materialsoptical_polynomial_derivatives, 4, [17.0;3], a, o, d, [let (h,r)=a.split_at(2); let rows=pair_rows(r);], optical::polynomial::polynomial_derivatives(*h.first().unwrap(),*h.get(1).unwrap(),&rows), rm_materialsoptical_polynomial_derivatives(*h.first().unwrap(),*h.get(1).unwrap(),rows.as_ptr(),rows.len(),o,d));
        model_case!(sellmeier, f64, include_str!("../../tests/fixtures/values.tsv"), &[&["lambda"], &["a"], &["terms"]], rm_materialsoptical_sellmeier, 4, 17.0, a, o, d, [let (h,r)=a.split_at(2); let rows=pair_rows(r);], optical::sellmeier::sellmeier(*h.first().unwrap(),*h.get(1).unwrap(),&rows), rm_materialsoptical_sellmeier(*h.first().unwrap(),*h.get(1).unwrap(),rows.as_ptr(),rows.len(),o,d));
        model_case!(sellmeier2, f64, include_str!("../../tests/fixtures/values.tsv"), &[&["lambda"], &["a"], &["terms"]], rm_materialsoptical_sellmeier2, 4, 17.0, a, o, d, [let (h,r)=a.split_at(2); let rows=pair_rows(r);], optical::sellmeier::sellmeier2(*h.first().unwrap(),*h.get(1).unwrap(),&rows), rm_materialsoptical_sellmeier2(*h.first().unwrap(),*h.get(1).unwrap(),rows.as_ptr(),rows.len(),o,d));
        model_case!(sellmeier_derivatives, f64, include_str!("../../tests/fixtures/values.tsv"), &[&["lambda"], &["a"], &["terms"]], rm_materialsoptical_sellmeier_derivatives, 4, [17.0;3], a, o, d, [let (h,r)=a.split_at(2); let rows=pair_rows(r);], optical::sellmeier::sellmeier_derivatives(*h.first().unwrap(),*h.get(1).unwrap(),&rows), rm_materialsoptical_sellmeier_derivatives(*h.first().unwrap(),*h.get(1).unwrap(),rows.as_ptr(),rows.len(),o,d));
        model_case!(formula4, f64, include_str!("../../tests/fixtures/values.tsv"), &[&["lambda"], &["c"]], rm_materialsoptical_formula4, 2, 17.0, a, o, d, [let (h,r)=a.split_at(1); let c: &[_;17]=r.try_into().unwrap();], optical::polynomial::formula4(*h.first().unwrap(),c), rm_materialsoptical_formula4(*h.first().unwrap(),c,o,d));
        model_case!(formula4_derivatives, f64, include_str!("../../tests/data/polynomial_derivatives.tsv"), &[&["lambda"], &["c"]], rm_materialsoptical_formula4_derivatives, 2, [17.0;3], a, o, d, [let (h,r)=a.split_at(1); let c: &[_;17]=r.try_into().unwrap();], optical::polynomial::formula4_derivatives(*h.first().unwrap(),c), rm_materialsoptical_formula4_derivatives(*h.first().unwrap(),c,o,d));
    }
    mod models_f32 {
        use super::*;
        model_case!(drude, f32, include_str!("../../tests/fixtures/values_f32.tsv"), &[&["omega"], &["eps_inf"], &["omega_p"], &["gamma"]], rm_materialsoptical_drude_f32, 4, Z::default(), a, o, d, [let [w,e,p,g] = a.try_into().unwrap();], optical::oscillator::drude(w,e,p,g).map(Z::from), rm_materialsoptical_drude_f32(w,e,p,g,o,d));
        model_case!(lorentz, f32, include_str!("../../tests/fixtures/values_f32.tsv"), &[&["omega"], &["eps_inf"], &["oscillators"]], rm_materialsoptical_lorentz_f32, 4, Z::default(), a, o, d, [let (h,r)=a.split_at(2); let rows: Vec<[_;3]>=r.chunks_exact(3).map(|r| r.try_into().unwrap()).collect();], optical::oscillator::lorentz(*h.first().unwrap(),*h.get(1).unwrap(),&rows).map(Z::from), rm_materialsoptical_lorentz_f32(*h.first().unwrap(),*h.get(1).unwrap(),rows.as_ptr(),rows.len(),o,d));
        model_case!(drude_lorentz, f32, include_str!("../../tests/fixtures/values_f32.tsv"), &[&["omega"], &["omega_p"], &["f0"], &["gamma0"], &["oscillators"]], rm_materialsoptical_drude_lorentz_f32, 6, Z::default(), a, o, d, [let (h,r)=a.split_at(4); let rows: Vec<[_;3]>=r.chunks_exact(3).map(|r| r.try_into().unwrap()).collect();], optical::oscillator::drude_lorentz(*h.first().unwrap(),*h.get(1).unwrap(),*h.get(2).unwrap(),*h.get(3).unwrap(),&rows).map(Z::from), rm_materialsoptical_drude_lorentz_f32(*h.first().unwrap(),*h.get(1).unwrap(),*h.get(2).unwrap(),*h.get(3).unwrap(),rows.as_ptr(),rows.len(),o,d));
        model_case!(tauc_lorentz, f32, include_str!("../../tests/data/tauc_lorentz_f32.tsv"), &[&["energy"], &["eps_inf"], &["a"], &["e0"], &["c"], &["eg"]], rm_materialsoptical_tauc_lorentz_f32, 6, Z::default(), a, o, d, [let [e,i,a,b,c,g]=a.try_into().unwrap();], optical::oscillator::tauc_lorentz(e,i,a,b,c,g).map(Z::from), rm_materialsoptical_tauc_lorentz_f32(e,i,a,b,c,g,o,d));
        model_case!(evaluate, f32, include_str!("../../tests/fixtures/values_f32.tsv"), &[&["formula"], &["coefficients"], &[], &["lambda"]], rm_materialsoptical_evaluate_f32, 4, 17.0, a, o, d, [let (h,r)=a.split_at(2); let n=h.first().unwrap().to_string().parse::<u8>().unwrap();], optical::formula::evaluate(n,r,*h.get(1).unwrap()), rm_materialsoptical_evaluate_f32(n,r.as_ptr(),r.len(),*h.get(1).unwrap(),o,d));
        model_case!(interpolate_nk, f32, include_str!("../../tests/fixtures/values_f32.tsv"), &[&["lambda"], &["table"]], rm_materialsoptical_interpolate_nk_f32, 3, Z::default(), a, o, d, [let (h,r)=a.split_at(1); let rows: Vec<[_;3]>=r.chunks_exact(3).map(|r| r.try_into().unwrap()).collect();], optical::tabulated::interpolate_nk(*h.first().unwrap(),&rows).map(Z::from), rm_materialsoptical_interpolate_nk_f32(*h.first().unwrap(),rows.as_ptr(),rows.len(),o,d));
        model_case!(kk_eps1, f32, include_str!("../../tests/data/kk_table_f32.tsv"), &[&["energy"], &["eps_inf"], &["table"]], rm_materialsoptical_kk_eps1_f32, 4, 17.0, a, o, d, [let (h,r)=a.split_at(2); let rows=pair_rows(r);], optical::tabulated::kk_eps1(*h.first().unwrap(),*h.get(1).unwrap(),&rows), rm_materialsoptical_kk_eps1_f32(*h.first().unwrap(),*h.get(1).unwrap(),rows.as_ptr(),rows.len(),o,d));
        model_case!(polynomial, f32, include_str!("../../tests/fixtures/values_f32.tsv"), &[&["lambda"], &["a"], &["terms"]], rm_materialsoptical_polynomial_f32, 4, 17.0, a, o, d, [let (h,r)=a.split_at(2); let rows=pair_rows(r);], optical::polynomial::polynomial(*h.first().unwrap(),*h.get(1).unwrap(),&rows), rm_materialsoptical_polynomial_f32(*h.first().unwrap(),*h.get(1).unwrap(),rows.as_ptr(),rows.len(),o,d));
        model_case!(polynomial_derivatives, f32, include_str!("../../tests/data/polynomial_derivatives_f32.tsv"), &[&["lambda"], &["a"], &["terms"]], rm_materialsoptical_polynomial_derivatives_f32, 4, [17.0;3], a, o, d, [let (h,r)=a.split_at(2); let rows=pair_rows(r);], optical::polynomial::polynomial_derivatives(*h.first().unwrap(),*h.get(1).unwrap(),&rows), rm_materialsoptical_polynomial_derivatives_f32(*h.first().unwrap(),*h.get(1).unwrap(),rows.as_ptr(),rows.len(),o,d));
        model_case!(sellmeier, f32, include_str!("../../tests/fixtures/values_f32.tsv"), &[&["lambda"], &["a"], &["terms"]], rm_materialsoptical_sellmeier_f32, 4, 17.0, a, o, d, [let (h,r)=a.split_at(2); let rows=pair_rows(r);], optical::sellmeier::sellmeier(*h.first().unwrap(),*h.get(1).unwrap(),&rows), rm_materialsoptical_sellmeier_f32(*h.first().unwrap(),*h.get(1).unwrap(),rows.as_ptr(),rows.len(),o,d));
        model_case!(sellmeier2, f32, include_str!("../../tests/fixtures/values_f32.tsv"), &[&["lambda"], &["a"], &["terms"]], rm_materialsoptical_sellmeier2_f32, 4, 17.0, a, o, d, [let (h,r)=a.split_at(2); let rows=pair_rows(r);], optical::sellmeier::sellmeier2(*h.first().unwrap(),*h.get(1).unwrap(),&rows), rm_materialsoptical_sellmeier2_f32(*h.first().unwrap(),*h.get(1).unwrap(),rows.as_ptr(),rows.len(),o,d));
        model_case!(sellmeier_derivatives, f32, include_str!("../../tests/fixtures/values_f32.tsv"), &[&["lambda"], &["a"], &["terms"]], rm_materialsoptical_sellmeier_derivatives_f32, 4, [17.0;3], a, o, d, [let (h,r)=a.split_at(2); let rows=pair_rows(r);], optical::sellmeier::sellmeier_derivatives(*h.first().unwrap(),*h.get(1).unwrap(),&rows), rm_materialsoptical_sellmeier_derivatives_f32(*h.first().unwrap(),*h.get(1).unwrap(),rows.as_ptr(),rows.len(),o,d));
        model_case!(formula4, f32, include_str!("../../tests/fixtures/values_f32.tsv"), &[&["lambda"], &["c"]], rm_materialsoptical_formula4_f32, 2, 17.0, a, o, d, [let (h,r)=a.split_at(1); let c: &[_;17]=r.try_into().unwrap();], optical::polynomial::formula4(*h.first().unwrap(),c), rm_materialsoptical_formula4_f32(*h.first().unwrap(),c,o,d));
        model_case!(formula4_derivatives, f32, include_str!("../../tests/data/polynomial_derivatives_f32.tsv"), &[&["lambda"], &["c"]], rm_materialsoptical_formula4_derivatives_f32, 2, [17.0;3], a, o, d, [let (h,r)=a.split_at(1); let c: &[_;17]=r.try_into().unwrap();], optical::polynomial::formula4_derivatives(*h.first().unwrap(),c), rm_materialsoptical_formula4_derivatives_f32(*h.first().unwrap(),c,o,d));
    }

    fn null_output<T>(position: i32, call: impl Fn(*mut T, *mut D) -> i32) {
        let code = (position + 1) * 256 + 3;
        let mut d = D::default();
        assert_eq!(call(null_mut(), &raw mut d), code);
        assert_eq!(
            d,
            Fault {
                code,
                field: "out",
                reason: "the pointer is null"
            }
            .detail()
        );
        assert_eq!(call(null_mut(), null_mut()), code);
    }
    /// Slice of `n` readable items at `p`; a zero length gives an empty slice even for a null pointer.
    fn slice_of<'a, T>(p: *const T, n: usize) -> &'a [T] {
        if n == 0 {
            return &[];
        }
        // SAFETY: test records point at live storage of `n` items.
        unsafe { core::slice::from_raw_parts(p, n) }
    }
    /// Compares record contents: the bytes and numbers behind each pointer, not the addresses.
    fn same_material(a: &RmMaterialsopticalMaterial, b: &RmMaterialsopticalMaterial) -> bool {
        slice_of(a.name, a.name_len) == slice_of(b.name, b.name_len)
            && a.formula == b.formula
            && slice_of(a.coefficients, a.coefficients_len)
                .iter()
                .map(|x| x.to_bits())
                .eq(slice_of(b.coefficients, b.coefficients_len)
                    .iter()
                    .map(|x| x.to_bits()))
            && a.coefficients_len == b.coefficients_len
            && a.range_um.map(f64::to_bits) == b.range_um.map(f64::to_bits)
            && slice_of(a.references, a.references_len) == slice_of(b.references, b.references_len)
    }
    fn same_optional(
        a: &RmMaterialsopticalOptionalMaterial,
        b: &RmMaterialsopticalOptionalMaterial,
    ) -> bool {
        a.present == b.present && (a.present == 0 || same_material(&a.value, &b.value))
    }
    #[test]
    fn material_contents_compare() {
        let rec = |name: &[u8], coeffs: &[f64], refs: &[u8]| RmMaterialsopticalMaterial {
            name: name.as_ptr(),
            name_len: name.len(),
            formula: 2,
            coefficients: coeffs.as_ptr(),
            coefficients_len: coeffs.len(),
            range_um: [0.4, 0.7],
            references: refs.as_ptr(),
            references_len: refs.len(),
        };
        let (n1, c1, r1) = (*b"Glass", [1.5, 0.25], *b"ref");
        let (n2, c2, r2) = (*b"Glass", [1.5, 0.25], *b"ref");
        let a = rec(&n1, &c1, &r1);
        let b = rec(&n2, &c2, &r2);
        assert_ne!(a.name, b.name);
        assert_ne!(a.coefficients, b.coefficients);
        assert!(same_material(&a, &b));
        assert!(same_optional(
            &RmMaterialsopticalOptionalMaterial {
                value: a,
                present: 1
            },
            &RmMaterialsopticalOptionalMaterial {
                value: b,
                present: 1
            },
        ));
        let mut n3 = n2;
        n3[0] = b'X';
        assert!(!same_material(&a, &rec(&n3, &c2, &r2)));
        assert!(!same_material(&a, &rec(&n2, &c2, b"rex")));
        assert!(!same_optional(
            &RmMaterialsopticalOptionalMaterial {
                value: a,
                present: 1
            },
            &RmMaterialsopticalOptionalMaterial {
                value: a,
                present: 0
            },
        ));
    }
    macro_rules! material_tests {
        ($test:ident, $t:ty, $src:literal, $material:ident, $find:ident, $index:ident) => {
            #[test]
            fn $test() {
                let mut out = RmMaterialsopticalOptionalMaterial::default();
                let mut d = D::default();
                let row = include_str!($src)
                    .lines()
                    .find(|r| {
                        r.starts_with("refractive_index\t") && r.split('\t').nth(2) == Some("-")
                    })
                    .unwrap();
                let mut args = row.split('\t').nth(1).unwrap().split(',');
                let i: usize = args.next().unwrap().parse().unwrap();
                let lambda: $t = args.next().unwrap().parse().unwrap();
                let m = optical::materials::material(i).unwrap();
                let lookup = |i, o, d| {
                    // SAFETY: live aligned buffers are disjoint; null out is checked.
                    unsafe { $material(i, o, d) }
                };
                assert_eq!(lookup(i, &raw mut out, &raw mut d), 0);
                assert!(same_optional(
                    &out,
                    &RmMaterialsopticalOptionalMaterial {
                        value: m.into(),
                        present: 1
                    }
                ));
                assert_eq!(
                    out.value.range_um.map(f64::to_bits),
                    m.range_um.map(f64::to_bits)
                );
                assert_eq!(d, D::default());
                let find = |name: &[u8], o, d| {
                    // SAFETY: live aligned buffers are disjoint; name bytes remain readable.
                    unsafe { $find(name.as_ptr(), name.len(), o, d) }
                };
                assert_eq!(find(m.name.as_bytes(), &raw mut out, &raw mut d), 0);
                assert!(same_material(
                    &out.value,
                    &RmMaterialsopticalMaterial::from(m)
                ));
                let saved = out;
                let value = |w, o, d| {
                    // SAFETY: the record borrows static core storage; outputs are disjoint.
                    unsafe { $index(&raw const saved.value, w, o, d) }
                };
                let mut n: $t = 17.0;
                assert_eq!(value(lambda, &raw mut n, &raw mut d), 0);
                assert_eq!(
                    n.to_bits(),
                    optical::materials::refractive_index(m, lambda)
                        .unwrap()
                        .to_bits()
                );
                let old = n;
                assert_eq!(value(-1.0, &raw mut n, &raw mut d), 513);
                let err =
                    optical::materials::refractive_index(m, <$t as optical::Float>::from_f64(-1.0))
                        .unwrap_err();
                assert_eq!(d, fault_of(&err, &[&["material"], &["lambda_um"]]).detail());
                assert_eq!(value(-1.0, &raw mut n, null_mut()), 513);
                assert_eq!(n.to_bits(), old.to_bits());
                null_output::<$t>(2, |o, d| value(lambda, o, d));
                null_output::<RmMaterialsopticalOptionalMaterial>(1, |o, d| lookup(i, o, d));
                null_output::<RmMaterialsopticalOptionalMaterial>(2, |o, d| {
                    find(m.name.as_bytes(), o, d)
                });
                assert_eq!(find(&[255], &raw mut out, &raw mut d), 1);
                assert_eq!(
                    d,
                    Fault {
                        code: 1,
                        field: "text",
                        reason: "must be valid UTF-8"
                    }
                    .detail()
                );
                assert!(same_optional(&out, &saved));
                assert_eq!(find(&[255], &raw mut out, null_mut()), 1);
                assert_eq!(lookup(usize::MAX, &raw mut out, &raw mut d), 0);
                assert_eq!(out, RmMaterialsopticalOptionalMaterial::default());
                assert_eq!(find(b"absent", &raw mut out, &raw mut d), 0);
                assert_eq!(out, RmMaterialsopticalOptionalMaterial::default());
            }
        };
    }
    material_tests! { materials64, f64, "../../tests/fixtures/values.tsv", rm_materialsoptical_material, rm_materialsoptical_find, rm_materialsoptical_refractive_index }
    material_tests! { materials32, f32, "../../tests/fixtures/values_f32.tsv", rm_materialsoptical_material_f32, rm_materialsoptical_find_f32, rm_materialsoptical_refractive_index_f32 }
    #[test]
    fn material_layouts() {
        type M = RmMaterialsopticalMaterial;
        type O = RmMaterialsopticalOptionalMaterial;
        assert_eq!(size_of::<M>(), 72);
        assert_eq!(offset_of!(M, name), 0);
        assert_eq!(offset_of!(M, name_len), 8);
        assert_eq!(offset_of!(M, formula), 16);
        assert_eq!(offset_of!(M, coefficients), 24);
        assert_eq!(offset_of!(M, coefficients_len), 32);
        assert_eq!(offset_of!(M, range_um), 40);
        assert_eq!(offset_of!(M, references), 56);
        assert_eq!(offset_of!(M, references_len), 64);
        assert_eq!(size_of::<O>(), 80);
        assert_eq!(offset_of!(O, value), 0);
        assert_eq!(offset_of!(O, present), 72);
    }
}

/// Measured (`_u`) exports.
pub mod measured;
/// Generated `_ratio` and `_i64` exports.
#[rustfmt::skip]
pub mod number_forms;
/// Correlated uncertainty propagation exports.
pub mod propagate;
