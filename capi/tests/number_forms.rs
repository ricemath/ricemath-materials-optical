//! The `_f32`, `_ratio` and `_i64` forms of the C library, and their coverage of docs/number-forms.tsv.

use core::error::Error;
use ricemath_materials_optical_capi as c;
use ricemath_materials_optical_capi::RmMaterialsopticalErrorDetail as Detail;
use ricemath_materials_optical_capi::number_forms::RmRatio;
use std::fs;
use std::path::Path;

type Checked<T = ()> = Result<T, Box<dyn Error>>;

fn text(path: &str) -> Checked<String> {
    Ok(fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path),
    )?)
}

/// Call an export and give its code and its output.
macro_rules! call {
    ($f:path, $out:ty, $($a:expr),+) => {{
        let mut out = <$out>::default();
        let mut detail = Detail::default();
        // SAFETY: `out` and `detail` are live, aligned and disjoint locals.
        let code = unsafe { $f($($a,)+ &raw mut out, &raw mut detail) };
        (code, out)
    }};
}

const fn r(num: i64, den: i64) -> RmRatio {
    RmRatio { num, den }
}

fn same(plain: (i32, f64), form: (i32, f64)) {
    assert_eq!(plain.0, 0);
    assert_eq!(form.0, 0);
    assert_eq!(plain.1.to_bits(), form.1.to_bits());
}

#[test]
fn rounded_forms_equal_the_plain_function() {
    same(
        call!(c::rm_materialsoptical_photon_energy_ev, f64, 2.0),
        call!(
            c::number_forms::rm_materialsoptical_photon_energy_ev_ratio,
            f64,
            r(2, 1)
        ),
    );
    same(
        call!(c::rm_materialsoptical_photon_energy_ev, f64, 2.0),
        call!(
            c::number_forms::rm_materialsoptical_photon_energy_ev_i64,
            f64,
            2
        ),
    );
    same(
        call!(c::rm_materialsoptical_wavelength_um, f64, 2.0),
        call!(
            c::number_forms::rm_materialsoptical_wavelength_um_ratio,
            f64,
            r(2, 1)
        ),
    );
    same(
        call!(c::rm_materialsoptical_wavelength_um, f64, 2.0),
        call!(
            c::number_forms::rm_materialsoptical_wavelength_um_i64,
            f64,
            2
        ),
    );
}

#[test]
fn rounded_forms_of_the_absorption_equal_the_plain_function() {
    same(
        call!(c::rm_materialsoptical_absorption_coefficient, f64, 0.1, 2.0),
        call!(
            c::number_forms::rm_materialsoptical_absorption_coefficient_ratio,
            f64,
            r(1, 10),
            r(2, 1)
        ),
    );
    same(
        call!(c::rm_materialsoptical_absorption_coefficient, f64, 1.0, 2.0),
        call!(
            c::number_forms::rm_materialsoptical_absorption_coefficient_i64,
            f64,
            1,
            2
        ),
    );
    same(
        call!(c::rm_materialsoptical_extinction_coefficient, f64, 0.1, 2.0),
        call!(
            c::number_forms::rm_materialsoptical_extinction_coefficient_ratio,
            f64,
            r(1, 10),
            r(2, 1)
        ),
    );
    same(
        call!(c::rm_materialsoptical_extinction_coefficient, f64, 1.0, 2.0),
        call!(
            c::number_forms::rm_materialsoptical_extinction_coefficient_i64,
            f64,
            1,
            2
        ),
    );
}

#[test]
fn rounded_forms_of_the_models_equal_the_plain_function() {
    same(
        call!(c::rm_materialsoptical_conrady, f64, 2.0, 1.5, 0.1, 0.01),
        call!(
            c::number_forms::rm_materialsoptical_conrady_ratio,
            f64,
            r(2, 1),
            r(3, 2),
            r(1, 10),
            r(1, 100)
        ),
    );
    same(
        call!(c::rm_materialsoptical_conrady, f64, 2.0, 2.0, 1.0, 1.0),
        call!(
            c::number_forms::rm_materialsoptical_conrady_i64,
            f64,
            2,
            2,
            1,
            1
        ),
    );
}

#[test]
fn rounded_forms_of_the_dispersion_equal_the_plain_function() {
    same(
        call!(
            c::rm_materialsoptical_group_velocity_dispersion,
            f64,
            2.0,
            0.01
        ),
        call!(
            c::number_forms::rm_materialsoptical_group_velocity_dispersion_ratio,
            f64,
            r(2, 1),
            r(1, 100)
        ),
    );
    same(
        call!(
            c::rm_materialsoptical_group_velocity_dispersion,
            f64,
            2.0,
            1.0
        ),
        call!(
            c::number_forms::rm_materialsoptical_group_velocity_dispersion_i64,
            f64,
            2,
            1
        ),
    );
    same(
        call!(c::rm_materialsoptical_dispersion_parameter, f64, 2.0, 0.01),
        call!(
            c::number_forms::rm_materialsoptical_dispersion_parameter_ratio,
            f64,
            r(2, 1),
            r(1, 100)
        ),
    );
    same(
        call!(c::rm_materialsoptical_dispersion_parameter, f64, 2.0, 1.0),
        call!(
            c::number_forms::rm_materialsoptical_dispersion_parameter_i64,
            f64,
            2,
            1
        ),
    );
}

