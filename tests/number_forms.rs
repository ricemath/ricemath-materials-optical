//! Number-form lists and their executable, synthetic examples.
use std::fs;
use std::path::Path;

// Given each assigned module, when its list is read, then every plain function has
// a decision for every form, an executable example, and reasons for missing forms.
#[test]
fn assigned_lists_cover_plain_functions_without_questions() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // Cargo packages omit repository documentation; executable examples still run below.
    // Require Cargo's original manifest so a missing checkout list remains a failure.
    if !root.join("docs/number-forms").exists() && !root.join("tools/gen_number_forms.py").exists()
    {
        return;
    }
    for module in [
        "brendel_bormann",
        "cauchy",
        "derived",
        "forms",
        "formula",
        "loader",
        "materials",
        "optical",
        "oscillator",
        "polynomial",
        "sellmeier",
        "tabulated",
    ] {
        let list =
            fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv"))).unwrap();
        let rows: Vec<Vec<&str>> = list
            .lines()
            .skip(1)
            .map(|line| line.split('\t').collect())
            .collect();
        for cells in &rows {
            assert_eq!(cells.len(), 9, "{module}: {cells:?}");
            assert!(!cells.contains(&"?"), "{module}: {cells:?}");
            assert!(!cells[7].is_empty(), "{module}: missing example");
            if cells[1..6].contains(&"-") {
                assert!(!cells[8].is_empty(), "{module}: missing reason");
            }
        }
        let source = fs::read_to_string(root.join(format!("src/{module}.rs"))).unwrap();
        for name in source
            .lines()
            .filter_map(|line| line.strip_prefix("pub fn "))
            .filter_map(|line| line.split(['<', '(']).next())
            .filter(|name| {
                !["_u", "_propagate", "_budget", "_f32", "_ratio"]
                    .iter()
                    .any(|suffix| name.ends_with(suffix))
            })
        {
            assert_eq!(
                rows.iter().filter(|cells| cells[0] == name).count(),
                1,
                "{module}::{name}"
            );
        }
    }
}

// Given the list examples, when called in each native precision, then they return values.
#[test]
fn brendel_bormann_examples_return_values() {
    assert!(
        ricemath_materials_optical::brendel_bormann::brendel_bormann::<f64>(
            2.0,
            1.0,
            0.25,
            0.1,
            &[[0.5, 3.0, 0.1, 0.2]]
        )
        .is_ok()
    );
    assert!(
        ricemath_materials_optical::brendel_bormann::brendel_bormann::<f32>(
            2.0,
            1.0,
            0.25,
            0.1,
            &[[0.5, 3.0, 0.1, 0.2]]
        )
        .is_ok()
    );
}

// Given the list examples, when called in each native precision, then they return values.
#[test]
fn cauchy_examples_return_values() {
    assert!(ricemath_materials_optical::cauchy::cauchy::<f64>(2.0, 1.5, &[[0.1, -2.0]]).is_ok());
    assert!(ricemath_materials_optical::cauchy::cauchy::<f32>(2.0, 1.5, &[[0.1, -2.0]]).is_ok());
    assert!(ricemath_materials_optical::cauchy::conrady::<f64>(2.0, 1.5, 0.1, 0.01).is_ok());
    assert!(ricemath_materials_optical::cauchy::conrady::<f32>(2.0, 1.5, 0.1, 0.01).is_ok());
    assert!(
        ricemath_materials_optical::cauchy::herzberger::<f64>(
            2.0,
            &[1.5, 0.01, 0.0, 0.0, 0.0, 0.0]
        )
        .is_ok()
    );
    assert!(
        ricemath_materials_optical::cauchy::herzberger::<f32>(
            2.0,
            &[1.5, 0.01, 0.0, 0.0, 0.0, 0.0]
        )
        .is_ok()
    );
    assert!(
        ricemath_materials_optical::cauchy::cauchy_derivatives::<f64>(2.0, 1.5, &[[0.1, -2.0]])
            .is_ok()
    );
    assert!(
        ricemath_materials_optical::cauchy::cauchy_derivatives::<f32>(2.0, 1.5, &[[0.1, -2.0]])
            .is_ok()
    );
    assert!(
        ricemath_materials_optical::cauchy::conrady_derivatives::<f64>(2.0, 1.5, 0.1, 0.01).is_ok()
    );
    assert!(
        ricemath_materials_optical::cauchy::conrady_derivatives::<f32>(2.0, 1.5, 0.1, 0.01).is_ok()
    );
    assert!(
        ricemath_materials_optical::cauchy::herzberger_derivatives::<f64>(
            2.0,
            &[1.5, 0.01, 0.0, 0.0, 0.0, 0.0]
        )
        .is_ok()
    );
    assert!(
        ricemath_materials_optical::cauchy::herzberger_derivatives::<f32>(
            2.0,
            &[1.5, 0.01, 0.0, 0.0, 0.0, 0.0]
        )
        .is_ok()
    );
}

