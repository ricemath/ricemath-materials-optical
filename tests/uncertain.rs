//! Independent reference replay, API preservation, boundaries and sampling validation.
use ricemath_materials_optical::{
    Float, cauchy, derived, materials, optical, oscillator,
    uncertain::{Measured, Propagated, Uncertain, UncertainError},
};
type TestResult = Result<(), Box<dyn core::error::Error>>;
struct Record<T> {
    output: Uncertain<T>,
    gradient: Vec<T>,
    plain: T,
    exact: T,
}
fn checked<T: Float, const N: usize>(
    p: Propagated<T, N>,
    measured: Uncertain<T>,
    exact: Uncertain<T>,
    plain: T,
    linked: bool,
) -> Record<T> {
    assert_eq!(measured.value.to_f64().to_bits(), plain.to_f64().to_bits());
    assert!(exact.std_dev.to_f64().abs() <= 0.0);
    Record {
        output: if linked { p.output } else { measured },
        gradient: p.gradient.to_vec(),
        plain,
        exact: exact.std_dev,
    }
}
macro_rules! invoke {
    ($n:literal, $plain:path, $measured:path, $prop:path, $args:ident, $sigma:ident, $linked:ident, [$($i:tt),*], [$($extra:expr),*]) => {{
        let v: [T;$n] = $args.try_into()?;
        let u: [T;$n] = $sigma.try_into()?;
        let r = if $linked { Some(core::array::from_fn(|i| core::array::from_fn(|j| T::from_f64(if i == j { 1.0 } else { 0.25 })))) } else { None };
        ($prop($($extra,)*v,u,r)?, $measured($($extra,)*$(Measured::new(v[$i],u[$i])?),*)?,
         $measured($($extra,)*$(Measured::exact(v[$i])),*)?, $plain($($extra,)*$(v[$i]),*)?)
    }};
}
fn record<T: Float>(
    name: &str,
    material: usize,
    args: &[T],
    sigma: &[T],
) -> Result<Vec<Record<T>>, Box<dyn core::error::Error>> {
    let base = name.trim_end_matches("_propagate").trim_end_matches("_u");
    let linked = name.ends_with("_propagate");
    Ok(match base {
        "group_index" => {
            let (p, m, e, v) = invoke!(
                3,
                derived::group_index,
                derived::group_index_u,
                derived::group_index_propagate,
                args,
                sigma,
                linked,
                [0, 1, 2],
                []
            );
            vec![checked(p, m, e, v, linked)]
        }
        "group_velocity_dispersion" => {
            let (p, m, e, v) = invoke!(
                2,
                derived::group_velocity_dispersion,
                derived::group_velocity_dispersion_u,
                derived::group_velocity_dispersion_propagate,
                args,
                sigma,
                linked,
                [0, 1],
                []
            );
            vec![checked(p, m, e, v, linked)]
        }
        "dispersion_parameter" => {
            let (p, m, e, v) = invoke!(
                2,
                derived::dispersion_parameter,
                derived::dispersion_parameter_u,
                derived::dispersion_parameter_propagate,
                args,
                sigma,
                linked,
                [0, 1],
                []
            );
            vec![checked(p, m, e, v, linked)]
        }
        "abbe_number" => {
            let (p, m, e, v) = invoke!(
                3,
                derived::abbe_number,
                derived::abbe_number_u,
                derived::abbe_number_propagate,
                args,
                sigma,
                linked,
                [0, 1, 2],
                []
            );
            vec![checked(p, m, e, v, linked)]
        }
        "conrady" => {
            let (p, m, e, v) = invoke!(
                4,
                cauchy::conrady,
                cauchy::conrady_u,
                cauchy::conrady_propagate,
                args,
                sigma,
                linked,
                [0, 1, 2, 3],
                []
            );
            vec![checked(p, m, e, v, linked)]
        }
        "absorption_coefficient" => {
            let (p, m, e, v) = invoke!(
                2,
                optical::absorption_coefficient,
                optical::absorption_coefficient_u,
                optical::absorption_coefficient_propagate,
                args,
                sigma,
                linked,
                [0, 1],
                []
            );
            vec![checked(p, m, e, v, linked)]
        }
        "extinction_coefficient" => {
            let (p, m, e, v) = invoke!(
                2,
                optical::extinction_coefficient,
                optical::extinction_coefficient_u,
                optical::extinction_coefficient_propagate,
                args,
                sigma,
                linked,
                [0, 1],
                []
            );
            vec![checked(p, m, e, v, linked)]
        }
        "photon_energy_ev" => {
            let (p, m, e, v) = invoke!(
                1,
                optical::photon_energy_ev,
                optical::photon_energy_ev_u,
                optical::photon_energy_ev_propagate,
                args,
                sigma,
                linked,
                [0],
                []
            );
            vec![checked(p, m, e, v, linked)]
        }
        "wavelength_um" => {
            let (p, m, e, v) = invoke!(
                1,
                optical::wavelength_um,
                optical::wavelength_um_u,
                optical::wavelength_um_propagate,
                args,
                sigma,
                linked,
                [0],
                []
            );
            vec![checked(p, m, e, v, linked)]
        }
        "wavenumber_per_cm" => {
            let (p, m, e, v) = invoke!(
                1,
                optical::wavenumber_per_cm,
                optical::wavenumber_per_cm_u,
                optical::wavenumber_per_cm_propagate,
                args,
                sigma,
                linked,
                [0],
                []
            );
            vec![checked(p, m, e, v, linked)]
        }
        "wavelength_from_wavenumber_um" => {
            let (p, m, e, v) = invoke!(
                1,
                optical::wavelength_from_wavenumber_um,
                optical::wavelength_from_wavenumber_um_u,
                optical::wavelength_from_wavenumber_um_propagate,
                args,
                sigma,
                linked,
                [0],
                []
            );
            vec![checked(p, m, e, v, linked)]
        }
        "frequency_thz" => {
            let (p, m, e, v) = invoke!(
                1,
                optical::frequency_thz,
                optical::frequency_thz_u,
                optical::frequency_thz_propagate,
                args,
                sigma,
                linked,
                [0],
                []
            );
            vec![checked(p, m, e, v, linked)]
        }
        "wavelength_from_frequency_um" => {
            let (p, m, e, v) = invoke!(
                1,
                optical::wavelength_from_frequency_um,
                optical::wavelength_from_frequency_um_u,
                optical::wavelength_from_frequency_um_propagate,
                args,
                sigma,
                linked,
                [0],
                []
            );
            vec![checked(p, m, e, v, linked)]
        }
        "conrady_derivatives" => {
            let (p, m, e, v) = invoke!(
                4,
                cauchy::conrady_derivatives,
                cauchy::conrady_derivatives_u,
                cauchy::conrady_derivatives_propagate,
                args,
                sigma,
                linked,
                [0, 1, 2, 3],
                []
            );
            vec![
                checked(p.n?, m.n?, e.n?, v[0], linked),
                checked(p.dn?, m.dn?, e.dn?, v[1], linked),
                checked(p.d2n?, m.d2n?, e.d2n?, v[2], linked),
            ]
        }
        "permittivity_from_nk" => {
            let (p, m, e, v) = invoke!(
                2,
                optical::permittivity_from_nk,
                optical::permittivity_from_nk_u,
                optical::permittivity_from_nk_propagate,
                args,
                sigma,
                linked,
                [0, 1],
                []
            );
            vec![
                checked(p.re?, m.re?, e.re?, v.re, linked),
                checked(p.im?, m.im?, e.im?, v.im, linked),
            ]
        }
        "drude" => {
            let (p, m, e, v) = invoke!(
                4,
                oscillator::drude,
                oscillator::drude_u,
                oscillator::drude_propagate,
                args,
                sigma,
                linked,
                [0, 1, 2, 3],
                []
            );
            vec![
                checked(p.re?, m.re?, e.re?, v.re, linked),
                checked(p.im?, m.im?, e.im?, v.im, linked),
            ]
        }
        "tauc_lorentz" => {
            let (p, m, e, v) = invoke!(
                6,
                oscillator::tauc_lorentz,
                oscillator::tauc_lorentz_u,
                oscillator::tauc_lorentz_propagate,
                args,
                sigma,
                linked,
                [0, 1, 2, 3, 4, 5],
                []
            );
            vec![
                checked(p.re?, m.re?, e.re?, v.re, linked),
                checked(p.im?, m.im?, e.im?, v.im, linked),
            ]
        }
        "refractive_index" => {
            let (p, m, e, v) = invoke!(
                1,
                materials::refractive_index,
                materials::refractive_index_u,
                materials::refractive_index_propagate,
                args,
                sigma,
                linked,
                [0],
                [materials::MATERIALS.get(material).ok_or("material index")?]
            );
            vec![checked(p, m, e, v, linked)]
        }
        _ => return Err(format!("unknown reference {name}").into()),
    })
}
fn csv(text: &str) -> Result<Vec<f64>, Box<dyn core::error::Error>> {
    Ok(text.split(',').map(str::parse).collect::<Result<_, _>>()?)
}
fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance * expected.abs() + 1e-13,
        "{actual:e} != {expected:e}"
    );
}
#[test]
fn independent_reference_replay_and_plain_bits() -> TestResult {
    for line in include_str!("data/uncertain_reference.tsv")
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
    {
        let cols: Vec<_> = line.split('\t').collect();
        let [
            name,
            material,
            args,
            sigma,
            component,
            value,
            gradient,
            sd,
            tolerance,
        ] = cols.as_slice()
        else {
            return Err("bad reference row".into());
        };
        let args = csv(args)?;
        let sigma = csv(sigma)?;
        let index: usize = component.parse()?;
        let result = record(name, material.parse()?, &args, &sigma)?;
        let row = result.get(index).ok_or("component")?;
        close(row.output.value, value.parse()?, tolerance.parse()?);
        close(row.output.std_dev, sd.parse()?, tolerance.parse()?);
        for (got, want) in row.gradient.iter().zip(csv(gradient)?) {
            close(*got, want, tolerance.parse()?);
        }
        assert_eq!(row.output.value.to_bits(), row.plain.to_bits());
        assert_eq!(row.exact.to_bits(), 0.0_f64.to_bits());
        let v32: Vec<_> = args.iter().map(|v| <f32 as Float>::from_f64(*v)).collect();
        let u32: Vec<_> = sigma.iter().map(|v| <f32 as Float>::from_f64(*v)).collect();
        let result32 = record(name, material.parse()?, &v32, &u32)?;
        let row32 = result32.get(index).ok_or("f32 component")?;
        assert_eq!(row32.output.value.to_bits(), row32.plain.to_bits());
        // Recompute the gradient at the exact f32 nominal inputs in f64, then round once.
        let rounded: Vec<_> = v32.iter().map(|v| f64::from(*v)).collect();
        let rounded_u: Vec<_> = u32.iter().map(|v| f64::from(*v)).collect();
        let promoted = record(name, material.parse()?, &rounded, &rounded_u)?;
        let promoted = promoted.get(index).ok_or("promoted component")?;
        assert_eq!(
            row32.output.std_dev.to_bits(),
            <f32 as Float>::from_f64(promoted.output.std_dev).to_bits()
        );
        for (got, want) in row32.gradient.iter().zip(&promoted.gradient) {
            assert_eq!(got.to_bits(), <f32 as Float>::from_f64(*want).to_bits());
        }
    }
    Ok(())
}
#[test]
fn covariance_validation_and_rank_deficiency() -> TestResult {
    for bad in [f64::NAN, f64::INFINITY, -0.1] {
        assert!(Measured::new(1.0, bad).is_err());
    }
    assert!(Measured::new(f64::NAN, 0.1).is_ok());
    let v = [1.0, 2.0, 0.5];
    let u = [0.1; 3];
    let valid = [[1.0; 3]; 3];
    let result = derived::group_index_propagate(v, u, Some(valid))?;
    close(result.output.std_dev, 0.05, 1e-14);
    for invalid in [
        [[2.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        [[1.0, 0.2, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        [[1.0, 0.9, 0.9], [0.9, 1.0, -0.9], [0.9, -0.9, 1.0]],
        [[1.0, f64::NAN, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    ] {
        assert!(matches!(
            derived::group_index_propagate(v, u, Some(invalid)),
            Err(UncertainError::BadCorrelation { .. })
        ));
    }
    assert!(matches!(
        derived::group_index_propagate(v, [-1.0, 0.1, 0.1], None),
        Err(UncertainError::BadStdDev { input: "lambda" })
    ));
    Ok(())
}
#[test]
fn every_input_limit_names_the_input() -> TestResult {
    for row in record("group_index_u", 0, &[0.001, 1.5, -0.25], &[0.001, 0.0, 0.0])? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("lambda"),
            "group_index: lambda"
        );
    }
    for row in record("group_index_u", 0, &[2.0, 0.001, -0.25], &[0.0, 0.001, 0.0])? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("n"),
            "group_index: n"
        );
    }
    for row in record(
        "group_velocity_dispersion_u",
        0,
        &[0.001, 0.01],
        &[0.001, 0.0],
    )? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("lambda"),
            "group_velocity_dispersion: lambda"
        );
    }
    for row in record("dispersion_parameter_u", 0, &[0.001, 0.01], &[0.001, 0.0])? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("lambda"),
            "dispersion_parameter: lambda"
        );
    }
    for row in record("abbe_number_u", 0, &[0.001, 1.6, 1.4], &[0.001, 0.0, 0.0])? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("n_d"),
            "abbe_number: n_d"
        );
    }
    for row in record("abbe_number_u", 0, &[1.5, 0.001, 1.4], &[0.0, 0.001, 0.0])? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("n_f"),
            "abbe_number: n_f"
        );
    }
    for row in record("abbe_number_u", 0, &[1.5, 1.6, 0.001], &[0.0, 0.0, 0.001])? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("n_c"),
            "abbe_number: n_c"
        );
    }
    for row in record(
        "conrady_u",
        0,
        &[0.001, 1.5, 0.01, 0.001],
        &[0.001, 0.0, 0.0, 0.0],
    )? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("lambda"),
            "conrady: lambda"
        );
    }
    for row in record("absorption_coefficient_u", 0, &[0.001, 1.0], &[0.001, 0.0])? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("k"),
            "absorption_coefficient: k"
        );
    }
    for row in record("absorption_coefficient_u", 0, &[0.1, 0.001], &[0.0, 0.001])? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("lambda"),
            "absorption_coefficient: lambda"
        );
    }
    for row in record("extinction_coefficient_u", 0, &[0.001, 1.0], &[0.001, 0.0])? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("alpha"),
            "extinction_coefficient: alpha"
        );
    }
    for row in record("extinction_coefficient_u", 0, &[0.1, 0.001], &[0.0, 0.001])? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("lambda"),
            "extinction_coefficient: lambda"
        );
    }
    for row in record("photon_energy_ev_u", 0, &[0.001], &[0.001])? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("lambda_um"),
            "photon_energy_ev: lambda_um"
        );
    }
    for row in record("wavelength_um_u", 0, &[0.001], &[0.001])? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("energy_ev"),
            "wavelength_um: energy_ev"
        );
    }
    for row in record("wavenumber_per_cm_u", 0, &[0.001], &[0.001])? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("lambda_um"),
            "wavenumber_per_cm: lambda_um"
        );
    }
    for row in record("wavelength_from_wavenumber_um_u", 0, &[0.001], &[0.001])? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("wavenumber_per_cm"),
            "wavelength_from_wavenumber_um: wavenumber_per_cm"
        );
    }
    for row in record("frequency_thz_u", 0, &[0.001], &[0.001])? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("lambda_um"),
            "frequency_thz: lambda_um"
        );
    }
    for row in record("wavelength_from_frequency_um_u", 0, &[0.001], &[0.001])? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("frequency_thz"),
            "wavelength_from_frequency_um: frequency_thz"
        );
    }
    for row in record(
        "conrady_derivatives_u",
        0,
        &[0.001, 1.5, 0.01, 0.001],
        &[0.001, 0.0, 0.0, 0.0],
    )? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("lambda"),
            "conrady_derivatives: lambda"
        );
    }
    for row in record("permittivity_from_nk_u", 0, &[0.001, 0.1], &[0.001, 0.0])? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("n"),
            "permittivity_from_nk: n"
        );
    }
    for row in record("permittivity_from_nk_u", 0, &[1.5, 0.001], &[0.0, 0.001])? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("k"),
            "permittivity_from_nk: k"
        );
    }
    for row in record(
        "drude_u",
        0,
        &[0.001, 1.5, 2.0, 0.5],
        &[0.001, 0.0, 0.0, 0.0],
    )? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("omega"),
            "drude: omega"
        );
    }
    for row in record(
        "drude_u",
        0,
        &[1.0, 1.5, 0.001, 0.5],
        &[0.0, 0.0, 0.001, 0.0],
    )? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("omega_p"),
            "drude: omega_p"
        );
    }
    for row in record(
        "drude_u",
        0,
        &[1.0, 1.5, 2.0, 0.001],
        &[0.0, 0.0, 0.0, 0.001],
    )? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("gamma"),
            "drude: gamma"
        );
    }
    for row in record(
        "tauc_lorentz_u",
        0,
        &[0.001, 1.5, 2.0, 3.0, 0.5, 0.0001],
        &[0.001, 0.0, 0.0, 0.0, 0.0, 0.0],
    )? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("energy"),
            "tauc_lorentz: energy"
        );
    }
    for row in record(
        "tauc_lorentz_u",
        0,
        &[2.0, 1.5, 0.001, 3.0, 0.5, 1.0],
        &[0.0, 0.0, 0.001, 0.0, 0.0, 0.0],
    )? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("a"),
            "tauc_lorentz: a"
        );
    }
    for row in record(
        "tauc_lorentz_u",
        0,
        &[2.0, 1.5, 2.0, 0.001, 0.0005, 1.0],
        &[0.0, 0.0, 0.0, 0.001, 0.0, 0.0],
    )? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("e0"),
            "tauc_lorentz: e0"
        );
    }
    for row in record(
        "tauc_lorentz_u",
        0,
        &[2.0, 1.5, 2.0, 3.0, 0.001, 1.0],
        &[0.0, 0.0, 0.0, 0.0, 0.001, 0.0],
    )? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("c"),
            "tauc_lorentz: c"
        );
    }
    for row in record(
        "tauc_lorentz_u",
        0,
        &[2.0, 1.5, 2.0, 3.0, 0.5, 0.001],
        &[0.0, 0.0, 0.0, 0.0, 0.0, 0.001],
    )? {
        assert_eq!(
            row.output.warning.map(|w| w.input),
            Some("eg"),
            "tauc_lorentz: eg"
        );
    }
    for m in &materials::MATERIALS {
        for wave in m.range_um {
            let result = materials::refractive_index_u(m, Measured::new(wave, 0.0001)?)?;
            assert_eq!(result.warning.map(|w| w.input), Some("lambda_um"));
        }
    }
    Ok(())
}