#[test]
fn exact_forms_give_the_exact_ratio() {
    use c::number_forms as f;
    assert_eq!(
        call!(
            f::rm_materialsoptical_abbe_number_ratio,
            RmRatio,
            r(2, 1),
            r(3, 2),
            r(1, 1)
        ),
        (0, r(2, 1))
    );
    assert_eq!(
        call!(f::rm_materialsoptical_abbe_number_i64, RmRatio, 3, 2, 1),
        (0, r(2, 1))
    );
    assert_eq!(
        call!(
            f::rm_materialsoptical_wavenumber_per_cm_ratio,
            RmRatio,
            r(2, 1)
        ),
        (0, r(5000, 1))
    );
    assert_eq!(
        call!(f::rm_materialsoptical_wavenumber_per_cm_i64, RmRatio, 2),
        (0, r(5000, 1))
    );
    assert_eq!(
        call!(
            f::rm_materialsoptical_wavelength_from_wavenumber_um_ratio,
            RmRatio,
            r(5000, 1)
        ),
        (0, r(2, 1))
    );
    assert_eq!(
        call!(
            f::rm_materialsoptical_wavelength_from_wavenumber_um_i64,
            RmRatio,
            5000
        ),
        (0, r(2, 1))
    );
    assert_eq!(
        call!(f::rm_materialsoptical_frequency_thz_ratio, RmRatio, r(2, 1)),
        (0, r(149_896_229, 1_000_000))
    );
    assert_eq!(
        call!(f::rm_materialsoptical_frequency_thz_i64, RmRatio, 2),
        (0, r(149_896_229, 1_000_000))
    );
    assert_eq!(
        call!(
            f::rm_materialsoptical_wavelength_from_frequency_um_ratio,
            RmRatio,
            r(150, 1)
        ),
        (0, r(149_896_229, 75_000_000))
    );
    assert_eq!(
        call!(
            f::rm_materialsoptical_wavelength_from_frequency_um_i64,
            RmRatio,
            150
        ),
        (0, r(149_896_229, 75_000_000))
    );
}

#[test]
fn integer_above_two_to_the_53_is_an_error_or_exact() {
    use c::number_forms as f;
    let big = (1_i64 << 53) + 1;
    // A rounded form refuses an integer that `f64` cannot hold: no silent rounding.
    let (code, _) = call!(f::rm_materialsoptical_photon_energy_ev_i64, f64, big);
    assert_eq!(c::rm_materialsoptical_error_kind(code), 1);
    // An exact form keeps it exactly.
    assert_eq!(
        call!(f::rm_materialsoptical_wavenumber_per_cm_i64, RmRatio, big),
        (0, r(10_000, big))
    );
    assert_eq!(
        call!(
            f::rm_materialsoptical_wavenumber_per_cm_ratio,
            RmRatio,
            r(big, 1)
        ),
        (0, r(10_000, big))
    );
}

#[test]
fn denominator_zero_is_an_error() {
    use c::number_forms as f;
    let (code, _) = call!(f::rm_materialsoptical_photon_energy_ev_ratio, f64, r(1, 0));
    assert_eq!(c::rm_materialsoptical_error_kind(code), 1);
    let (code, _) = call!(
        f::rm_materialsoptical_wavenumber_per_cm_ratio,
        RmRatio,
        r(1, 0)
    );
    assert_eq!(c::rm_materialsoptical_error_kind(code), 1);
}

#[test]
fn result_that_does_not_fit_in_a_ratio_is_an_error() {
    use c::number_forms as f;
    // 10000 * i64::MAX has a numerator above `i64::MAX`.
    let (code, _) = call!(
        f::rm_materialsoptical_wavenumber_per_cm_ratio,
        RmRatio,
        r(1, i64::MAX)
    );
    assert_eq!(c::rm_materialsoptical_error_kind(code), 2);
    let (code, _) = call!(
        f::rm_materialsoptical_frequency_thz_ratio,
        RmRatio,
        r(i64::MAX, 2)
    );
    assert_eq!(c::rm_materialsoptical_error_kind(code), 2);
}

#[test]
fn f32_value_above_the_range_is_an_error() {
    let (code, value) = call!(c::rm_materialsoptical_photon_energy_ev_f32, f32, 2.0_f32);
    assert_eq!(code, 0);
    assert!((value - 0.619_9).abs() < 1e-3);
    let (code, _) = call!(c::rm_materialsoptical_wavenumber_per_cm_f32, f32, 1e-35_f32);
    assert_ne!(code, 0);
}

#[test]
fn every_form_of_the_list_is_there_or_has_a_reason() -> Checked {
    let header = text("capi/include/ricemath_materialsoptical.h")?;
    let list = text("docs/number-forms.tsv")?;
    let report = text("docs/c-number-forms.tsv")?;
    let mut missing = Vec::new();
    for line in list.lines().skip(1) {
        let cells: Vec<&str> = line.split('\t').collect();
        let (module, name, f32_form, ratio) = (
            cells.first().copied().unwrap_or(""),
            cells.get(1).copied().unwrap_or(""),
            cells.get(3).copied().unwrap_or("-"),
            cells.get(5).copied().unwrap_or("-"),
        );
        let has = |suffix: &str| header.contains(&format!("rm_materialsoptical_{name}{suffix}("));
        if module.starts_with("batch") || name.starts_with("batch_") {
            continue;
        }
        if f32_form != "-" && !has("_f32") {
            missing.push(format!("{name}_f32"));
        }
        if ratio != "-" && !(has("_ratio") && has("_i64")) {
            let reason = report
                .lines()
                .find(|l| l.split('\t').next() == Some(name))
                .and_then(|l| l.split('\t').nth(3))
                .unwrap_or("");
            if reason.is_empty() || reason.starts_with("all inputs") {
                missing.push(format!("{name}_ratio or _i64"));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "forms with no function and no reason: {missing:?}"
    );
    Ok(())
}
