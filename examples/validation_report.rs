//! Replays the public-function fixtures to write a JSON report to the first argument's path.
//! The shared test helper rejects a failed row before writing.

#[path = "../tests/common/mod.rs"]
mod common;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    cases::run()
}

mod cases {
    use crate::common::{self, Out, Report};
    use ricemath_materials_optical::cauchy::{
        cauchy_derivatives, conrady_derivatives, herzberger_derivatives,
    };
    use ricemath_materials_optical::forms::{
        exotic_derivatives, gas_derivatives, retro_derivatives,
    };
    use ricemath_materials_optical::optical::{
        extinction_coefficient, frequency_thz, wavelength_from_frequency_um,
        wavelength_from_wavenumber_um, wavenumber_per_cm,
    };
    use ricemath_materials_optical::oscillator::tauc_lorentz;
    use ricemath_materials_optical::polynomial::{formula4_derivatives, polynomial_derivatives};
    use ricemath_materials_optical::tabulated::kk_eps1;
    use ricemath_materials_optical::{
        Complex, Error, Float, MATERIALS, abbe_number, absorption_coefficient,
        absorption_coefficient_batch, brendel_bormann, cauchy, conrady, dispersion_parameter,
        drude, drude_lorentz, evaluate, exotic, find, formula4, gas, group_index,
        group_velocity_dispersion, herzberger, interpolate_nk, lorentz, material,
        nk_from_permittivity, parse_formula, parse_tabulated, permittivity_from_nk,
        photon_energy_ev, photon_energy_ev_batch, polynomial, refractive_index, retro, sellmeier,
        sellmeier_derivatives, sellmeier2, wavelength_um,
    };

    type Row<T> = Result<Out<T>, Error>;

    fn missing_argument() -> Error {
        Error::InvalidInput {
            name: "fixture",
            reason: "missing or invalid report argument",
        }
    }

    fn arg<T: Copy>(a: &[T], i: usize) -> Result<T, Error> {
        a.get(i).copied().ok_or_else(missing_argument)
    }

    fn tail<T>(a: &[T], i: usize) -> Result<&[T], Error> {
        a.get(i..).ok_or_else(missing_argument)
    }

    fn coefficients<T: Copy, const N: usize>(a: &[T]) -> Result<[T; N], Error> {
        a.get(1..=N)
            .and_then(|c| c.try_into().ok())
            .ok_or_else(missing_argument)
    }

    fn bb<T: Float>(a: &[T], _: &str) -> Row<T> {
        // The invalid-oscillator rows keep the first strength in `a[4]` before the four fields.
        let flat = if a.len() == 9 {
            tail(a, 5)?
        } else {
            tail(a, 4)?
        };
        brendel_bormann(
            arg(a, 0)?,
            arg(a, 1)?,
            arg(a, 2)?,
            arg(a, 3)?,
            &common::rows_of::<T, 4>(flat),
        )
        .map(common::pair)
    }

    fn fc<T: Float>(a: &[T], _: &str) -> Row<T> {
        cauchy(
            arg(a, 0)?,
            arg(a, 1)?,
            &common::rows_of::<T, 2>(tail(a, 2)?),
        )
        .map(common::one)
    }

    fn fk<T: Float>(a: &[T], _: &str) -> Row<T> {
        conrady(arg(a, 0)?, arg(a, 1)?, arg(a, 2)?, arg(a, 3)?).map(common::one)
    }

    fn fh<T: Float>(a: &[T], _: &str) -> Row<T> {
        let c: [T; 6] = coefficients(a)?;
        herzberger(arg(a, 0)?, &c).map(common::one)
    }

    fn ng<T: Float>(a: &[T], _: &str) -> Row<T> {
        group_index(arg(a, 0)?, arg(a, 1)?, arg(a, 2)?).map(common::one)
    }

    fn gvd<T: Float>(a: &[T], _: &str) -> Row<T> {
        group_velocity_dispersion(arg(a, 0)?, arg(a, 1)?).map(common::one)
    }