// Given the list examples, when called in each native precision, then they return values.
#[test]
fn derived_examples_return_values() {
    assert!(ricemath_materials_optical::derived::group_index::<f64>(2.0, 1.5, -0.25).is_ok());
    assert!(ricemath_materials_optical::derived::group_index::<f32>(2.0, 1.5, -0.25).is_ok());
    assert!(
        ricemath_materials_optical::derived::group_velocity_dispersion::<f64>(2.0, 0.01).is_ok()
    );
    assert!(
        ricemath_materials_optical::derived::group_velocity_dispersion::<f32>(2.0, 0.01).is_ok()
    );
    assert!(ricemath_materials_optical::derived::dispersion_parameter::<f64>(2.0, 0.01).is_ok());
    assert!(ricemath_materials_optical::derived::dispersion_parameter::<f32>(2.0, 0.01).is_ok());
    assert!(ricemath_materials_optical::derived::abbe_number::<f64>(2.0, 1.5, 1.0).is_ok());
    assert!(ricemath_materials_optical::derived::abbe_number::<f32>(2.0, 1.5, 1.0).is_ok());
}

// Given the list examples, when called in each native precision, then they return values.
#[test]
fn forms_examples_return_values() {
    assert!(ricemath_materials_optical::forms::gas::<f64>(2.0, 0.1, &[[0.2, 3.0]]).is_ok());
    assert!(ricemath_materials_optical::forms::gas::<f32>(2.0, 0.1, &[[0.2, 3.0]]).is_ok());
    assert!(
        ricemath_materials_optical::forms::retro::<f64>(2.0, &[0.1, 0.05, 0.25, 0.001]).is_ok()
    );
    assert!(
        ricemath_materials_optical::forms::retro::<f32>(2.0, &[0.1, 0.05, 0.25, 0.001]).is_ok()
    );
    assert!(
        ricemath_materials_optical::forms::exotic::<f64>(2.0, &[2.0, 0.3, 0.25, 0.2, 0.4, 0.5])
            .is_ok()
    );
    assert!(
        ricemath_materials_optical::forms::exotic::<f32>(2.0, &[2.0, 0.3, 0.25, 0.2, 0.4, 0.5])
            .is_ok()
    );
    assert!(
        ricemath_materials_optical::forms::gas_derivatives::<f64>(2.0, 0.1, &[[0.2, 3.0]]).is_ok()
    );
    assert!(
        ricemath_materials_optical::forms::gas_derivatives::<f32>(2.0, 0.1, &[[0.2, 3.0]]).is_ok()
    );
    assert!(
        ricemath_materials_optical::forms::retro_derivatives::<f64>(2.0, &[0.1, 0.05, 0.25, 0.001])
            .is_ok()
    );
    assert!(
        ricemath_materials_optical::forms::retro_derivatives::<f32>(2.0, &[0.1, 0.05, 0.25, 0.001])
            .is_ok()
    );
    assert!(
        ricemath_materials_optical::forms::exotic_derivatives::<f64>(
            2.0,
            &[2.0, 0.3, 0.25, 0.2, 0.4, 0.5]
        )
        .is_ok()
    );
    assert!(
        ricemath_materials_optical::forms::exotic_derivatives::<f32>(
            2.0,
            &[2.0, 0.3, 0.25, 0.2, 0.4, 0.5]
        )
        .is_ok()
    );
}

// Given the list examples, when called in each native precision, then they return values.
#[test]
fn formula_examples_return_values() {
    assert!(
        ricemath_materials_optical::formula::evaluate::<f64>(5, &[1.5, 0.1, -2.0], 2.0).is_ok()
    );
    assert!(
        ricemath_materials_optical::formula::evaluate::<f32>(5, &[1.5, 0.1, -2.0], 2.0).is_ok()
    );
}

// Given the list examples, when called in each native precision, then they return values.
#[test]
fn loader_examples_return_values() {
    assert!(ricemath_materials_optical::loader::parse_formula::<f64>("DATA:\n  - type: formula 5\n    wavelength_range: 0.5 2.0\n    coefficients: 1.5 0.1 -2.0\n").is_ok());
    assert!(ricemath_materials_optical::loader::parse_formula::<f32>("DATA:\n  - type: formula 5\n    wavelength_range: 0.5 2.0\n    coefficients: 1.5 0.1 -2.0\n").is_ok());
    assert!(
        ricemath_materials_optical::loader::parse_tabulated::<f64>(
            "DATA:\n  - type: tabulated nk\n    data: |\n      1.0 1.5 0.0\n      2.0 1.6 0.1\n",
            &mut [[0.0; 3]; 2]
        )
        .is_ok()
    );
    assert!(
        ricemath_materials_optical::loader::parse_tabulated::<f32>(
            "DATA:\n  - type: tabulated nk\n    data: |\n      1.0 1.5 0.0\n      2.0 1.6 0.1\n",
            &mut [[0.0; 3]; 2]
        )
        .is_ok()
    );
}

