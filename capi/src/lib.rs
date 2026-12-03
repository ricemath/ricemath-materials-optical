#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use core::ptr::{null, null_mut};

    macro_rules! boundary_test {
        ($test:ident, $t:ty, $fun:ident, $fixture:literal) => {
            #[test]
            fn $test() {
                let row = include_str!($fixture).lines().find(|s| s.starts_with("brendel_bormann\t")).unwrap();
                let mut args = row.split('\t').nth(1).unwrap().split(',');
                let a: [$t; 12] = core::array::from_fn(|_| args.next().unwrap().parse().unwrap());
                let [omega, wp, f0, gamma, f1, w1, g1, s1, f2, w2, g2, s2] = a;
                let rows = [[f1, w1, g1, s1], [f2, w2, g2, s2]];
                let want = ricemath_materials_optical::brendel_bormann(omega, wp, f0, gamma, &rows).unwrap();
                let mut out = RmMaterialsopticalComplex { re: 17.0, im: 19.0 };
                let mut detail = fault_of(&Error::NoValue { reason: "old" }, &[]).detail();
                // SAFETY: all pointers refer to live, aligned, disjoint objects of the stated sizes.
                let code = unsafe { $fun(omega, wp, f0, gamma, rows.as_ptr(), rows.len(), &raw mut out, &raw mut detail) };
                assert_eq!(code, 0);
                assert_eq!((out.re.to_bits(), out.im.to_bits()), (want.re.to_bits(), want.im.to_bits()));
                assert_eq!(detail, RmMaterialsopticalErrorDetail::default());
                let saved = out;
                // SAFETY: buffers remain live and valid; zero omega is a checked input error.
                let code = unsafe { $fun(0.0, wp, f0, gamma, rows.as_ptr(), rows.len(), &raw mut out, &raw mut detail) };
                assert_eq!(code, 257);
                assert_eq!(out, saved);
                assert_eq!(detail.code, code);
                assert_eq!(text(&detail.field), "omega");
                assert_eq!(text(&detail.reason), "must be finite and greater than 0");
                // SAFETY: null detail is permitted; remaining objects are valid.
                assert_eq!(unsafe { $fun(0.0, wp, f0, gamma, rows.as_ptr(), rows.len(), &raw mut out, null_mut()) }, code);
                // SAFETY: null out is checked before dereferencing any pointer.
                assert_eq!(unsafe { $fun(0.0, wp, f0, gamma, rows.as_ptr(), rows.len(), null_mut(), &raw mut detail) }, 1795);
                assert_eq!(text(&detail.field), "out");
                assert_eq!(text(&detail.reason), "the pointer is null");
                // SAFETY: both null pointers are rejected without dereferencing them.
                assert_eq!(unsafe { $fun(omega, wp, f0, gamma, null(), 0, null_mut(), null_mut()) }, 1283);
                // SAFETY: excessive length is rejected before constructing a slice.
                assert_eq!(unsafe { $fun(omega, wp, f0, gamma, rows.as_ptr(), usize::MAX, &raw mut out, null_mut()) }, 1281);
                assert_eq!(out, saved);
                assert_eq!(size_of::<RmMaterialsopticalComplex<$t>>(), 2 * size_of::<$t>());
                assert_eq!(offset_of!(RmMaterialsopticalComplex<$t>, re), 0);
                assert_eq!(offset_of!(RmMaterialsopticalComplex<$t>, im), size_of::<$t>());
            }
        };
    }
    fn text(chars: &[c_char]) -> std::string::String {
        chars.iter().take_while(|&&c| c != 0).map(|&c| char::from(c.to_ne_bytes()[0])).collect()
    }
    boundary_test!(boundary_f64, f64, rm_materialsoptical_brendel_bormann, "../../tests/fixtures/values.tsv");
    boundary_test!(boundary_f32, f32, rm_materialsoptical_brendel_bormann_f32, "../../tests/fixtures/values_f32.tsv");

    #[test]
    fn detail_layout_and_mapping() {
        assert_eq!(size_of::<RmMaterialsopticalErrorDetail>(), 208);
        assert_eq!([offset_of!(RmMaterialsopticalErrorDetail, code), offset_of!(RmMaterialsopticalErrorDetail, set), offset_of!(RmMaterialsopticalErrorDetail, expected), offset_of!(RmMaterialsopticalErrorDetail, found), offset_of!(RmMaterialsopticalErrorDetail, index), offset_of!(RmMaterialsopticalErrorDetail, expected_value), offset_of!(RmMaterialsopticalErrorDetail, found_value), offset_of!(RmMaterialsopticalErrorDetail, field), offset_of!(RmMaterialsopticalErrorDetail, reason)], [0, 4, 8, 16, 24, 32, 40, 48, 80]);
        let e = Error::InvalidInput { name: "alias", reason: "bad" };
        assert_eq!(error_code(&e, &[&[], &["x", "alias"]]), 513);
        assert_eq!(error_code(&e, &[]), 1);
        assert_eq!(error_code(&Error::NoValue { reason: "pole" }, &[]), 2);
        let d = Fault { code: 1, field: "é".repeat(20).leak(), reason: "é".repeat(80).leak() }.detail();
        assert_eq!(text(&d.field).len(), 30);
        assert_eq!(d.field.last(), Some(&0));
        assert_eq!(d.reason.last(), Some(&0));
    }
}