    fn dp<T: Float>(a: &[T], _: &str) -> Row<T> {
        dispersion_parameter(arg(a, 0)?, arg(a, 1)?).map(common::one)
    }

    fn abbe<T: Float>(a: &[T], _: &str) -> Row<T> {
        abbe_number(arg(a, 0)?, arg(a, 1)?, arg(a, 2)?).map(common::one)
    }

    fn gas_row<T: Float>(a: &[T], _: &str) -> Row<T> {
        gas(
            arg(a, 0)?,
            arg(a, 1)?,
            &common::rows_of::<T, 2>(tail(a, 2)?),
        )
        .map(common::one)
    }

    fn retro_row<T: Float>(a: &[T], _: &str) -> Row<T> {
        let c: [T; 4] = coefficients(a)?;
        retro(arg(a, 0)?, &c).map(common::one)
    }

    fn exotic_row<T: Float>(a: &[T], _: &str) -> Row<T> {
        let c: [T; 6] = coefficients(a)?;
        exotic(arg(a, 0)?, &c).map(common::one)
    }

    fn dispatch<T: Float>(a: &[T], s: &str) -> Row<T> {
        let formula = u8::try_from(common::index(s)).map_err(|_| missing_argument())?;
        evaluate(formula, tail(a, 2)?, arg(a, 1)?).map(common::one)
    }

    fn index_row<T: Float>(a: &[T], s: &str) -> Row<T> {
        let record = MATERIALS
            .get(common::index(s))
            .ok_or_else(missing_argument)?;
        refractive_index(record, arg(a, 1)?).map(common::one)
    }

    fn nk<T: Float>(a: &[T], _: &str) -> Row<T> {
        nk_from_permittivity(Complex::new(arg(a, 0)?, arg(a, 1)?)).map(common::pair)
    }

    fn eps<T: Float>(a: &[T], _: &str) -> Row<T> {
        permittivity_from_nk(arg(a, 0)?, arg(a, 1)?).map(common::pair)
    }

    fn alpha<T: Float>(a: &[T], _: &str) -> Row<T> {
        absorption_coefficient(arg(a, 0)?, arg(a, 1)?).map(common::one)
    }

    fn energy<T: Float>(a: &[T], _: &str) -> Row<T> {
        photon_energy_ev(arg(a, 0)?).map(common::one)
    }

    fn batch<T: Float>(a: &[T], _: &str) -> Row<T> {
        let mut out = [Ok(T::ZERO)];
        let result = if a.len() == 2 {
            absorption_coefficient_batch(&[arg(a, 0)?], &[arg(a, 1)?], &mut out)
        } else {
            photon_energy_ev_batch(&[arg(a, 0)?], &mut out)
        };
        result.map_err(|_| missing_argument())?;
        out[0].map(common::one)
    }

    fn wavelength<T: Float>(a: &[T], _: &str) -> Row<T> {
        wavelength_um(arg(a, 0)?).map(common::one)
    }

    fn d<T: Float>(a: &[T], _: &str) -> Row<T> {
        drude(arg(a, 0)?, arg(a, 1)?, arg(a, 2)?, arg(a, 3)?).map(common::pair)
    }

    fn l<T: Float>(a: &[T], _: &str) -> Row<T> {
        lorentz(
            arg(a, 0)?,
            arg(a, 1)?,
            &common::rows_of::<T, 3>(tail(a, 2)?),
        )
        .map(common::pair)
    }

    fn dl<T: Float>(a: &[T], _: &str) -> Row<T> {
        // The invalid-slice fixture has a trailing partial row; pad it to whole rows.
        let mut flat = tail(a, 4)?.to_vec();
        flat.resize(flat.len().next_multiple_of(3), T::ZERO);
        drude_lorentz(
            arg(a, 0)?,
            arg(a, 1)?,
            arg(a, 2)?,
            arg(a, 3)?,
            &common::rows_of::<T, 3>(&flat),
        )
        .map(common::pair)
    }

    fn poly<T: Float>(a: &[T], _: &str) -> Row<T> {
        polynomial(
            arg(a, 0)?,
            arg(a, 1)?,
            &common::rows_of::<T, 2>(tail(a, 2)?),
        )
        .map(common::one)
    }

