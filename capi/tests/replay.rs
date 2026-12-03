//! Fixture replay through the C boundary and deterministic concurrent comparisons.
#![cfg(test)]
use core::ffi::c_char;
use ricemath_materials_optical::{self as optical, Error, Float};
use ricemath_materials_optical_capi::{self as capi, RmMaterialsopticalComplex as Z,
    RmMaterialsopticalErrorDetail as D, RmMaterialsopticalFormulaEntry as F,
    RmMaterialsopticalOptionalMaterial as M};

trait Bits { fn bits(&self) -> Vec<u64>; }
impl Bits for f64 { fn bits(&self) -> Vec<u64> { vec![self.to_bits()] } }
impl Bits for f32 { fn bits(&self) -> Vec<u64> { vec![u64::from(self.to_bits())] } }
impl Bits for usize { fn bits(&self) -> Vec<u64> { vec![u64::try_from(*self).unwrap()] } }
impl<T: Bits, const N: usize> Bits for [T; N] {
    fn bits(&self) -> Vec<u64> { self.iter().flat_map(Bits::bits).collect() }
}
impl<T: Bits> Bits for Z<T> {
    fn bits(&self) -> Vec<u64> { [self.re.bits(), self.im.bits()].concat() }
}
impl<T: Bits> Bits for F<T> {
    fn bits(&self) -> Vec<u64> {
        [vec![u64::from(self.formula)], self.count.bits(), self.range_um.bits(),
            self.coefficients.bits(), self.references.addr().bits(), self.references_len.bits()].concat()
    }
}
impl Bits for M {
    fn bits(&self) -> Vec<u64> {
        let m = &self.value;
        [vec![u64::try_from(self.present).unwrap(), u64::from(m.formula)],
            m.name.addr().bits(), m.name_len.bits(), m.coefficients.addr().bits(),
            m.coefficients_len.bits(), m.range_um.bits(), m.references.addr().bits(),
            m.references_len.bits()].concat()
    }
}
fn text(chars: &[c_char]) -> String {
    String::from_utf8(chars.iter().take_while(|c| **c != 0)
        .flat_map(|c| c.to_ne_bytes()).collect()).unwrap()
}
fn unescape(s: &str) -> String {
    let mut chars = s.chars();
    let mut out = String::new();
    while let Some(c) = chars.next() {
        out.push(if c == '\\' { match chars.next().unwrap() {
            'n' => '\n', 'r' => '\r', 't' => '\t', '\\' => '\\', other => panic!("bad escape {other}")
        }} else { c });
    }
    out
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Observation { code: i32, bits: Vec<u64>, field: String, difference: String }
fn compare<O: Bits>(core: Result<O, Error>, out: &O, initial: &O, code: i32,
    detail: &D, positions: &[(&str, i32)]) -> Observation {
    let (expected_code, field, bits) = match core {
        Ok(value) => (0, "", value.bits()),
        Err(Error::NoValue { .. }) => (2, "", initial.bits()),
        Err(Error::InvalidInput { name, .. }) => {
            let position = positions.iter().find(|(field, _)| *field == name)
                .unwrap_or_else(|| panic!("core field missing from explicit table: {name}" )).1;
            (1 + 256 * position, name, initial.bits())
        }
        Err(other) => panic!("core error missing from explicit table: {other:?}"),
    };
    let actual = (code, detail.code, text(&detail.field), out.bits());
    let expected = (expected_code, expected_code, field.to_string(), bits);
    let difference = if actual == expected { String::new() }
        else { format!("expected {expected:?}, got {actual:?}") };
    Observation { code, bits: out.bits(), field: text(&detail.field), difference }
}
macro_rules! pick {
    (double, $a:ident, $b:ident) => { capi::$a };
    (single, $a:ident, $b:ident) => { capi::$b };
}
macro_rules! initial {
    (out, $t:ty) => { <$t>::from_f64(17.0) };
    (out3, $t:ty) => { [<$t>::from_f64(17.0); 3] };
    (complex, $t:ty) => { Z { re: <$t>::from_f64(17.0), im: <$t>::from_f64(19.0) } };
}
// Each row binds one core function to both exported precisions, with an independent field/position table.
macro_rules! functions {
    ($name:expr, $t:ty, $precision:ident, $a:ident, $s:ident, $o:ident, $d:ident) => {
        match $name {
            "brendel_bormann" => case!($t, $precision, $a, $s, $o, $d; brendel_bormann, rm_materialsoptical_brendel_bormann, rm_materialsoptical_brendel_bormann_f32, complex; [let rows: Vec<[$t; 4]> = $a[4..].chunks_exact(4).map(|r| r.try_into().unwrap()).collect();]; ($a[0], $a[1], $a[2], $a[3], &rows); ($a[0], $a[1], $a[2], $a[3], rows.as_ptr(), rows.len()); [("omega", 1), ("omega_p", 2), ("f0", 3), ("gamma0", 4), ("oscillators", 5), ("oscillators_len", 6)] .map(Z::from)),
            "cauchy" => case!($t, $precision, $a, $s, $o, $d; cauchy, rm_materialsoptical_cauchy, rm_materialsoptical_cauchy_f32, out; [let rows: Vec<[$t; 2]> = $a[2..].chunks_exact(2).map(|r| r.try_into().unwrap()).collect();]; ($a[0], $a[1], &rows); ($a[0], $a[1], rows.as_ptr(), rows.len()); [("lambda", 1), ("a", 2), ("terms", 3), ("terms_len", 4)] ),
            "conrady" => case!($t, $precision, $a, $s, $o, $d; conrady, rm_materialsoptical_conrady, rm_materialsoptical_conrady_f32, out; []; ($a[0], $a[1], $a[2], $a[3]); ($a[0], $a[1], $a[2], $a[3]); [("lambda", 1), ("a", 2), ("b", 3), ("c", 4)] ),
            "herzberger" => case!($t, $precision, $a, $s, $o, $d; herzberger, rm_materialsoptical_herzberger, rm_materialsoptical_herzberger_f32, out; [let rows: [$t; 6] = $a[1..].try_into().unwrap();]; ($a[0], &rows); ($a[0], &raw const rows); [("lambda", 1), ("c", 2)] ),
            "cauchy_derivatives" => case!($t, $precision, $a, $s, $o, $d; cauchy::cauchy_derivatives, rm_materialsoptical_cauchy_derivatives, rm_materialsoptical_cauchy_derivatives_f32, out3; [let rows: Vec<[$t; 2]> = $a[2..].chunks_exact(2).map(|r| r.try_into().unwrap()).collect();]; ($a[0], $a[1], &rows); ($a[0], $a[1], rows.as_ptr(), rows.len()); [("lambda", 1), ("a", 2), ("terms", 3), ("terms_len", 4)] ),
            "conrady_derivatives" => case!($t, $precision, $a, $s, $o, $d; cauchy::conrady_derivatives, rm_materialsoptical_conrady_derivatives, rm_materialsoptical_conrady_derivatives_f32, out3; []; ($a[0], $a[1], $a[2], $a[3]); ($a[0], $a[1], $a[2], $a[3]); [("lambda", 1), ("a", 2), ("b", 3), ("c", 4)] ),
            "herzberger_derivatives" => case!($t, $precision, $a, $s, $o, $d; cauchy::herzberger_derivatives, rm_materialsoptical_herzberger_derivatives, rm_materialsoptical_herzberger_derivatives_f32, out3; [let rows: [$t; 6] = $a[1..].try_into().unwrap();]; ($a[0], &rows); ($a[0], &raw const rows); [("lambda", 1), ("c", 2)] ),
            "group_index" => case!($t, $precision, $a, $s, $o, $d; group_index, rm_materialsoptical_group_index, rm_materialsoptical_group_index_f32, out; []; ($a[0], $a[1], $a[2]); ($a[0], $a[1], $a[2]); [("lambda", 1), ("n", 2), ("dn_dlambda", 3), ("dn", 0)] ),
            "group_velocity_dispersion" => case!($t, $precision, $a, $s, $o, $d; group_velocity_dispersion, rm_materialsoptical_group_velocity_dispersion, rm_materialsoptical_group_velocity_dispersion_f32, out; []; ($a[0], $a[1]); ($a[0], $a[1]); [("lambda", 1), ("d2n_dlambda2", 2), ("d2n", 0)] ),
            "dispersion_parameter" => case!($t, $precision, $a, $s, $o, $d; dispersion_parameter, rm_materialsoptical_dispersion_parameter, rm_materialsoptical_dispersion_parameter_f32, out; []; ($a[0], $a[1]); ($a[0], $a[1]); [("lambda", 1), ("d2n_dlambda2", 2), ("d2n", 0)] ),
            "abbe_number" => case!($t, $precision, $a, $s, $o, $d; abbe_number, rm_materialsoptical_abbe_number, rm_materialsoptical_abbe_number_f32, out; []; ($a[0], $a[1], $a[2]); ($a[0], $a[1], $a[2]); [("n_d", 1), ("n_f", 2), ("n_c", 3)] ),
            "gas" => case!($t, $precision, $a, $s, $o, $d; gas, rm_materialsoptical_gas, rm_materialsoptical_gas_f32, out; [let rows: Vec<[$t; 2]> = $a[2..].chunks_exact(2).map(|r| r.try_into().unwrap()).collect();]; ($a[0], $a[1], &rows); ($a[0], $a[1], rows.as_ptr(), rows.len()); [("lambda", 1), ("a", 2), ("terms", 3), ("terms_len", 4)] ),
            "retro" => case!($t, $precision, $a, $s, $o, $d; retro, rm_materialsoptical_retro, rm_materialsoptical_retro_f32, out; [let rows: [$t; 4] = $a[1..].try_into().unwrap();]; ($a[0], &rows); ($a[0], &raw const rows); [("lambda", 1), ("c", 2)] ),
            "exotic" => case!($t, $precision, $a, $s, $o, $d; exotic, rm_materialsoptical_exotic, rm_materialsoptical_exotic_f32, out; [let rows: [$t; 6] = $a[1..].try_into().unwrap();]; ($a[0], &rows); ($a[0], &raw const rows); [("lambda", 1), ("c", 2)] ),
            "gas_derivatives" => case!($t, $precision, $a, $s, $o, $d; forms::gas_derivatives, rm_materialsoptical_gas_derivatives, rm_materialsoptical_gas_derivatives_f32, out3; [let rows: Vec<[$t; 2]> = $a[2..].chunks_exact(2).map(|r| r.try_into().unwrap()).collect();]; ($a[0], $a[1], &rows); ($a[0], $a[1], rows.as_ptr(), rows.len()); [("lambda", 1), ("a", 2), ("terms", 3), ("terms_len", 4)] ),
            "retro_derivatives" => case!($t, $precision, $a, $s, $o, $d; forms::retro_derivatives, rm_materialsoptical_retro_derivatives, rm_materialsoptical_retro_derivatives_f32, out3; [let rows: [$t; 4] = $a[1..].try_into().unwrap();]; ($a[0], &rows); ($a[0], &raw const rows); [("lambda", 1), ("c", 2)] ),
            "exotic_derivatives" => case!($t, $precision, $a, $s, $o, $d; forms::exotic_derivatives, rm_materialsoptical_exotic_derivatives, rm_materialsoptical_exotic_derivatives_f32, out3; [let rows: [$t; 6] = $a[1..].try_into().unwrap();]; ($a[0], &rows); ($a[0], &raw const rows); [("lambda", 1), ("c", 2)] ),
            "nk_from_permittivity" => case!($t, $precision, $a, $s, $o, $d; optical::nk_from_permittivity, rm_materialsoptical_nk_from_permittivity, rm_materialsoptical_nk_from_permittivity_f32, complex; []; (optical::Complex::new($a[0], $a[1])); (Z { re: $a[0], im: $a[1] }); [("eps", 1)] .map(Z::from)),
            "permittivity_from_nk" => case!($t, $precision, $a, $s, $o, $d; optical::permittivity_from_nk, rm_materialsoptical_permittivity_from_nk, rm_materialsoptical_permittivity_from_nk_f32, complex; []; ($a[0], $a[1]); ($a[0], $a[1]); [("n", 1), ("k", 2)] .map(Z::from)),
            "absorption_coefficient" => case!($t, $precision, $a, $s, $o, $d; optical::absorption_coefficient, rm_materialsoptical_absorption_coefficient, rm_materialsoptical_absorption_coefficient_f32, out; []; ($a[0], $a[1]); ($a[0], $a[1]); [("k", 1), ("lambda", 2)] ),
            "photon_energy_ev" => case!($t, $precision, $a, $s, $o, $d; optical::photon_energy_ev, rm_materialsoptical_photon_energy_ev, rm_materialsoptical_photon_energy_ev_f32, out; []; ($a[0]); ($a[0]); [("lambda_um", 1)] ),
            "wavelength_um" => case!($t, $precision, $a, $s, $o, $d; optical::wavelength_um, rm_materialsoptical_wavelength_um, rm_materialsoptical_wavelength_um_f32, out; []; ($a[0]); ($a[0]); [("energy_ev", 1)] ),
            "extinction_coefficient" => case!($t, $precision, $a, $s, $o, $d; optical::extinction_coefficient, rm_materialsoptical_extinction_coefficient, rm_materialsoptical_extinction_coefficient_f32, out; []; ($a[0], $a[1]); ($a[0], $a[1]); [("alpha", 1), ("lambda", 2)] ),
            "wavenumber_per_cm" => case!($t, $precision, $a, $s, $o, $d; optical::wavenumber_per_cm, rm_materialsoptical_wavenumber_per_cm, rm_materialsoptical_wavenumber_per_cm_f32, out; []; ($a[0]); ($a[0]); [("lambda_um", 1)] ),
            "wavelength_from_wavenumber_um" => case!($t, $precision, $a, $s, $o, $d; optical::wavelength_from_wavenumber_um, rm_materialsoptical_wavelength_from_wavenumber_um, rm_materialsoptical_wavelength_from_wavenumber_um_f32, out; []; ($a[0]); ($a[0]); [("wavenumber_per_cm", 1)] ),
            "frequency_thz" => case!($t, $precision, $a, $s, $o, $d; optical::frequency_thz, rm_materialsoptical_frequency_thz, rm_materialsoptical_frequency_thz_f32, out; []; ($a[0]); ($a[0]); [("lambda_um", 1)] ),
            "wavelength_from_frequency_um" => case!($t, $precision, $a, $s, $o, $d; optical::wavelength_from_frequency_um, rm_materialsoptical_wavelength_from_frequency_um, rm_materialsoptical_wavelength_from_frequency_um_f32, out; []; ($a[0]); ($a[0]); [("frequency_thz", 1)] ),
            "drude" => case!($t, $precision, $a, $s, $o, $d; oscillator::drude, rm_materialsoptical_drude, rm_materialsoptical_drude_f32, complex; []; ($a[0], $a[1], $a[2], $a[3]); ($a[0], $a[1], $a[2], $a[3]); [("omega", 1), ("eps_inf", 2), ("omega_p", 3), ("gamma", 4)] .map(Z::from)),
            "tauc_lorentz" => case!($t, $precision, $a, $s, $o, $d; oscillator::tauc_lorentz, rm_materialsoptical_tauc_lorentz, rm_materialsoptical_tauc_lorentz_f32, complex; []; ($a[0], $a[1], $a[2], $a[3], $a[4], $a[5]); ($a[0], $a[1], $a[2], $a[3], $a[4], $a[5]); [("energy", 1), ("eps_inf", 2), ("a", 3), ("e0", 4), ("c", 5), ("eg", 6)] .map(Z::from)),
            "lorentz" => case!($t, $precision, $a, $s, $o, $d; oscillator::lorentz, rm_materialsoptical_lorentz, rm_materialsoptical_lorentz_f32, complex; [let rows: Vec<[$t; 3]> = $a[2..].chunks_exact(3).map(|r| r.try_into().unwrap()).collect();]; ($a[0], $a[1], &rows); ($a[0], $a[1], rows.as_ptr(), rows.len()); [("omega", 1), ("eps_inf", 2), ("oscillators", 3), ("oscillators_len", 4)] .map(Z::from)),
            "drude_lorentz" => case!($t, $precision, $a, $s, $o, $d; oscillator::drude_lorentz, rm_materialsoptical_drude_lorentz, rm_materialsoptical_drude_lorentz_f32, complex; [let rows: Vec<[$t; 3]> = $a[4..].chunks_exact(3).map(|r| r.try_into().unwrap()).collect();]; ($a[0], $a[1], $a[2], $a[3], &rows); ($a[0], $a[1], $a[2], $a[3], rows.as_ptr(), rows.len()); [("omega", 1), ("omega_p", 2), ("f0", 3), ("gamma0", 4), ("oscillators", 5), ("oscillators_len", 6)] .map(Z::from)),
            "polynomial" => case!($t, $precision, $a, $s, $o, $d; polynomial::polynomial, rm_materialsoptical_polynomial, rm_materialsoptical_polynomial_f32, out; [let rows: Vec<[$t; 2]> = $a[2..].chunks_exact(2).map(|r| r.try_into().unwrap()).collect();]; ($a[0], $a[1], &rows); ($a[0], $a[1], rows.as_ptr(), rows.len()); [("lambda", 1), ("a", 2), ("terms", 3), ("terms_len", 4)] ),
            "polynomial_derivatives" => case!($t, $precision, $a, $s, $o, $d; polynomial::polynomial_derivatives, rm_materialsoptical_polynomial_derivatives, rm_materialsoptical_polynomial_derivatives_f32, out3; [let rows: Vec<[$t; 2]> = $a[2..].chunks_exact(2).map(|r| r.try_into().unwrap()).collect();]; ($a[0], $a[1], &rows); ($a[0], $a[1], rows.as_ptr(), rows.len()); [("lambda", 1), ("a", 2), ("terms", 3), ("terms_len", 4)] ),
            "sellmeier" => case!($t, $precision, $a, $s, $o, $d; sellmeier::sellmeier, rm_materialsoptical_sellmeier, rm_materialsoptical_sellmeier_f32, out; [let rows: Vec<[$t; 2]> = $a[2..].chunks_exact(2).map(|r| r.try_into().unwrap()).collect();]; ($a[0], $a[1], &rows); ($a[0], $a[1], rows.as_ptr(), rows.len()); [("lambda", 1), ("a", 2), ("terms", 3), ("terms_len", 4)] ),
            "sellmeier2" => case!($t, $precision, $a, $s, $o, $d; sellmeier::sellmeier2, rm_materialsoptical_sellmeier2, rm_materialsoptical_sellmeier2_f32, out; [let rows: Vec<[$t; 2]> = $a[2..].chunks_exact(2).map(|r| r.try_into().unwrap()).collect();]; ($a[0], $a[1], &rows); ($a[0], $a[1], rows.as_ptr(), rows.len()); [("lambda", 1), ("a", 2), ("terms", 3), ("terms_len", 4)] ),
            "sellmeier_derivatives" => case!($t, $precision, $a, $s, $o, $d; sellmeier::sellmeier_derivatives, rm_materialsoptical_sellmeier_derivatives, rm_materialsoptical_sellmeier_derivatives_f32, out3; [let rows: Vec<[$t; 2]> = $a[2..].chunks_exact(2).map(|r| r.try_into().unwrap()).collect();]; ($a[0], $a[1], &rows); ($a[0], $a[1], rows.as_ptr(), rows.len()); [("lambda", 1), ("a", 2), ("terms", 3), ("terms_len", 4)] ),
            "formula4" => case!($t, $precision, $a, $s, $o, $d; polynomial::formula4, rm_materialsoptical_formula4, rm_materialsoptical_formula4_f32, out; [let rows: [$t; 17] = $a[1..].try_into().unwrap();]; ($a[0], &rows); ($a[0], &raw const rows); [("lambda", 1), ("c", 2)] ),
            "formula4_derivatives" => case!($t, $precision, $a, $s, $o, $d; polynomial::formula4_derivatives, rm_materialsoptical_formula4_derivatives, rm_materialsoptical_formula4_derivatives_f32, out3; [let rows: [$t; 17] = $a[1..].try_into().unwrap();]; ($a[0], &rows); ($a[0], &raw const rows); [("lambda", 1), ("c", 2)] ),
            "evaluate" => case!($t, $precision, $a, $s, $o, $d; formula::evaluate, rm_materialsoptical_evaluate, rm_materialsoptical_evaluate_f32, out; [let number: u8 = $s.split(',').next().unwrap().parse().unwrap(); let rows = &$a[2..];]; (number, rows, $a[1]); (number, rows.as_ptr(), rows.len(), $a[1]); [("formula", 1), ("coefficients", 2), ("coefficients_len", 3), ("lambda", 4), ("lambda", 0), ("a", 0), ("terms", 0), ("c", 0)] ),
            "refractive_index" => case!($t, $precision, $a, $s, $o, $d; materials::refractive_index, rm_materialsoptical_refractive_index, rm_materialsoptical_refractive_index_f32, out; [let index: usize = $s.split(',').next().unwrap().parse().unwrap(); let material = optical::materials::material(index).unwrap(); let record = capi::RmMaterialsopticalMaterial::from(material);]; (material, $a[1]); (&raw const record, $a[1]); [("material", 1), ("lambda_um", 2)] ),
            "interpolate_nk" => case!($t, $precision, $a, $s, $o, $d; tabulated::interpolate_nk, rm_materialsoptical_interpolate_nk, rm_materialsoptical_interpolate_nk_f32, complex; [let rows: Vec<[$t; 3]> = $a[1..].chunks_exact(3).map(|r| r.try_into().unwrap()).collect();]; ($a[0], &rows); ($a[0], rows.as_ptr(), rows.len()); [("lambda", 1), ("table", 2), ("table_len", 3)] .map(Z::from)),
            "kk_eps1" => case!($t, $precision, $a, $s, $o, $d; tabulated::kk_eps1, rm_materialsoptical_kk_eps1, rm_materialsoptical_kk_eps1_f32, out; [let rows: Vec<[$t; 2]> = $a[2..].chunks_exact(2).map(|r| r.try_into().unwrap()).collect();]; ($a[0], $a[1], &rows); ($a[0], $a[1], rows.as_ptr(), rows.len()); [("energy", 1), ("eps_inf", 2), ("table", 3), ("table_len", 4)] ),
            _ => None,
        }
    };
}
macro_rules! case {
    ($t:ty, $precision:ident, $a:ident, $s:ident, $o:ident, $d:ident;
        $($path:ident)::+, $c64:ident, $c32:ident, $kind:ident;
        [$($setup:tt)*]; ($($core:expr),*); ($($c:expr),*); $positions:expr $(.map($convert:path))?) => {{
        $($setup)*
        let result = optical::$($path)::+($($core),*)$(.map($convert))?;
        let initial = initial!($kind, $t);
        let mut output = initial;
        let $o = &raw mut output;
        let mut detail = D::default();
        let $d = &raw mut detail;
        // SAFETY: inputs are live and aligned; output and detail own disjoint writable storage.
        let code = unsafe { pick!($precision, $c64, $c32)($($c,)* $o, $d) };
        Some(compare(result, &output, &initial, code, &detail, &$positions))
    }};
}
