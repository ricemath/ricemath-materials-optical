//! Tests for the error-kind helpers and the version text of the C library.
#![cfg(test)]
use core::ffi::{CStr, c_char};
use ricemath_materials_optical_capi as capi;

fn name(code: i32) -> String {
    let p = capi::rm_materialsoptical_error_kind_name(code);
    assert!(!p.is_null());
    // SAFETY: the exported function returns a static nul-terminated string.
    let s = unsafe { CStr::from_ptr(p) };
    s.to_str().unwrap().to_owned()
}

#[test]
fn kind_is_low_byte_for_every_kind() {
    for kind in 0..=5 {
        assert_eq!(capi::rm_materialsoptical_error_kind(kind), kind);
        assert_eq!(capi::rm_materialsoptical_error_kind(kind + 256), kind);
        assert_eq!(capi::rm_materialsoptical_error_kind(kind + 5 * 256), kind);
    }
    assert_eq!(capi::rm_materialsoptical_error_kind(255), 255);
    assert_eq!(capi::rm_materialsoptical_error_kind(256), 0);
    assert_eq!(capi::rm_materialsoptical_error_kind(0x1_0203), 3);
    assert_eq!(capi::rm_materialsoptical_error_kind(-1), 255);
}

#[test]
fn constants_have_exact_codes() {
    assert_eq!(capi::RM_MATERIALSOPTICAL_OK, 0);
    assert_eq!(capi::RM_MATERIALSOPTICAL_INVALID_INPUT, 1);
    assert_eq!(capi::RM_MATERIALSOPTICAL_NO_VALUE, 2);
    assert_eq!(capi::RM_MATERIALSOPTICAL_NULL_POINTER, 3);
    assert_eq!(capi::RM_MATERIALSOPTICAL_PANIC, 4);
    assert_eq!(capi::RM_MATERIALSOPTICAL_UNKNOWN_ERROR, 5);
}

#[test]
fn kind_names_are_exact_for_every_kind() {
    let expected = [
        "ok",
        "invalid_input",
        "no_value",
        "null_pointer",
        "panic",
        "unknown_error",
    ];
    for (kind, want) in (0..).zip(expected) {
        assert_eq!(name(kind), want);
        assert_eq!(name(kind + 3 * 256), want);
    }
    assert_eq!(name(6), "unknown");
    assert_eq!(name(255), "unknown");
    assert_eq!(name(256 + 7), "unknown");
}

#[test]
fn kind_names_are_distinct_pointers_to_nul_terminated_text() {
    let mut seen = Vec::new();
    for kind in 0..=6 {
        let p = capi::rm_materialsoptical_error_kind_name(kind);
        assert!(!seen.contains(&p));
        seen.push(p);
    }
}

#[test]
fn version_is_the_package_version() {
    let p = capi::rm_materialsoptical_version();
    assert!(!p.is_null());
    // SAFETY: the exported function returns a static nul-terminated string.
    let s = unsafe { CStr::from_ptr(p) };
    assert_eq!(s.to_str().unwrap(), env!("CARGO_PKG_VERSION"));
    assert_ne!(s.to_bytes(), b"");
}

fn call_bb(
    oscillators: *const [f64; 4],
    len: usize,
    out: *mut capi::RmMaterialsopticalComplex<f64>,
    detail: *mut capi::RmMaterialsopticalErrorDetail,
) -> i32 {
    // SAFETY: callers pass a valid or null pointer pair; null is rejected before use, and the
    // oversize length is rejected before the slice is built.
    unsafe {
        capi::rm_materialsoptical_brendel_bormann(1.0, 1.0, 1.0, 1.0, oscillators, len, out, detail)
    }
}

fn text(buf: &[c_char]) -> String {
    let bytes: Vec<u8> = buf
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| c.to_ne_bytes()[0])
        .collect();
    String::from_utf8(bytes).unwrap()
}

#[test]
fn null_pointer_code_and_detail_text_through_export() {
    let mut d = capi::RmMaterialsopticalErrorDetail::default();
    let osc = [[1.0_f64; 4]; 1];
    let code = call_bb(osc.as_ptr(), 1, core::ptr::null_mut(), &raw mut d);
    // `out` is the seventh parameter: position 6, so the code is (6 + 1) * 256 + 3.
    assert_eq!(code, 7 * 256 + 3);
    assert_eq!(d.code, code);
    assert_eq!(capi::rm_materialsoptical_error_kind(code), 3);
    assert_eq!(name(code), "null_pointer");
    assert_eq!(text(&d.field), "out");
    assert_eq!(text(&d.reason), "the pointer is null");
    assert_eq!(d.field.last(), Some(&0));
    assert_eq!(d.reason.last(), Some(&0));
}

#[test]
fn invalid_input_code_and_detail_text_through_export() {
    let mut d = capi::RmMaterialsopticalErrorDetail::default();
    let mut z = capi::RmMaterialsopticalComplex { re: 0.0, im: 0.0 };
    let osc = [[1.0_f64; 4]; 1];
    let code = call_bb(osc.as_ptr(), usize::MAX, &raw mut z, &raw mut d);
    // `oscillators` is the fifth parameter: position 4, so the code is (4 + 1) * 256 + 1.
    assert_eq!(code, 5 * 256 + 1);
    assert_eq!(capi::rm_materialsoptical_error_kind(code), 1);
    assert_eq!(name(code), "invalid_input");
    assert_eq!(text(&d.field), "oscillators");
    assert_eq!(text(&d.reason), "the slice length exceeds isize::MAX bytes");
}

#[test]
fn success_code_is_zero_and_detail_is_zeroed() {
    let mut d = capi::RmMaterialsopticalErrorDetail {
        code: 99,
        ..Default::default()
    };
    let mut z = capi::RmMaterialsopticalComplex { re: 0.0, im: 0.0 };
    let osc = [[1.0_f64; 4]; 1];
    let code = call_bb(osc.as_ptr(), 1, &raw mut z, &raw mut d);
    assert_eq!(code, 0);
    assert_eq!(d.code, 0);
    assert_eq!(d.field[0], 0);
    assert_eq!(name(code), "ok");
}