    fn general<T: Float>(a: &[T], _: &str) -> Row<T> {
        let c: [T; 17] = coefficients(a)?;
        formula4(arg(a, 0)?, &c).map(common::one)
    }

    fn f1<T: Float>(a: &[T], _: &str) -> Row<T> {
        sellmeier(
            arg(a, 0)?,
            arg(a, 1)?,
            &common::rows_of::<T, 2>(tail(a, 2)?),
        )
        .map(common::one)
    }

    fn f2<T: Float>(a: &[T], _: &str) -> Row<T> {
        sellmeier2(
            arg(a, 0)?,
            arg(a, 1)?,
            &common::rows_of::<T, 2>(tail(a, 2)?),
        )
        .map(common::one)
    }

    fn sd<T: Float>(a: &[T], _: &str) -> Row<T> {
        sellmeier_derivatives(
            arg(a, 0)?,
            arg(a, 1)?,
            &common::rows_of::<T, 2>(tail(a, 2)?),
        )
        .map(common::three)
    }

    fn tab<T: Float>(a: &[T], _: &str) -> Row<T> {
        interpolate_nk(arg(a, 0)?, &common::rows_of::<T, 3>(tail(a, 1)?)).map(common::pair)
    }

    /// Adds one line of the report.
    fn line(out: &mut Vec<String>, name: &str, kind: &str, r: Report) {
        let (rows, error_rows, x_rows) = r.counts();
        out.push(format!(
        "{{\"function\":\"{name}\",\"type\":\"{kind}\",\"rows\":{rows},\"error_rows\":{error_rows},\"x_rows\":{x_rows},\"worst\":{:.3e}}}",
        r.worst
    ));
    }

    /// Adds the lines of a float function: `f64`, then `f32`.
    fn both(
        out: &mut Vec<String>,
        name: &str,
        f64_fn: fn(&[f64], &str) -> Row<f64>,
        f32_fn: fn(&[f32], &str) -> Row<f32>,
    ) {
        let fixture = name.strip_suffix("_batch").unwrap_or(name);
        line(out, name, "f64", common::replay::<f64, _>(fixture, f64_fn));
        line(out, name, "f32", common::replay::<f32, _>(fixture, f32_fn));
    }

    /// Adds the line of an exact function, replayed once with `T = f64`.
    fn exact(out: &mut Vec<String>, name: &str, f: impl Fn(&[f64], &str) -> Row<f64>) {
        line(out, name, "exact", common::replay::<f64, _>(name, f));
    }

    /// The outputs of a function of the `tests/data` files, in the order of the fixture columns.
    type Values<T> = Result<Vec<T>, Error>;

    fn pairs<T: Copy>(flat: &[T]) -> Vec<[T; 2]> {
        flat.chunks_exact(2)
            .filter_map(|c| <[T; 2]>::try_from(c).ok())
            .collect()
    }

    fn d_cauchy<T: Float>(a: &[T]) -> Values<T> {
        cauchy_derivatives(arg(a, 0)?, arg(a, 1)?, &pairs(tail(a, 2)?)).map(|y| y.to_vec())
    }

    fn d_conrady<T: Float>(a: &[T]) -> Values<T> {
        conrady_derivatives(arg(a, 0)?, arg(a, 1)?, arg(a, 2)?, arg(a, 3)?).map(|y| y.to_vec())
    }

    fn d_herzberger<T: Float>(a: &[T]) -> Values<T> {
        let c: [T; 6] = coefficients(a)?;
        herzberger_derivatives(arg(a, 0)?, &c).map(|y| y.to_vec())
    }

    fn d_gas<T: Float>(a: &[T]) -> Values<T> {
        gas_derivatives(arg(a, 0)?, arg(a, 1)?, &pairs(tail(a, 2)?)).map(|y| y.to_vec())
    }

