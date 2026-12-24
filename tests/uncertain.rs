//! Independent reference replay, API preservation, boundaries and sampling validation.
use ricemath_materials_optical::{
    Complex, Float, cauchy, derived, materials, optical, oscillator,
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
macro_rules! case {
    ($module:ident,$plain:ident,$measured:ident,$prop:ident,$n:literal,$args:ident,$sigma:ident,$linked:ident,[$($i:tt),*], scalar) => {{
        let (p,m,e,v) = invoke!($n,$module::$plain,$module::$measured,$module::$prop,$args,$sigma,$linked,[$($i),*],[]);
        vec![checked(p,m,e,v,$linked)]
    }};
    ($module:ident,$plain:ident,$measured:ident,$prop:ident,$n:literal,$args:ident,$sigma:ident,$linked:ident,[$($i:tt),*], complex) => {{
        let (p,m,e,v) = invoke!($n,$module::$plain,$module::$measured,$module::$prop,$args,$sigma,$linked,[$($i),*],[]);
        vec![checked(p.re?,m.re?,e.re?,v.re,$linked),checked(p.im?,m.im?,e.im?,v.im,$linked)]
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
    if let Some(result) = record_derived(base, args, sigma, linked)? {
        return Ok(result);
    }
    if let Some(result) = record_optical(base, args, sigma, linked)? {
        return Ok(result);
    }
    Ok(match base {
        "conrady" => case!(
            cauchy,
            conrady,
            conrady_u,
            conrady_propagate,
            4,
            args,
            sigma,
            linked,
            [0, 1, 2, 3],
            scalar
        ),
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
        "drude" => case!(
            oscillator,
            drude,
            drude_u,
            drude_propagate,
            4,
            args,
            sigma,
            linked,
            [0, 1, 2, 3],
            complex
        ),
        "tauc_lorentz" => case!(
            oscillator,
            tauc_lorentz,
            tauc_lorentz_u,
            tauc_lorentz_propagate,
            6,
            args,
            sigma,
            linked,
            [0, 1, 2, 3, 4, 5],
            complex
        ),
        "refractive_index" => {
            let m = materials::MATERIALS.get(material).ok_or("material index")?;
            let (p, m, e, v) = invoke!(
                1,
                materials::refractive_index,
                materials::refractive_index_u,
                materials::refractive_index_propagate,
                args,
                sigma,
                linked,
                [0],
                [m]
            );
            vec![checked(p, m, e, v, linked)]
        }
        "nk_from_permittivity" => {
            let v: [T; 2] = args.try_into()?;
            let u: [T; 2] = sigma.try_into()?;
            let r = if linked {
                Some(core::array::from_fn(|i| {
                    core::array::from_fn(|j| T::from_f64(if i == j { 1.0 } else { 0.25 }))
                }))
            } else {
                None
            };
            let p = optical::nk_from_permittivity_propagate(v, u, r)?;
            let m = optical::nk_from_permittivity_u(Complex {
                re: Measured::new(v[0], u[0])?,
                im: Measured::new(v[1], u[1])?,
            })?;
            let e = optical::nk_from_permittivity_u(Complex {
                re: Measured::exact(v[0]),
                im: Measured::exact(v[1]),
            })?;
            let plain = optical::nk_from_permittivity(Complex::new(v[0], v[1]))?;
            vec![
                checked(p.re?, m.re?, e.re?, plain.re, linked),
                checked(p.im?, m.im?, e.im?, plain.im, linked),
            ]
        }
        _ => return Err(format!("unknown reference {name}").into()),
    })
}
fn record_derived<T: Float>(
    base: &str,
    args: &[T],
    sigma: &[T],
    linked: bool,
) -> Result<Option<Vec<Record<T>>>, Box<dyn core::error::Error>> {
    Ok(Some(match base {
        "group_index" => case!(
            derived,
            group_index,
            group_index_u,
            group_index_propagate,
            3,
            args,
            sigma,
            linked,
            [0, 1, 2],
            scalar
        ),
        "group_velocity_dispersion" => case!(
            derived,
            group_velocity_dispersion,
            group_velocity_dispersion_u,
            group_velocity_dispersion_propagate,
            2,
            args,
            sigma,
            linked,
            [0, 1],
            scalar
        ),
        "dispersion_parameter" => case!(
            derived,
            dispersion_parameter,
            dispersion_parameter_u,
            dispersion_parameter_propagate,
            2,
            args,
            sigma,
            linked,
            [0, 1],
            scalar
        ),
        "abbe_number" => case!(
            derived,
            abbe_number,
            abbe_number_u,
            abbe_number_propagate,
            3,
            args,
            sigma,
            linked,
            [0, 1, 2],
            scalar
        ),
        _ => return Ok(None),
    }))
}

fn record_optical<T: Float>(
    base: &str,
    args: &[T],
    sigma: &[T],
    linked: bool,
) -> Result<Option<Vec<Record<T>>>, Box<dyn core::error::Error>> {
    if let Some(result) = record_conversions(base, args, sigma, linked)? {
        return Ok(Some(result));
    }
    Ok(Some(match base {
        "absorption_coefficient" => case!(
            optical,
            absorption_coefficient,
            absorption_coefficient_u,
            absorption_coefficient_propagate,
            2,
            args,
            sigma,
            linked,
            [0, 1],
            scalar
        ),
        "extinction_coefficient" => case!(
            optical,
            extinction_coefficient,
            extinction_coefficient_u,
            extinction_coefficient_propagate,
            2,
            args,
            sigma,
            linked,
            [0, 1],
            scalar
        ),
        "permittivity_from_nk" => case!(
            optical,
            permittivity_from_nk,
            permittivity_from_nk_u,
            permittivity_from_nk_propagate,
            2,
            args,
            sigma,
            linked,
            [0, 1],
            complex
        ),
        "nk_from_permittivity" => {
            // The plain function takes one complex argument, so the macro form does not fit.
            let v: [T; 2] = args.try_into()?;
            let u: [T; 2] = sigma.try_into()?;
            let r = if linked {
                Some(core::array::from_fn(|i| {
                    core::array::from_fn(|j| T::from_f64(if i == j { 1.0 } else { 0.25 }))
                }))
            } else {
                None
            };
            let p = optical::nk_from_permittivity_propagate(v, u, r)?;
            let m = optical::nk_from_permittivity_u(
                Measured::new(v[0], u[0])?,
                Measured::new(v[1], u[1])?,
            )?;
            let e = optical::nk_from_permittivity_u(Measured::exact(v[0]), Measured::exact(v[1]))?;
            let plain = optical::nk_from_permittivity(ricemath_materials_optical::Complex::new(
                v[0], v[1],
            ))?;
            vec![
                checked(p.re?, m.re?, e.re?, plain.re, linked),
                checked(p.im?, m.im?, e.im?, plain.im, linked),
            ]
        }
        _ => return Ok(None),
    }))
}
fn record_conversions<T: Float>(
    base: &str,
    args: &[T],
    sigma: &[T],
    linked: bool,
) -> Result<Option<Vec<Record<T>>>, Box<dyn core::error::Error>> {
    Ok(Some(match base {
        "photon_energy_ev" => case!(
            optical,
            photon_energy_ev,
            photon_energy_ev_u,
            photon_energy_ev_propagate,
            1,
            args,
            sigma,
            linked,
            [0],
            scalar
        ),
        "wavelength_um" => case!(
            optical,
            wavelength_um,
            wavelength_um_u,
            wavelength_um_propagate,
            1,
            args,
            sigma,
            linked,
            [0],
            scalar
        ),
        "wavenumber_per_cm" => case!(
            optical,
            wavenumber_per_cm,
            wavenumber_per_cm_u,
            wavenumber_per_cm_propagate,
            1,
            args,
            sigma,
            linked,
            [0],
            scalar
        ),
        "wavelength_from_wavenumber_um" => case!(
            optical,
            wavelength_from_wavenumber_um,
            wavelength_from_wavenumber_um_u,
            wavelength_from_wavenumber_um_propagate,
            1,
            args,
            sigma,
            linked,
            [0],
            scalar
        ),
        "frequency_thz" => case!(
            optical,
            frequency_thz,
            frequency_thz_u,
            frequency_thz_propagate,
            1,
            args,
            sigma,
            linked,
            [0],
            scalar
        ),
        "wavelength_from_frequency_um" => case!(
            optical,
            wavelength_from_frequency_um,
            wavelength_from_frequency_um_u,
            wavelength_from_frequency_um_propagate,
            1,
            args,
            sigma,
            linked,
            [0],
            scalar
        ),
        _ => return Ok(None),
    }))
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
    for (name, mut v, limits) in boundary_cases() {
        for (i, &bounded) in limits.iter().enumerate() {
            if !bounded {
                continue;
            }
            let mut sigma = vec![0.0; v.len()];
            let original = *v.get(i).ok_or("input")?;
            *v.get_mut(i).ok_or("input")? = 0.001;
            *sigma.get_mut(i).ok_or("input")? = 0.001;
            if name == "tauc_lorentz_u" && i == 3 {
                *v.get_mut(4).ok_or("width")? = 0.0005;
            }
            let expected = limits_name(name, i)?;
            for row in record(name, 0, &v, &sigma)? {
                assert_eq!(
                    row.output.warning.map(|w| w.input),
                    Some(expected),
                    "{name}: {expected}"
                );
            }
            *v.get_mut(i).ok_or("input")? = original;
            if name == "tauc_lorentz_u" && i == 3 {
                *v.get_mut(4).ok_or("width")? = 0.5;
            }
        }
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
    for (name, values, component, seam) in sampling_cases() {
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
    // A nominal value outside the range gives the plain InvalidInput, wrapped unchanged.
    assert!(matches!(
        error,
        UncertainError::Plain(ricemath_materials_optical::Error::InvalidInput { .. })
    ));
    assert_eq!(
        error.to_string(),
        optical::photon_energy_ev(-1.0)
            .err()
            .ok_or("plain error")?
            .to_string()
    );
    Ok(())
}

fn sampling_cases() -> [(&'static str, Vec<f64>, usize, bool); 7] {
    [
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
    ]
}

fn boundary_cases() -> Vec<(&'static str, Vec<f64>, Vec<bool>)> {
    vec![
        (
            "conrady_u",
            vec![1.0, 1.5, 0.01, 0.001],
            vec![true, false, false, false],
        ),
        (
            "conrady_derivatives_u",
            vec![1.0, 1.5, 0.01, 0.001],
            vec![true, false, false, false],
        ),
        (
            "group_index_u",
            vec![2.0, 1.5, -0.25],
            vec![true, true, false],
        ),
        (
            "group_velocity_dispersion_u",
            vec![1.0, 0.01],
            vec![true, false],
        ),
        ("dispersion_parameter_u", vec![1.0, 0.01], vec![true, false]),
        ("abbe_number_u", vec![1.5, 1.6, 1.4], vec![true; 3]),
        ("absorption_coefficient_u", vec![0.1, 1.0], vec![true; 2]),
        ("extinction_coefficient_u", vec![0.1, 1.0], vec![true; 2]),
        ("permittivity_from_nk_u", vec![1.5, 0.1], vec![true; 2]),
        ("photon_energy_ev_u", vec![1.0], vec![true]),
        ("wavelength_um_u", vec![1.0], vec![true]),
        ("wavenumber_per_cm_u", vec![1.0], vec![true]),
        ("wavelength_from_wavenumber_um_u", vec![1.0], vec![true]),
        ("frequency_thz_u", vec![1.0], vec![true]),
        ("wavelength_from_frequency_um_u", vec![1.0], vec![true]),
        (
            "drude_u",
            vec![1.0, 1.5, 2.0, 0.5],
            vec![true, false, true, true],
        ),
        (
            "tauc_lorentz_u",
            vec![2.0, 1.5, 2.0, 3.0, 0.5, 1.0],
            vec![true, false, true, true, true, true],
        ),
    ]
}
fn limits_name(name: &str, index: usize) -> Result<&'static str, Box<dyn core::error::Error>> {
    let names: &[&str] = match name {
        "drude_u" => &["omega", "eps_inf", "omega_p", "gamma"],
        "tauc_lorentz_u" => &["energy", "eps_inf", "a", "e0", "c", "eg"],
        "conrady_u" | "conrady_derivatives_u" => &["lambda", "a", "b", "c"],
        "group_index_u" => &["lambda", "n", "dn_dlambda"],
        "group_velocity_dispersion_u" | "dispersion_parameter_u" => &["lambda", "d2n_dlambda2"],
        "abbe_number_u" => &["n_d", "n_f", "n_c"],
        "permittivity_from_nk_u" => &["n", "k"],
        "absorption_coefficient_u" => &["k", "lambda"],
        "extinction_coefficient_u" => &["alpha", "lambda"],
        "wavelength_um_u" => &["energy_ev"],
        "wavelength_from_wavenumber_um_u" => &["wavenumber_per_cm"],
        "wavelength_from_frequency_um_u" => &["frequency_thz"],
        _ => &["lambda_um"],
    };
    Ok(*names.get(index).ok_or("input name")?)
}

#[test]
fn nk_from_permittivity_propagation_matches_closed_forms() -> TestResult {
    use ricemath_materials_optical::Complex;
    for (re, im) in [(-4.0_f64, 0.5), (0.0, 2.0), (2.0, 0.5), (3.0, 0.0)] {
        let plain = optical::nk_from_permittivity(Complex::new(re, im))?;
        let u = [0.01, 0.02];
        let r = [[1.0, 0.25], [0.25, 1.0]];
        let out = optical::nk_from_permittivity_propagate([re, im], u, Some(r))?;
        let m = re.hypot(im);
        // d sqrt(eps) / d eps = 1 / (2 sqrt(eps)); the components follow from (n - i k) / (2 m).
        let expected = [
            [plain.re / (2.0 * m), plain.im / (2.0 * m)],
            [-plain.im / (2.0 * m), plain.re / (2.0 * m)],
        ];
        for (field, value, slopes) in [
            (out.re, plain.re, expected[0]),
            (out.im, plain.im, expected[1]),
        ] {
            let p = field?;
            assert_eq!(p.output.value.to_bits(), value.to_bits());
            let mut variance = 0.0;
            for i in 0..2 {
                close(p.gradient[i], slopes[i], 1e-14);
                for j in 0..2 {
                    variance += slopes[i] * slopes[j] * u[i] * u[j] * r[i][j];
                }
            }
            close(p.output.std_dev, variance.sqrt(), 1e-14);
        }
        let exact = optical::nk_from_permittivity_u(Measured::exact(re), Measured::exact(im))?;
        assert_eq!(exact.re?.std_dev, 0.0);
        assert_eq!(exact.im?.std_dev, 0.0);
    }
    // The seam eps.re = 0 is smooth for eps.im > 0: both slopes have size 1 / (2 sqrt(2 im)).
    let seam = optical::nk_from_permittivity_propagate([0.0, 2.0], [0.0; 2], None)?;
    close(seam.re?.gradient[0], 0.25, 1e-14);
    close(seam.im?.gradient[0], -0.25, 1e-14);
    Ok(())
}

#[test]
fn nk_from_permittivity_errors_and_warnings() -> TestResult {
    assert!(matches!(
        optical::nk_from_permittivity_propagate([1.0, 1.0], [f64::NAN, 0.0], None),
        Err(UncertainError::BadStdDev { input: "eps.re" })
    ));
    assert!(matches!(
        optical::nk_from_permittivity_propagate([1.0, 1.0], [0.0, -1.0], None),
        Err(UncertainError::BadStdDev { input: "eps.im" })
    ));
    assert!(matches!(
        optical::nk_from_permittivity_propagate([1.0, -0.5], [0.0; 2], None),
        Err(UncertainError::Plain(_))
    ));
    // The singular origin has no finite slope: every output is unavailable.
    assert!(matches!(
        optical::nk_from_permittivity_propagate([0.0, 0.0], [0.1; 2], None),
        Err(UncertainError::Unavailable(_))
    ));
    // eps.im within two standard deviations of its limit gives near_limit; eps.re has no limit.
    let near = optical::nk_from_permittivity_propagate([1.0, 0.1], [0.5, 0.06], None)?;
    let warning = near.re?.output.warning.ok_or("warning")?;
    assert_eq!(warning.input, "eps.im");
    let far = optical::nk_from_permittivity_propagate([1.0, 1.0], [0.5, 0.1], None)?;
    assert!(far.re?.output.warning.is_none());
    Ok(())
}
