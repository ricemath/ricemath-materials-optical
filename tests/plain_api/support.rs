//! Shared read-only capture used by the regression test and the explicit baseline generator.
use core::fmt::Write;
use ricemath_materials_optical::{Complex, Error, Float};
use ricemath_materials_optical::{
    cauchy, derived, forms, optical, oscillator, polynomial, sellmeier,
};
use std::fs;
use std::path::Path;

fn normalized(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn rust_signatures(module: &str, source: &str, out: &mut Vec<String>) {
    let mut lines = source.lines();
    while let Some(line) = lines.next() {
        let line = line.trim();
        let trait_method = module == "Float" && line.starts_with("fn ") && line.ends_with(';');
        if !(line.starts_with("pub fn ") || line.starts_with("pub const fn ") || trait_method) {
            continue;
        }
        let mut signature = line.to_owned();
        if !trait_method {
            while !signature.contains('{') {
                let Some(next) = lines.next() else { break };
                signature.push(' ');
                signature.push_str(next.trim());
            }
        }
        let signature = normalized(
            signature
                .split('{')
                .next()
                .unwrap_or_default()
                .trim_end_matches(';'),
        );
        let name = signature
            .split("fn ")
            .nth(1)
            .unwrap_or_default()
            .split(['<', '('])
            .next()
            .unwrap_or_default();
        out.push(format!("rust\t{module}::{name}\t{signature}"));
    }
}

pub(crate) fn signatures(root: &Path) -> std::io::Result<String> {
    let mut out = Vec::new();
    for entry in fs::read_dir(root.join("src"))? {
        let path = entry?.path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let module = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        let source = fs::read_to_string(&path)?;
        if module == "float" {
            rust_signatures(
                "Float",
                source.split("macro_rules!").next().unwrap_or_default(),
                &mut out,
            );
        } else {
            rust_signatures(
                if module == "complex" {
                    "Complex"
                } else {
                    module
                },
                &source,
                &mut out,
            );
        }
        if module == "lib" || module == "batch" {
            for declaration in source.lines().filter(|line| line.starts_with("pub mod ")) {
                out.push(format!("module\t{module}\t{}", normalized(declaration)));
            }
            let mut lines = source.lines();
            while let Some(line) = lines.next() {
                if line.starts_with("pub use ") {
                    let mut item = line.to_owned();
                    while !item.ends_with(';') {
                        let Some(next) = lines.next() else { break };
                        item.push(' ');
                        item.push_str(next.trim());
                    }
                    let item = normalized(&item);
                    let item = item.trim_start_matches("pub use ").trim_end_matches(';');
                    if let Some((prefix, names)) = item.split_once("::{") {
                        for name in names
                            .trim_end_matches('}')
                            .split(',')
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                        {
                            out.push(format!("export\t{module}\t{prefix}::{name}"));
                        }
                    } else {
                        out.push(format!("export\t{module}\t{item}"));
                    }
                }
            }
        }
    }
    rust_signatures(
        "batch",
        &fs::read_to_string(root.join("src/batch/dispatch.rs"))?,
        &mut out,
    );
    let header = fs::read_to_string(root.join("capi/include/ricemath_materialsoptical.h"))?;
    for line in header
        .lines()
        .filter(|line| line.contains(" rm_materialsoptical_") && line.ends_with(';'))
    {
        out.push(format!("c\t{}", normalized(line)));
    }
    out.sort();
    out.dedup();
    Ok(out.join("\n") + "\n")
}

type Values<T> = Vec<(String, Vec<T>)>;

macro_rules! scalar {
    ($out:expr, $name:expr, $value:expr) => {
        $out.push(($name.to_owned(), vec![$value?]));
    };
}
macro_rules! triple {
    ($out:expr, $name:expr, $value:expr) => {
        $out.push(($name.to_owned(), $value?.to_vec()));
    };
}
macro_rules! complex {
    ($out:expr, $name:expr, $value:expr) => {{
        let value = $value?;
        $out.push(($name.to_owned(), vec![value.re, value.im]));
    }};
}

fn dispersion<T: Float>(x: T, out: &mut Values<T>) -> Result<(), Error> {
    let f = T::from_f64;
    let terms = [[f(0.3), f(0.1)], [f(0.2), f(0.2)]];
    scalar!(out, "sellmeier::sellmeier", sellmeier(x, f(0.2), &terms));
    scalar!(
        out,
        "sellmeier::sellmeier2",
        sellmeier::sellmeier2(x, f(0.2), &terms)
    );
    triple!(
        out,
        "sellmeier::sellmeier_derivatives",
        sellmeier::sellmeier_derivatives(x, f(0.2), &terms)
    );
    let powers = [[f(0.01), f(-2.0)], [f(0.001), f(-4.0)]];
    scalar!(out, "cauchy::cauchy", cauchy(x, f(1.5), &powers));
    triple!(
        out,
        "cauchy::cauchy_derivatives",
        cauchy::cauchy_derivatives(x, f(1.5), &powers)
    );
    scalar!(
        out,
        "cauchy::conrady",
        cauchy::conrady(x, f(1.5), f(0.01), f(0.001))
    );
    triple!(
        out,
        "cauchy::conrady_derivatives",
        cauchy::conrady_derivatives(x, f(1.5), f(0.01), f(0.001))
    );
    let c = [f(1.5), f(0.01), f(0.001), f(0.002), f(0.003), f(0.004)];
    scalar!(out, "cauchy::herzberger", cauchy::herzberger(x, &c));
    triple!(
        out,
        "cauchy::herzberger_derivatives",
        cauchy::herzberger_derivatives(x, &c)
    );
    scalar!(
        out,
        "polynomial::polynomial",
        polynomial(x, f(2.0), &powers)
    );
    triple!(
        out,
        "polynomial::polynomial_derivatives",
        polynomial::polynomial_derivatives(x, f(2.0), &powers)
    );
    let mut c4 = [T::ZERO; 17];
    for (slot, val) in c4
        .iter_mut()
        .zip([2.0, 0.1, 2.0, 0.1, 2.0, 0.2, 2.0, 0.2, 2.0, 0.01, -2.0])
    {
        *slot = f(val);
    }
    scalar!(out, "polynomial::formula4", polynomial::formula4(x, &c4));
    triple!(
        out,
        "polynomial::formula4_derivatives",
        polynomial::formula4_derivatives(x, &c4)
    );
    special_forms(x, out)?;
    Ok(())
}

fn special_forms<T: Float>(x: T, out: &mut Values<T>) -> Result<(), Error> {
    let f = T::from_f64;
    let mut c4 = [T::ZERO; 17];
    for (slot, val) in c4.iter_mut().zip([2.0, 0.1, 2.0, 0.1, 2.0]) {
        *slot = f(val);
    }
    let gas = [[f(0.01), f(10.0)], [f(0.02), f(20.0)]];
    scalar!(out, "forms::gas", forms::gas(x, f(0.01), &gas));
    triple!(
        out,
        "forms::gas_derivatives",
        forms::gas_derivatives(x, f(0.01), &gas)
    );
    let retro = [f(0.1), f(0.01), f(0.02), f(0.001)];
    scalar!(out, "forms::retro", forms::retro(x, &retro));
    triple!(
        out,
        "forms::retro_derivatives",
        forms::retro_derivatives(x, &retro)
    );
    let exotic = [f(2.0), f(0.1), f(0.02), f(0.01), f(0.1), f(0.2)];
    scalar!(out, "forms::exotic", forms::exotic(x, &exotic));
    triple!(
        out,
        "forms::exotic_derivatives",
        forms::exotic_derivatives(x, &exotic)
    );
    scalar!(
        out,
        "formula::evaluate",
        ricemath_materials_optical::evaluate(4, &c4, x)
    );
    Ok(())
}

fn conversions<T: Float>(x: T, out: &mut Values<T>) -> Result<(), Error> {
    let f = T::from_f64;
    complex!(
        out,
        "optical::nk_from_permittivity",
        optical::nk_from_permittivity(Complex::new(x, f(0.2)))
    );
    complex!(
        out,
        "optical::permittivity_from_nk",
        optical::permittivity_from_nk(x, f(0.1))
    );
    scalar!(
        out,
        "optical::absorption_coefficient",
        optical::absorption_coefficient(f(0.02), x)
    );
    scalar!(
        out,
        "optical::extinction_coefficient",
        optical::extinction_coefficient(f(0.02), x)
    );
    scalar!(
        out,
        "optical::photon_energy_ev",
        optical::photon_energy_ev(x)
    );
    scalar!(out, "optical::wavelength_um", optical::wavelength_um(x));
    scalar!(
        out,
        "optical::wavenumber_per_cm",
        optical::wavenumber_per_cm(x)
    );
    scalar!(
        out,
        "optical::wavelength_from_wavenumber_um",
        optical::wavelength_from_wavenumber_um(x)
    );
    scalar!(out, "optical::frequency_thz", optical::frequency_thz(x));
    scalar!(
        out,
        "optical::wavelength_from_frequency_um",
        optical::wavelength_from_frequency_um(x)
    );
    scalar!(
        out,
        "derived::group_index",
        derived::group_index(x, f(1.5), f(-0.01))
    );
    scalar!(
        out,
        "derived::group_velocity_dispersion",
        derived::group_velocity_dispersion(x, f(0.01))
    );
    scalar!(
        out,
        "derived::dispersion_parameter",
        derived::dispersion_parameter(x, f(0.01))
    );
    scalar!(
        out,
        "derived::abbe_number",
        derived::abbe_number(x + T::ONE, f(1.6), f(1.5))
    );
    Ok(())
}

fn models<T: Float>(x: T, out: &mut Values<T>) -> Result<(), Error> {
    let f = T::from_f64;
    complex!(
        out,
        "oscillator::drude",
        oscillator::drude(x, f(1.5), f(2.0), f(0.1))
    );
    complex!(
        out,
        "oscillator::lorentz",
        oscillator::lorentz(x, f(1.5), &[[f(0.3), f(3.0), f(0.2)]])
    );
    complex!(
        out,
        "oscillator::drude_lorentz",
        oscillator::drude_lorentz(x, f(2.0), f(0.3), f(0.1), &[[f(0.2), f(3.0), f(0.2)]])
    );
    complex!(
        out,
        "oscillator::tauc_lorentz",
        oscillator::tauc_lorentz(x, f(1.5), f(2.0), f(3.0), f(0.5), f(0.4))
    );
    complex!(
        out,
        "brendel_bormann::brendel_bormann",
        ricemath_materials_optical::brendel_bormann(
            x,
            f(2.0),
            f(0.3),
            f(0.1),
            &[[f(0.2), f(3.0), f(0.2), f(0.3)]]
        )
    );
    complex!(
        out,
        "tabulated::interpolate_nk",
        ricemath_materials_optical::interpolate_nk(
            x,
            &[[f(0.5), f(1.5), f(0.1)], [f(2.0), f(1.6), f(0.2)]]
        )
    );
    scalar!(
        out,
        "tabulated::kk_eps1",
        ricemath_materials_optical::tabulated::kk_eps1(
            x,
            f(1.5),
            &[[f(0.25), T::ZERO], [f(2.0), f(0.2)], [f(4.0), T::ZERO]]
        )
    );
    if let Some(material) = ricemath_materials_optical::material(0) {
        scalar!(
            out,
            "materials::refractive_index",
            ricemath_materials_optical::refractive_index(material, x)
        );
    }
    Ok(())
}

fn helpers<T: Float>(x: T, out: &mut Values<T>) {
    let z = Complex::new(x, T::HALF);
    for (name, value) in [
        ("Complex::new", z),
        ("Complex::real", Complex::real(x)),
        ("Complex::conj", z.conj()),
        ("Complex::scale", z.scale(T::TWO)),
    ] {
        out.push((name.to_owned(), vec![value.re, value.im]));
    }
    for (name, value) in [
        ("Complex::norm_sqr", z.norm_sqr()),
        ("Complex::abs", z.abs()),
        ("Float::from_f64", T::from_f64(x.to_f64())),
        ("Float::abs", Float::abs(-x)),
        ("Float::sqrt", Float::sqrt(x)),
        ("Float::powf", Float::powf(x, T::HALF)),
        ("Float::exp", Float::exp(x)),
        ("Float::ln", Float::ln(x)),
        ("Float::hypot", Float::hypot(x, T::HALF)),
        ("Float::sin", Float::sin(x)),
        ("Float::cos", Float::cos(x)),
        ("Float::atan2", Float::atan2(x, T::HALF)),
        ("Float::fma", Float::fma(x, T::HALF, T::ONE)),
    ] {
        out.push((name.to_owned(), vec![value]));
    }
}

fn cases<T: Float>() -> Result<Values<T>, Error> {
    let mut all = Vec::new();
    for x in [0.75, 1.0, 1.5] {
        let mut values = Vec::new();
        helpers(T::from_f64(x), &mut values);
        dispersion(T::from_f64(x), &mut values)?;
        conversions(T::from_f64(x), &mut values)?;
        models(T::from_f64(x), &mut values)?;
        for (name, value) in values {
            all.push((format!("{name}\t{x}"), value));
        }
    }
    Ok(all)
}

pub(crate) fn snapshot(root: &Path) -> Result<String, Box<dyn core::error::Error>> {
    let mut text = String::from(
        "# Plain API v1: generated by cargo bench --bench plain_snapshot; do not edit.\n",
    );
    text.push_str(&signatures(root)?);
    for (name, values) in cases::<f64>()? {
        let bits = values
            .iter()
            .map(|v| format!("{:016x}", v.to_bits()))
            .collect::<Vec<_>>()
            .join(",");
        writeln!(text, "bits\tf64\t{name}\t{bits}")?;
    }
    for (name, values) in cases::<f32>()? {
        let bits = values
            .iter()
            .map(|v| format!("{:08x}", v.to_bits()))
            .collect::<Vec<_>>()
            .join(",");
        writeln!(text, "bits\tf32\t{name}\t{bits}")?;
    }
    for x in [0.75_f32, 1.0, 1.5] {
        let wide = Float::to_f64(x);
        writeln!(
            text,
            "bits\tf32\tFloat::to_f64\t{x}\t{:016x}",
            wide.to_bits()
        )?;
        let double = Float::to_f64(f64::from(x));
        writeln!(
            text,
            "bits\tf64\tFloat::to_f64\t{x}\t{:016x}",
            double.to_bits()
        )?;
    }
    Ok(text)
}