    fn d_retro<T: Float>(a: &[T]) -> Values<T> {
        let c: [T; 4] = coefficients(a)?;
        retro_derivatives(arg(a, 0)?, &c).map(|y| y.to_vec())
    }

    fn d_exotic<T: Float>(a: &[T]) -> Values<T> {
        let c: [T; 6] = coefficients(a)?;
        exotic_derivatives(arg(a, 0)?, &c).map(|y| y.to_vec())
    }

    fn d_polynomial<T: Float>(a: &[T]) -> Values<T> {
        polynomial_derivatives(arg(a, 0)?, arg(a, 1)?, &pairs(tail(a, 2)?)).map(|y| y.to_vec())
    }

    fn d_formula4<T: Float>(a: &[T]) -> Values<T> {
        let c: [T; 17] = coefficients(a)?;
        formula4_derivatives(arg(a, 0)?, &c).map(|y| y.to_vec())
    }

    fn u_extinction<T: Float>(a: &[T]) -> Values<T> {
        extinction_coefficient(arg(a, 0)?, arg(a, 1)?).map(|y| vec![y])
    }

    fn u_wavenumber<T: Float>(a: &[T]) -> Values<T> {
        wavenumber_per_cm(arg(a, 0)?).map(|y| vec![y])
    }

    fn u_wavelength_wn<T: Float>(a: &[T]) -> Values<T> {
        wavelength_from_wavenumber_um(arg(a, 0)?).map(|y| vec![y])
    }

    fn u_frequency<T: Float>(a: &[T]) -> Values<T> {
        frequency_thz(arg(a, 0)?).map(|y| vec![y])
    }

    fn u_wavelength_f<T: Float>(a: &[T]) -> Values<T> {
        wavelength_from_frequency_um(arg(a, 0)?).map(|y| vec![y])
    }

    fn u_tauc<T: Float>(a: &[T]) -> Values<T> {
        tauc_lorentz(
            arg(a, 0)?,
            arg(a, 1)?,
            arg(a, 2)?,
            arg(a, 3)?,
            arg(a, 4)?,
            arg(a, 5)?,
        )
        .map(|z| vec![z.re, z.im])
    }

    fn u_kk<T: Float>(a: &[T]) -> Values<T> {
        kk_eps1(arg(a, 0)?, arg(a, 1)?, &pairs(tail(a, 2)?)).map(|y| vec![y])
    }

    fn list(field: &str) -> Result<Vec<f64>, Box<dyn core::error::Error>> {
        if field == "-" {
            return Ok(Vec::new());
        }
        field
            .split(',')
            .map(|v| v.parse::<f64>().map_err(Into::into))
            .collect()
    }