fn normal(seed: &mut u64) -> Result<f64, Box<dyn core::error::Error>> {
    fn uniform(seed: &mut u64) -> Result<f64, Box<dyn core::error::Error>> {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        Ok((f64::from(u32::try_from(*seed >> 32)?) + 0.5) / 4_294_967_296.0)
    }
    Ok(libm::sqrt(-2.0 * libm::log(uniform(seed)?))
        * libm::cos(2.0 * core::f64::consts::PI * uniform(seed)?))
}
#[test]
fn corners_and_five_monte_carlo_functions_with_linked_inputs() -> TestResult {
    // Cases include both sides of the Drude and Tauc-Lorentz seams and a zero Conrady coefficient.
    for (name, values, component, seam) in [
        ("group_index", vec![1.0, 1.5, -0.1], 0, false),
        ("conrady_derivatives", vec![1.0, 1.5, 0.0, 0.001], 1, false),
        ("absorption_coefficient", vec![0.1, 1.0], 0, false),
        ("drude", vec![0.9999, 1.5, 2.0, 1.0], 0, true),
        ("drude", vec![1.0001, 1.5, 2.0, 1.0], 1, true),
        (
            "tauc_lorentz",
            vec![0.9999, 1.5, 2.0, 3.0, 0.5, 1.0],
            0,
            true,
        ),
        (
            "tauc_lorentz",
            vec![1.0001, 1.5, 2.0, 3.0, 0.5, 1.0],
            0,
            true,
        ),
    ] {
        for mode in 0..3 {
            let sigma: Vec<_> = values
                .iter()
                .enumerate()
                .map(|(i, _)| if mode == 0 && i > 0 { 0.0 } else { 0.0001 })
                .collect();
            let call = format!("{name}_{}", if mode == 2 { "propagate" } else { "u" });
            let result = record(&call, 0, &values, &sigma)?;
            let predicted = result.get(component).ok_or("component")?;
            if seam {
                assert!(predicted.output.warning.is_some());
            }
            let mut seed = 0x73a9_14bc_ffa9_3331;
            let mut sum = 0.0;
            let mut square = 0.0;
            for _ in 0..60000 {
                let common = normal(&mut seed)?;
                let mut point = Vec::new();
                for (nominal, sd) in values.iter().zip(&sigma) {
                    let independent = normal(&mut seed)?;
                    let noise = if mode == 2 {
                        0.5 * common + libm::sqrt(0.75) * independent
                    } else {
                        independent
                    };
                    point.push(nominal + sd * noise);
                }
                let point: [f64; 6] =
                    core::array::from_fn(|i| point.get(i).copied().unwrap_or(0.0));
                let y = match name {
                    "group_index" => derived::group_index(point[0], point[1], point[2])?,
                    "conrady_derivatives" => {
                        cauchy::conrady_derivatives(point[0], point[1], point[2], point[3])?[1]
                    }
                    "absorption_coefficient" => {
                        optical::absorption_coefficient(point[0], point[1])?
                    }
                    "drude" => {
                        let z = oscillator::drude(point[0], point[1], point[2], point[3])?;
                        if component == 0 { z.re } else { z.im }
                    }
                    _ => {
                        oscillator::tauc_lorentz(
                            point[0], point[1], point[2], point[3], point[4], point[5],
                        )?
                        .re
                    }
                } - predicted.output.value;
                sum += y;
                square += y * y;
            }
            let observed = libm::sqrt((square - sum * sum / 60000.0) / 59999.0);
            assert!(
                predicted.output.std_dev >= 0.99 * observed,
                "{call} mode {mode}: {} < {observed}",
                predicted.output.std_dev
            );
            assert!(
                predicted.output.std_dev <= 1.05 * observed,
                "{call}: excessive std_dev"
            );
        }
    }
    Ok(())
}
#[test]
fn no_fictitious_jumps_and_unavailable_fields_are_independent() -> TestResult {
    // The inventory contains smooth seams and rejected domain boundaries, with no finite jumps.
    for e in [0.999, 1.0, 1.001] {
        let z = oscillator::tauc_lorentz_u(
            Measured::new(e, 0.001)?,
            Measured::exact(1.5),
            Measured::exact(2.0),
            Measured::exact(3.0),
            Measured::exact(0.5),
            Measured::exact(1.0),
        )?;
        assert!(z.re.is_ok() && z.im.is_ok());
    }
    let exact = cauchy::conrady_u(
        Measured::exact(1e-80),
        Measured::exact(1.5),
        Measured::exact(0.0),
        Measured::exact(0.0),
    )?;
    assert!(exact.std_dev.abs() <= 0.0);
    let partial = cauchy::conrady_derivatives_propagate([1e-80, 1.5, 0.0, 0.0], [0.0; 4], None)?;
    assert!(partial.n.is_ok() && partial.dn.is_err() && partial.d2n.is_err());
    let uncertain = cauchy::conrady_derivatives_u(
        Measured::exact(1e-80),
        Measured::new(1.5, 0.1)?,
        Measured::exact(0.0),
        Measured::exact(0.0),
    )?;
    assert!(uncertain.n.is_ok() && uncertain.dn.is_ok() && uncertain.d2n.is_ok());
    let z = oscillator::drude_propagate([1.0, 1.5, 0.0, 0.0], [0.0; 4], None)?;
    assert!(z.re.is_ok() && z.im.is_ok());
    Ok(())
}
#[test]
fn display_contract_and_plain_errors() -> TestResult {
    use ricemath_materials_optical::uncertain::{Unavailable, Warning, WarningKind};
    assert_eq!(
        Measured::new(1.0, -0.1).err().ok_or("error")?.to_string(),
        "std_dev is negative, infinite or NaN"
    );
    let warning = Warning {
        kind: WarningKind::NearLimit,
        input: "lambda",
    };
    let value = Uncertain {
        value: 1.0,
        std_dev: 0.1,
        warning: Some(warning),
    };
    assert_eq!(value.to_string(), "1 +/- 0.1 (warning: near_limit: lambda)");
    assert_eq!(
        Unavailable {
            reason: "lambda has no slope"
        }
        .to_string(),
        "unavailable: lambda has no slope"
    );
    let error = optical::photon_energy_ev_u(Measured::exact(-1.0))
        .err()
        .ok_or("plain error")?;
    assert_eq!(
        error.to_string(),
        optical::photon_energy_ev(-1.0)
            .err()
            .ok_or("plain error")?
            .to_string()
    );
    Ok(())
}