// Given the list examples, when called in each native precision, then they return values.
#[test]
fn materials_examples_return_values() {
    assert!(ricemath_materials_optical::materials::material(0).is_some());
    assert!(ricemath_materials_optical::materials::find("fused_silica").is_some());
    assert!(
        ricemath_materials_optical::materials::refractive_index::<f64>(
            &ricemath_materials_optical::materials::MATERIALS[0],
            1.0
        )
        .is_ok()
    );
    assert!(
        ricemath_materials_optical::materials::refractive_index::<f32>(
            &ricemath_materials_optical::materials::MATERIALS[0],
            1.0
        )
        .is_ok()
    );
}

// Given the list examples, when called in each native precision, then they return values.
#[test]
fn optical_examples_return_values() {
    assert!(
        ricemath_materials_optical::optical::nk_from_permittivity::<f64>(
            ricemath_materials_optical::Complex::new(4.0, 0.0)
        )
        .is_ok()
    );
    assert!(
        ricemath_materials_optical::optical::nk_from_permittivity::<f32>(
            ricemath_materials_optical::Complex::new(4.0, 0.0)
        )
        .is_ok()
    );
    assert!(ricemath_materials_optical::optical::permittivity_from_nk::<f64>(2.0, 0.25).is_ok());
    assert!(ricemath_materials_optical::optical::permittivity_from_nk::<f32>(2.0, 0.25).is_ok());
    assert!(ricemath_materials_optical::optical::absorption_coefficient::<f64>(0.1, 2.0).is_ok());
    assert!(ricemath_materials_optical::optical::absorption_coefficient::<f32>(0.1, 2.0).is_ok());
    assert!(ricemath_materials_optical::optical::photon_energy_ev::<f64>(2.0).is_ok());
    assert!(ricemath_materials_optical::optical::photon_energy_ev::<f32>(2.0).is_ok());
    assert!(ricemath_materials_optical::optical::wavelength_um::<f64>(2.0).is_ok());
    assert!(ricemath_materials_optical::optical::wavelength_um::<f32>(2.0).is_ok());
    assert!(ricemath_materials_optical::optical::extinction_coefficient::<f64>(0.1, 2.0).is_ok());
    assert!(ricemath_materials_optical::optical::extinction_coefficient::<f32>(0.1, 2.0).is_ok());
}

// Given conversion examples, when called in each native precision, then they return values.
#[test]
fn optical_unit_examples_return_values() {
    assert!(ricemath_materials_optical::optical::wavenumber_per_cm::<f64>(2.0).is_ok());
    assert!(ricemath_materials_optical::optical::wavenumber_per_cm::<f32>(2.0).is_ok());
    assert!(
        ricemath_materials_optical::optical::wavelength_from_wavenumber_um::<f64>(5000.0).is_ok()
    );
    assert!(
        ricemath_materials_optical::optical::wavelength_from_wavenumber_um::<f32>(5000.0).is_ok()
    );
    assert!(ricemath_materials_optical::optical::frequency_thz::<f64>(2.0).is_ok());
    assert!(ricemath_materials_optical::optical::frequency_thz::<f32>(2.0).is_ok());
    assert!(
        ricemath_materials_optical::optical::wavelength_from_frequency_um::<f64>(150.0).is_ok()
    );
    assert!(
        ricemath_materials_optical::optical::wavelength_from_frequency_um::<f32>(150.0).is_ok()
    );
}

// Given the list examples, when called in each native precision, then they return values.
#[test]
fn oscillator_examples_return_values() {
    assert!(ricemath_materials_optical::oscillator::drude::<f64>(2.0, 1.0, 1.0, 0.1).is_ok());
    assert!(ricemath_materials_optical::oscillator::drude::<f32>(2.0, 1.0, 1.0, 0.1).is_ok());
    assert!(
        ricemath_materials_optical::oscillator::lorentz::<f64>(2.0, 1.0, &[[0.5, 3.0, 0.1]])
            .is_ok()
    );
    assert!(
        ricemath_materials_optical::oscillator::lorentz::<f32>(2.0, 1.0, &[[0.5, 3.0, 0.1]])
            .is_ok()
    );
    assert!(
        ricemath_materials_optical::oscillator::drude_lorentz::<f64>(
            2.0,
            1.0,
            0.25,
            0.1,
            &[[0.5, 3.0, 0.1]]
        )
        .is_ok()
    );
    assert!(
        ricemath_materials_optical::oscillator::drude_lorentz::<f32>(
            2.0,
            1.0,
            0.25,
            0.1,
            &[[0.5, 3.0, 0.1]]
        )
        .is_ok()
    );
    assert!(
        ricemath_materials_optical::oscillator::tauc_lorentz::<f64>(2.0, 1.0, 0.5, 3.0, 0.1, 1.0)
            .is_ok()
    );
    assert!(
        ricemath_materials_optical::oscillator::tauc_lorentz::<f32>(2.0, 1.0, 0.5, 3.0, 0.1, 1.0)
            .is_ok()
    );
}