    fn error_matches<T>(want: &str, got: &Values<T>) -> bool {
        match want.strip_prefix("InvalidInput:") {
            Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name),
            None => matches!(got, Err(Error::NoValue { .. })),
        }
    }

    /// Replays the rows of `name` in `tests/data/<file>`: the error rows must fail as written,
    /// every value must lie within `k * (eps * scale + tiny)` of the oracle (the bound of the
    /// test of the function). A failed row is an error: the tolerance is never widened.
    fn replay_data<T: Float>(
        file: &str,
        name: &str,
        f: fn(&[T]) -> Values<T>,
    ) -> Result<Report, Box<dyn core::error::Error>> {
        let path = format!("{}/tests/data/{file}", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(&path)?;
        let mut report = Report::default();
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let c: Vec<&str> = line.split('\t').collect();
            let [function, args, error, o, scale, k, x, _, _] =
                <[&str; 9]>::try_from(c).map_err(|_| format!("{file}: bad row {line:?}"))?;
            if function != name {
                continue;
            }
            report.rows += 1;
            let a: Vec<T> = list(args)?.into_iter().map(T::from_f64).collect();
            let got = f(&a);
            if error != "-" {
                report.error_rows += 1;
                if !error_matches(error, &got) {
                    return Err(format!("{file} {name}({args}): expected {error}").into());
                }
                continue;
            }
            let y = got.map_err(|e| format!("{file} {name}({args}): {e:?}"))?;
            let (o, scale, k) = (list(o)?, list(scale)?, k.parse::<f64>()?);
            if y.len() != o.len() || o.len() != scale.len() {
                return Err(format!("{file} {name}({args}): output count").into());
            }
            for ((yi, oi), si) in y.iter().zip(&o).zip(&scale) {
                let unit = T::EPSILON.to_f64() * si + T::MIN_POSITIVE.to_f64();
                let err = (yi.to_f64() - oi).abs();
                report.worst = report.worst.max(err / unit);
                if err > k * unit {
                    return Err(format!("{file} {name}({args}): error {err:e} over bound").into());
                }
            }
            report.x_rows += usize::from(x != "-");
        }
        if report.rows == 0 {
            return Err(format!("{file}: no rows of {name}").into());
        }
        Ok(report)
    }

    /// Adds the lines of a function of a `tests/data` file pair: `f64`, then `f32`.
    fn data_both(
        out: &mut Vec<String>,
        name: &str,
        stem: &str,
        f64_fn: fn(&[f64]) -> Values<f64>,
        f32_fn: fn(&[f32]) -> Values<f32>,
    ) -> Result<(), Box<dyn core::error::Error>> {
        line(
            out,
            name,
            "f64",
            replay_data(&format!("{stem}.tsv"), name, f64_fn)?,
        );
        line(
            out,
            name,
            "f32",
            replay_data(&format!("{stem}_f32.tsv"), name, f32_fn)?,
        );
        Ok(())
    }

    fn formula_text(_: &[f64], s: &str) -> Row<f64> {
        let text = common::unescape(s);
        parse_formula::<f64>(&text).map(|e| {
            Out::Text(format!(
                "{}|{}|{}|{}|{}",
                e.formula,
                e.count,
                common::hex(&e.range_um),
                common::hex(&e.coefficients),
                e.references
            ))
        })
    }

    fn tabulated_text(_: &[f64], s: &str) -> Row<f64> {
        let (len, escaped) = s.split_once(',').ok_or_else(missing_argument)?;
        let text = common::unescape(escaped);
        let mut out = vec![[0.0; 3]; common::index(len)];
        parse_tabulated(&text, &mut out).map(|count| {
            let values: Vec<f64> = out.iter().take(count).flatten().copied().collect();
            Out::Text(format!("{count}|{}", common::hex(&values)))
        })
    }

    fn material_text(_: &[f64], s: &str) -> Out<f64> {
        let text = material(common::index(s)).map_or_else(
            || "none".to_string(),
            |m| {
                format!(
                    "{}|{}|{}|{}|{}",
                    m.name,
                    m.formula,
                    common::hex(m.coefficients),
                    common::hex(&m.range_um),
                    m.references
                )
            },
        );
        Out::Text(text)
    }

    fn find_text(_: &[f64], s: &str) -> Out<f64> {
        let text = find(&common::unescape(s))
            .and_then(|m| MATERIALS.iter().position(|record| record == m))
            .map_or_else(|| "none".to_string(), |i| i.to_string());
        Out::Text(text)
    }

    /// Adds the lines of the functions that read `tests/data`.
    fn data_lines(out: &mut Vec<String>) -> Result<(), Box<dyn core::error::Error>> {
        data_both(
            out,
            "cauchy_derivatives",
            "cauchy_derivatives",
            d_cauchy,
            d_cauchy,
        )?;
        data_both(
            out,
            "conrady_derivatives",
            "cauchy_derivatives",
            d_conrady,
            d_conrady,
        )?;
        data_both(
            out,
            "herzberger_derivatives",
            "cauchy_derivatives",
            d_herzberger,
            d_herzberger,
        )?;
        data_both(out, "gas_derivatives", "forms_derivatives", d_gas, d_gas)?;
        data_both(
            out,
            "retro_derivatives",
            "forms_derivatives",
            d_retro,
            d_retro,
        )?;
        data_both(
            out,
            "exotic_derivatives",
            "forms_derivatives",
            d_exotic,
            d_exotic,
        )?;
        data_both(
            out,
            "polynomial_derivatives",
            "polynomial_derivatives",
            d_polynomial,
            d_polynomial,
        )?;
        data_both(
            out,
            "formula4_derivatives",
            "polynomial_derivatives",
            d_formula4,
            d_formula4,
        )?;
        data_both(
            out,
            "extinction_coefficient",
            "optical_units",
            u_extinction,
            u_extinction,
        )?;
        data_both(
            out,
            "wavenumber_per_cm",
            "optical_units",
            u_wavenumber,
            u_wavenumber,
        )?;
        data_both(
            out,
            "wavelength_from_wavenumber_um",
            "optical_units",
            u_wavelength_wn,
            u_wavelength_wn,
        )?;
        data_both(
            out,
            "frequency_thz",
            "optical_units",
            u_frequency,
            u_frequency,
        )?;
        data_both(
            out,
            "wavelength_from_frequency_um",
            "optical_units",
            u_wavelength_f,
            u_wavelength_f,
        )?;
        data_both(out, "tauc_lorentz", "tauc_lorentz", u_tauc, u_tauc)?;
        data_both(out, "kk_eps1", "kk_table", u_kk, u_kk)?;
        Ok(())
    }

    pub(crate) fn run() -> Result<(), Box<dyn core::error::Error>> {
        let path = std::env::args()
            .nth(1)
            .ok_or("usage: validation_report <output path>")?;
        let mut out = Vec::new();
        both(&mut out, "brendel_bormann", bb, bb);
        both(&mut out, "cauchy", fc, fc);
        both(&mut out, "conrady", fk, fk);
        both(&mut out, "herzberger", fh, fh);
        both(&mut out, "group_index", ng, ng);
        both(&mut out, "group_velocity_dispersion", gvd, gvd);
        both(&mut out, "dispersion_parameter", dp, dp);
        both(&mut out, "abbe_number", abbe, abbe);
        both(&mut out, "gas", gas_row, gas_row);
        both(&mut out, "retro", retro_row, retro_row);
        both(&mut out, "exotic", exotic_row, exotic_row);
        both(&mut out, "evaluate", dispatch, dispatch);
        exact(&mut out, "parse_formula", formula_text);
        exact(&mut out, "parse_tabulated", tabulated_text);
        exact(&mut out, "material", |a, s| Ok(material_text(a, s)));
        exact(&mut out, "find", |a, s| Ok(find_text(a, s)));
        both(&mut out, "refractive_index", index_row, index_row);
        both(&mut out, "nk_from_permittivity", nk, nk);
        both(&mut out, "permittivity_from_nk", eps, eps);
        both(&mut out, "absorption_coefficient", alpha, alpha);
        both(&mut out, "photon_energy_ev", energy, energy);
        both(&mut out, "wavelength_um", wavelength, wavelength);
        both(&mut out, "drude", d, d);
        both(&mut out, "lorentz", l, l);
        both(&mut out, "drude_lorentz", dl, dl);
        both(&mut out, "polynomial", poly, poly);
        both(&mut out, "formula4", general, general);
        both(&mut out, "sellmeier", f1, f1);
        both(&mut out, "sellmeier2", f2, f2);
        both(&mut out, "sellmeier_derivatives", sd, sd);
        both(&mut out, "interpolate_nk", tab, tab);
        both(&mut out, "absorption_coefficient_batch", batch, batch);
        both(&mut out, "photon_energy_ev_batch", batch, batch);
        data_lines(&mut out)?;
        let text = format!("[\n{}\n]\n", out.join(",\n"));
        std::fs::write(&path, text)?;
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn malformed_report_arguments_return_errors() {
            // Given incomplete fixture arguments, when decoded, then adapters return errors.
            assert!(fc::<f64>(&[], "").is_err());
            assert!(fh::<f64>(&[1.0], "").is_err());
            assert!(dispatch::<f64>(&[256.0, 1.0], "256,1").is_err());
            assert!(index_row::<f64>(&[999.0, 1.0], "999,1").is_err());
            assert!(tabulated_text(&[], "missing comma").is_err());
        }
    }
}
