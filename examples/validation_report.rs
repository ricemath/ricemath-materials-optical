//! Writes the validation report (JSON, one line per function and type) to the path in the first argument.
//!
//! The report replays every fixture row of each public function with the closures of the test
//! files. The helper panics on a failed row, so a written report means that every row passed.

#[path = "../tests/common/mod.rs"]
mod common;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    cases::run()
}

mod cases {
    use crate::common::{self, Out, Report};
    use ricemath_materials_optical::{
        Complex, Error, Float, MATERIALS, abbe_number, absorption_coefficient, brendel_bormann,
        cauchy, conrady, dispersion_parameter, drude, drude_lorentz, evaluate, exotic, find,
        formula4, gas, group_index, group_velocity_dispersion, herzberger, interpolate_nk, lorentz,
        material, nk_from_permittivity, parse_formula, parse_tabulated, permittivity_from_nk,
        photon_energy_ev, polynomial, refractive_index, retro, sellmeier, sellmeier_derivatives,
        sellmeier2, wavelength_um,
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
        line(out, name, "f64", common::replay::<f64, _>(name, f64_fn));
        line(out, name, "f32", common::replay::<f32, _>(name, f32_fn));
    }

    fn batch_energy<T: Float>(a: &[T], _: &str) -> Row<T> {
        let mut out = [Ok(T::ZERO)];
        ricemath_materials_optical::photon_energy_ev_batch(&[arg(a, 0)?], &mut out)
            .map_err(|_| missing_argument())?;
        let [value] = out;
        value.map(common::one)
    }

    fn batch_wavelength<T: Float>(a: &[T], _: &str) -> Row<T> {
        let mut out = [Ok(T::ZERO)];
        ricemath_materials_optical::wavelength_um_batch(&[arg(a, 0)?], &mut out)
            .map_err(|_| missing_argument())?;
        let [value] = out;
        value.map(common::one)
    }

    fn batch_absorption<T: Float>(a: &[T], _: &str) -> Row<T> {
        let mut out = [Ok(T::ZERO)];
        ricemath_materials_optical::absorption_coefficient_batch(
            &[arg(a, 0)?],
            &[arg(a, 1)?],
            &mut out,
        )
        .map_err(|_| missing_argument())?;
        let [value] = out;
        value.map(common::one)
    }

    fn batch_both(
        out: &mut Vec<String>,
        scalar_name: &str,
        f64_fn: fn(&[f64], &str) -> Row<f64>,
        f32_fn: fn(&[f32], &str) -> Row<f32>,
    ) {
        let name = format!("{scalar_name}_batch");
        line(
            out,
            &name,
            "f64",
            common::replay::<f64, _>(scalar_name, f64_fn),
        );
        line(
            out,
            &name,
            "f32",
            common::replay::<f32, _>(scalar_name, f32_fn),
        );
    }

    /// Adds the line of an exact function, replayed once with `T = f64`.
    fn exact(out: &mut Vec<String>, name: &str, f: impl Fn(&[f64], &str) -> Row<f64>) {
        line(out, name, "exact", common::replay::<f64, _>(name, f));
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
        batch_both(&mut out, "photon_energy_ev", batch_energy, batch_energy);
        batch_both(
            &mut out,
            "wavelength_um",
            batch_wavelength,
            batch_wavelength,
        );
        batch_both(
            &mut out,
            "absorption_coefficient",
            batch_absorption,
            batch_absorption,
        );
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
            assert!(batch_energy::<f64>(&[], "").is_err());
            assert!(batch_wavelength::<f32>(&[], "").is_err());
            assert!(batch_absorption::<f64>(&[1.0], "").is_err());
        }
    }
}