// Given the list examples, when called in each native precision, then they return values.
#[test]
fn polynomial_examples_return_values() {
    assert!(
        ricemath_materials_optical::polynomial::polynomial::<f64>(2.0, 2.0, &[[0.1, -2.0]]).is_ok()
    );
    assert!(
        ricemath_materials_optical::polynomial::polynomial::<f32>(2.0, 2.0, &[[0.1, -2.0]]).is_ok()
    );
    assert!(
        ricemath_materials_optical::polynomial::formula4::<f64>(
            2.0,
            &[
                2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.1, -2.0, 0.0, 0.0, 0.0, 0.0, 0.0,
                0.0
            ]
        )
        .is_ok()
    );
    assert!(
        ricemath_materials_optical::polynomial::formula4::<f32>(
            2.0,
            &[
                2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.1, -2.0, 0.0, 0.0, 0.0, 0.0, 0.0,
                0.0
            ]
        )
        .is_ok()
    );
    assert!(
        ricemath_materials_optical::polynomial::polynomial_derivatives::<f64>(
            2.0,
            2.0,
            &[[0.1, -2.0]]
        )
        .is_ok()
    );
    assert!(
        ricemath_materials_optical::polynomial::polynomial_derivatives::<f32>(
            2.0,
            2.0,
            &[[0.1, -2.0]]
        )
        .is_ok()
    );
    assert!(
        ricemath_materials_optical::polynomial::formula4_derivatives::<f64>(
            2.0,
            &[
                2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.1, -2.0, 0.0, 0.0, 0.0, 0.0, 0.0,
                0.0
            ]
        )
        .is_ok()
    );
    assert!(
        ricemath_materials_optical::polynomial::formula4_derivatives::<f32>(
            2.0,
            &[
                2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.1, -2.0, 0.0, 0.0, 0.0, 0.0, 0.0,
                0.0
            ]
        )
        .is_ok()
    );
}

// Given the list examples, when called in each native precision, then they return values.
#[test]
fn sellmeier_examples_return_values() {
    assert!(
        ricemath_materials_optical::sellmeier::sellmeier::<f64>(2.0, 0.0, &[[1.25, 1.0]]).is_ok()
    );
    assert!(
        ricemath_materials_optical::sellmeier::sellmeier::<f32>(2.0, 0.0, &[[1.25, 1.0]]).is_ok()
    );
    assert!(
        ricemath_materials_optical::sellmeier::sellmeier2::<f64>(2.0, 0.0, &[[1.25, 1.0]]).is_ok()
    );
    assert!(
        ricemath_materials_optical::sellmeier::sellmeier2::<f32>(2.0, 0.0, &[[1.25, 1.0]]).is_ok()
    );
    assert!(
        ricemath_materials_optical::sellmeier::sellmeier_derivatives::<f64>(
            2.0,
            0.0,
            &[[1.25, 1.0]]
        )
        .is_ok()
    );
    assert!(
        ricemath_materials_optical::sellmeier::sellmeier_derivatives::<f32>(
            2.0,
            0.0,
            &[[1.25, 1.0]]
        )
        .is_ok()
    );
}

// Given the list examples, when called in each native precision, then they return values.
#[test]
fn tabulated_examples_return_values() {
    assert!(
        ricemath_materials_optical::tabulated::interpolate_nk::<f64>(
            1.5,
            &[[1.0, 1.5, 0.0], [2.0, 1.6, 0.1]]
        )
        .is_ok()
    );
    assert!(
        ricemath_materials_optical::tabulated::interpolate_nk::<f32>(
            1.5,
            &[[1.0, 1.5, 0.0], [2.0, 1.6, 0.1]]
        )
        .is_ok()
    );
    assert!(
        ricemath_materials_optical::tabulated::kk_eps1::<f64>(1.5, 1.0, &[[1.0, 0.0], [2.0, 0.0]])
            .is_ok()
    );
    assert!(
        ricemath_materials_optical::tabulated::kk_eps1::<f32>(1.5, 1.0, &[[1.0, 0.0], [2.0, 0.0]])
            .is_ok()
    );
}
