//! Stateless C boundary for optical material models. Frequencies use one common unit.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use core::mem::size_of_val;
use ricemath_materials_optical::Error;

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
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMaterialsopticalComplex<T> {
    /// Real component.
    pub re: T,
    /// Imaginary component.
    pub im: T,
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
    match *e {
        Error::InvalidInput { name, reason } => Fault {
            code: positioned(
                RM_MATERIALSOPTICAL_INVALID_INPUT,
                params.iter().position(|p| p.contains(&name)),
            ),
            field: name,
            reason,
        },
        Error::NoValue { reason } => Fault {
            code: RM_MATERIALSOPTICAL_NO_VALUE,
            field: "",
            reason,
        },
        _ => Fault {
            code: RM_MATERIALSOPTICAL_UNKNOWN_ERROR,
            field: "",
            reason: "unknown error",
        },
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
macro_rules! abi {
    (real, $t:ty) => { $t }; (rows4, $t:ty) => { *const [$t; 4] }; (len, $t:ty) => { usize }; (complex, $t:ty) => { *mut RmMaterialsopticalComplex<$t> };
}
macro_rules! null {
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

export!("Brendel-Bormann permittivity; all frequencies use one common unit.", rm_materialsoptical_brendel_bormann, rm_materialsoptical_brendel_bormann_f32,
(omega: real, omega_p: real, f0: real, gamma0: real, oscillators: rows4, oscillators_len: len, out: complex),
|omega, omega_p, f0, gamma0, oscillators, oscillators_len, out| {
    if oscillators_len > isize::MAX.unsigned_abs() / size_of_val(&[omega; 4]) {
        return Err(Error::InvalidInput { name: "oscillators", reason: "the slice length exceeds isize::MAX bytes" });
    }
    // SAFETY: run checked null; length bound was checked and caller guarantees readable aligned rows.
    let rows = unsafe { core::slice::from_raw_parts(oscillators, oscillators_len) };
    ricemath_materials_optical::brendel_bormann(omega, omega_p, f0, gamma0, rows)
        .map(|z| (out, RmMaterialsopticalComplex { re: z.re, im: z.im }))
});

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use core::ptr::{null, null_mut};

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
                let [omega, wp, f0, gamma, f1, w1, g1, s1, f2, w2, g2, s2] = a;
                let rows = [[f1, w1, g1, s1], [f2, w2, g2, s2]];
                let want = ricemath_materials_optical::brendel_bormann(omega, wp, f0, gamma, &rows)
                    .unwrap();
                let mut out = RmMaterialsopticalComplex { re: 17.0, im: 19.0 };
                let mut detail = fault_of(&Error::NoValue { reason: "old" }, &[]).detail();
                // SAFETY: all pointers refer to live, aligned, disjoint objects of the stated sizes.
                let code = unsafe {
                    $fun(
                        omega,
                        wp,
                        f0,
                        gamma,
                        rows.as_ptr(),
                        rows.len(),
                        &raw mut out,
                        &raw mut detail,
                    )
                };
                assert_eq!(code, 0);
                assert_eq!(
                    (out.re.to_bits(), out.im.to_bits()),
                    (want.re.to_bits(), want.im.to_bits())
                );
                assert_eq!(detail, RmMaterialsopticalErrorDetail::default());
                let saved = out;
                // SAFETY: buffers remain live and valid; zero omega is a checked input error.
                let code = unsafe {
                    $fun(
                        0.0,
                        wp,
                        f0,
                        gamma,
                        rows.as_ptr(),
                        rows.len(),
                        &raw mut out,
                        &raw mut detail,
                    )
                };
                assert_eq!(code, 257);
                assert_eq!(out, saved);
                assert_eq!(detail.code, code);
                assert_eq!(text(&detail.field), "omega");
                assert_eq!(text(&detail.reason), "must be finite and greater than 0");
                // SAFETY: null detail is permitted; remaining objects are valid.
                assert_eq!(
                    unsafe {
                        $fun(
                            0.0,
                            wp,
                            f0,
                            gamma,
                            rows.as_ptr(),
                            rows.len(),
                            &raw mut out,
                            null_mut(),
                        )
                    },
                    code
                );
                // SAFETY: null out is checked before dereferencing any pointer.
                assert_eq!(
                    unsafe {
                        $fun(
                            0.0,
                            wp,
                            f0,
                            gamma,
                            rows.as_ptr(),
                            rows.len(),
                            null_mut(),
                            &raw mut detail,
                        )
                    },
                    1795
                );
                assert_eq!(text(&detail.field), "out");
                assert_eq!(text(&detail.reason), "the pointer is null");
                // SAFETY: both null pointers are rejected without dereferencing them.
                assert_eq!(
                    unsafe { $fun(omega, wp, f0, gamma, null(), 0, null_mut(), null_mut()) },
                    1283
                );
                // SAFETY: excessive length is rejected before constructing a slice.
                assert_eq!(
                    unsafe {
                        $fun(
                            omega,
                            wp,
                            f0,
                            gamma,
                            rows.as_ptr(),
                            usize::MAX,
                            &raw mut out,
                            null_mut(),
                        )
                    },
                    1281
                );
                assert_eq!(out, saved);
                assert_eq!(
                    size_of::<RmMaterialsopticalComplex<$t>>(),
                    2 * size_of::<$t>()
                );
                assert_eq!(offset_of!(RmMaterialsopticalComplex<$t>, re), 0);
                assert_eq!(
                    offset_of!(RmMaterialsopticalComplex<$t>, im),
                    size_of::<$t>()
                );
            }
        };
    }
    fn text(chars: &[c_char]) -> String {
        String::from_utf8(
            chars
                .iter()
                .take_while(|&&c| c != 0)
                .map(|&c| c.to_ne_bytes()[0])
                .collect(),
        )
        .unwrap()
    }
    boundary_test!(
        boundary_f64,
        f64,
        rm_materialsoptical_brendel_bormann,
        "../../tests/fixtures/values.tsv"
    );
    boundary_test!(
        boundary_f32,
        f32,
        rm_materialsoptical_brendel_bormann_f32,
        "../../tests/fixtures/values_f32.tsv"
    );

    #[test]
    fn detail_layout_and_mapping() {
        assert_eq!(size_of::<RmMaterialsopticalErrorDetail>(), 208);
        assert_eq!(
            [
                offset_of!(RmMaterialsopticalErrorDetail, code),
                offset_of!(RmMaterialsopticalErrorDetail, set),
                offset_of!(RmMaterialsopticalErrorDetail, expected),
                offset_of!(RmMaterialsopticalErrorDetail, found),
                offset_of!(RmMaterialsopticalErrorDetail, index),
                offset_of!(RmMaterialsopticalErrorDetail, expected_value),
                offset_of!(RmMaterialsopticalErrorDetail, found_value),
                offset_of!(RmMaterialsopticalErrorDetail, field),
                offset_of!(RmMaterialsopticalErrorDetail, reason)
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
        assert_eq!(text(&d.field).len(), 30);
        assert_eq!(d.field.last(), Some(&0));
        assert_eq!(d.reason.last(), Some(&0));
    }
}
