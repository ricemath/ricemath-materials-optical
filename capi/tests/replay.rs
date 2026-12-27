//! Fixture replay through the C boundary and deterministic concurrent comparisons.
#![cfg(test)]
use core::ffi::c_char;
use ricemath_materials_optical::{self as optical, Error, Float};
use ricemath_materials_optical_capi::{
    self as capi, RmMaterialsopticalComplex as Z, RmMaterialsopticalErrorDetail as D,
    RmMaterialsopticalFormulaEntry as F, RmMaterialsopticalOptionalMaterial as M,
};
trait Bits {
    fn bits(&self) -> Vec<u64>;
}
macro_rules! scalar_bits {
    ($($t:ty),+) => { $(impl Bits for $t {
        fn bits(&self) -> Vec<u64> { vec![u64::from(self.to_bits())] }
    })+ };
}
scalar_bits!(f64, f32);
impl Bits for usize {
    fn bits(&self) -> Vec<u64> {
        vec![u64::try_from(*self).unwrap()]
    }
}
impl<T: Bits, const N: usize> Bits for [T; N] {
    fn bits(&self) -> Vec<u64> {
        self.iter().flat_map(Bits::bits).collect()
    }
}
impl<T: Bits> Bits for Z<T> {
    fn bits(&self) -> Vec<u64> {
        [self.re.bits(), self.im.bits()].concat()
    }
}
impl<T: Bits> Bits for F<T> {
    fn bits(&self) -> Vec<u64> {
        let header = [
            usize::from(self.formula),
            self.count,
            self.references.addr(),
            self.references_len,
        ];
        [
            header.bits(),
            self.range_um.bits(),
            self.coefficients.bits(),
        ]
        .concat()
    }
}
impl Bits for M {
    fn bits(&self) -> Vec<u64> {
        // The record holds pointers into static tables; the test compares what they point to,
        // never the addresses (a compiler may place equal constants at different addresses).
        let m = &self.value;
        [
            vec![u64::try_from(self.present).unwrap(), u64::from(m.formula)],
            pointee(m.name, m.name_len, u64::from),
            m.name_len.bits(),
            pointee(m.coefficients, m.coefficients_len, f64::to_bits),
            m.coefficients_len.bits(),
            m.range_um.bits(),
            pointee(m.references, m.references_len, u64::from),
            m.references_len.bits(),
        ]
        .concat()
    }
}
/// The values that `ptr` points to, `len` of them; a null or empty record has none.
fn pointee<T: Copy>(ptr: *const T, len: usize, bits: impl Fn(T) -> u64) -> Vec<u64> {
    if ptr.is_null() || len == 0 {
        return Vec::new();
    }
    // SAFETY: a non-null pointer of a material record points to `len` initialised values of the
    // static material tables or of this call's output, which outlive the comparison.
    let values = unsafe { core::slice::from_raw_parts(ptr, len) };
    values.iter().map(|&v| bits(v)).collect()
}
fn complex<T>(z: optical::Complex<T>) -> Z<T> {
    Z { re: z.re, im: z.im }
}
fn formula<T>(e: optical::loader::FormulaEntry<'_, T>) -> F<T> {
    F {
        formula: e.formula,
        range_um: e.range_um,
        coefficients: e.coefficients,
        count: e.count,
        references: e.references.as_ptr(),
        references_len: e.references.len(),
    }
}
fn material(m: Option<&optical::materials::Material>) -> M {
    m.map_or_else(M::default, |m| M {
        present: 1,
        value: capi::RmMaterialsopticalMaterial {
            name: m.name.as_ptr(),
            name_len: m.name.len(),
            formula: m.formula,
            coefficients: m.coefficients.as_ptr(),
            coefficients_len: m.coefficients.len(),
            range_um: m.range_um,
            references: m.references.as_ptr(),
            references_len: m.references.len(),
        },
    })
}
fn text(chars: &[c_char]) -> String {
    let bytes = chars
        .iter()
        .take_while(|c| **c != 0)
        .flat_map(|c| c.to_ne_bytes())
        .collect();
    String::from_utf8(bytes).unwrap()
}
fn unescape(s: &str) -> String {
    let mut chars = s.chars();
    let mut out = String::new();
    while let Some(c) = chars.next() {
        out.push(if c == '\\' {
            match chars.next().unwrap() {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                '\\' => '\\',
                other => panic!("bad escape {other}"),
            }
        } else {
            c
        });
    }
    out
}
type Observation = (i32, Vec<u64>, String, String);
fn compare<O: Bits>(
    result: Result<O, Error>,
    out: &O,
    initial: &O,
    code: i32,
    detail: &D,
    positions: &[(&str, i32)],
) -> Observation {
    let (expected_code, field, bits) = match result {
        Ok(value) => (0, "", value.bits()),
        Err(Error::NoValue { .. }) => (2, "", initial.bits()),
        Err(Error::InvalidInput { name, .. }) => {
            let position = positions
                .iter()
                .find(|(field, _)| *field == name)
                .unwrap_or_else(|| panic!("core field missing from explicit table: {name}"))
                .1;
            (1 + 256 * position, name, initial.bits())
        }
        Err(other) => panic!("core error missing from explicit table: {other:?}"),
    };
    let actual = (code, detail.code, text(&detail.field), out.bits());
    let expected = (expected_code, expected_code, field.to_string(), bits);
    let difference = if actual == expected {
        String::new()
    } else {
        format!("expected {expected:?}, got {actual:?}")
    };
    (code, out.bits(), text(&detail.field), difference)
}
macro_rules! pick {
    (double, $a:ident, $b:ident) => {
        capi::$a
    };
    (single, $a:ident, $b:ident) => {
        capi::$b
    };
}
macro_rules! initial {
    (out, $t:ty) => {
        <$t>::from_f64(17.0)
    };
    (out3, $t:ty) => {
        [<$t>::from_f64(17.0); 3]
    };
    (complex, $t:ty) => {
        Z {
            re: <$t>::from_f64(17.0),
            im: <$t>::from_f64(19.0),
        }
    };
}
// Each row binds one core function to both exported precisions, with an independent field/position table.
macro_rules! functions {
    ($name:expr, $t:ty, $precision:ident, $a:ident, $s:ident, $o:ident, $d:ident) => {
        match $name {
            "brendel_bormann" => case!($t, $precision, $a, $s, $o, $d; brendel_bormann, rm_materialsoptical_brendel_bormann, rm_materialsoptical_brendel_bormann_f32, complex; [let rows: Vec<[$t; 4]> = $a[4..].chunks_exact(4).map(|r| r.try_into().unwrap()).collect();]; ($a[0], $a[1], $a[2], $a[3], &rows); ($a[0], $a[1], $a[2], $a[3], rows.as_ptr(), rows.len()); [("omega", 1), ("omega_p", 2), ("f0", 3), ("gamma0", 4), ("oscillators", 5), ("oscillators_len", 6)] .map(complex)),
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
            "nk_from_permittivity" => case!($t, $precision, $a, $s, $o, $d; optical::nk_from_permittivity, rm_materialsoptical_nk_from_permittivity, rm_materialsoptical_nk_from_permittivity_f32, complex; []; (optical::Complex::new($a[0], $a[1])); (Z { re: $a[0], im: $a[1] }); [("eps", 1)] .map(complex)),
            "permittivity_from_nk" => case!($t, $precision, $a, $s, $o, $d; optical::permittivity_from_nk, rm_materialsoptical_permittivity_from_nk, rm_materialsoptical_permittivity_from_nk_f32, complex; []; ($a[0], $a[1]); ($a[0], $a[1]); [("n", 1), ("k", 2)] .map(complex)),
            "absorption_coefficient" => case!($t, $precision, $a, $s, $o, $d; optical::absorption_coefficient, rm_materialsoptical_absorption_coefficient, rm_materialsoptical_absorption_coefficient_f32, out; []; ($a[0], $a[1]); ($a[0], $a[1]); [("k", 1), ("lambda", 2)] ),
            "photon_energy_ev" => case!($t, $precision, $a, $s, $o, $d; optical::photon_energy_ev, rm_materialsoptical_photon_energy_ev, rm_materialsoptical_photon_energy_ev_f32, out; []; ($a[0]); ($a[0]); [("lambda_um", 1)] ),
            "wavelength_um" => case!($t, $precision, $a, $s, $o, $d; optical::wavelength_um, rm_materialsoptical_wavelength_um, rm_materialsoptical_wavelength_um_f32, out; []; ($a[0]); ($a[0]); [("energy_ev", 1)] ),
            "extinction_coefficient" => case!($t, $precision, $a, $s, $o, $d; optical::extinction_coefficient, rm_materialsoptical_extinction_coefficient, rm_materialsoptical_extinction_coefficient_f32, out; []; ($a[0], $a[1]); ($a[0], $a[1]); [("alpha", 1), ("lambda", 2)] ),
            "wavenumber_per_cm" => case!($t, $precision, $a, $s, $o, $d; optical::wavenumber_per_cm, rm_materialsoptical_wavenumber_per_cm, rm_materialsoptical_wavenumber_per_cm_f32, out; []; ($a[0]); ($a[0]); [("lambda_um", 1)] ),
            "wavelength_from_wavenumber_um" => case!($t, $precision, $a, $s, $o, $d; optical::wavelength_from_wavenumber_um, rm_materialsoptical_wavelength_from_wavenumber_um, rm_materialsoptical_wavelength_from_wavenumber_um_f32, out; []; ($a[0]); ($a[0]); [("wavenumber_per_cm", 1)] ),
            "frequency_thz" => case!($t, $precision, $a, $s, $o, $d; optical::frequency_thz, rm_materialsoptical_frequency_thz, rm_materialsoptical_frequency_thz_f32, out; []; ($a[0]); ($a[0]); [("lambda_um", 1)] ),
            "wavelength_from_frequency_um" => case!($t, $precision, $a, $s, $o, $d; optical::wavelength_from_frequency_um, rm_materialsoptical_wavelength_from_frequency_um, rm_materialsoptical_wavelength_from_frequency_um_f32, out; []; ($a[0]); ($a[0]); [("frequency_thz", 1)] ),
            "drude" => case!($t, $precision, $a, $s, $o, $d; oscillator::drude, rm_materialsoptical_drude, rm_materialsoptical_drude_f32, complex; []; ($a[0], $a[1], $a[2], $a[3]); ($a[0], $a[1], $a[2], $a[3]); [("omega", 1), ("eps_inf", 2), ("omega_p", 3), ("gamma", 4)] .map(complex)),
            "tauc_lorentz" => case!($t, $precision, $a, $s, $o, $d; oscillator::tauc_lorentz, rm_materialsoptical_tauc_lorentz, rm_materialsoptical_tauc_lorentz_f32, complex; []; ($a[0], $a[1], $a[2], $a[3], $a[4], $a[5]); ($a[0], $a[1], $a[2], $a[3], $a[4], $a[5]); [("energy", 1), ("eps_inf", 2), ("a", 3), ("e0", 4), ("c", 5), ("eg", 6)] .map(complex)),
            "lorentz" => case!($t, $precision, $a, $s, $o, $d; oscillator::lorentz, rm_materialsoptical_lorentz, rm_materialsoptical_lorentz_f32, complex; [let rows: Vec<[$t; 3]> = $a[2..].chunks_exact(3).map(|r| r.try_into().unwrap()).collect();]; ($a[0], $a[1], &rows); ($a[0], $a[1], rows.as_ptr(), rows.len()); [("omega", 1), ("eps_inf", 2), ("oscillators", 3), ("oscillators_len", 4)] .map(complex)),
            "drude_lorentz" => case!($t, $precision, $a, $s, $o, $d; oscillator::drude_lorentz, rm_materialsoptical_drude_lorentz, rm_materialsoptical_drude_lorentz_f32, complex; [let rows: Vec<[$t; 3]> = $a[4..].chunks_exact(3).map(|r| r.try_into().unwrap()).collect();]; ($a[0], $a[1], $a[2], $a[3], &rows); ($a[0], $a[1], $a[2], $a[3], rows.as_ptr(), rows.len()); [("omega", 1), ("omega_p", 2), ("f0", 3), ("gamma0", 4), ("oscillators", 5), ("oscillators_len", 6)] .map(complex)),
            "polynomial" => case!($t, $precision, $a, $s, $o, $d; polynomial::polynomial, rm_materialsoptical_polynomial, rm_materialsoptical_polynomial_f32, out; [let rows: Vec<[$t; 2]> = $a[2..].chunks_exact(2).map(|r| r.try_into().unwrap()).collect();]; ($a[0], $a[1], &rows); ($a[0], $a[1], rows.as_ptr(), rows.len()); [("lambda", 1), ("a", 2), ("terms", 3), ("terms_len", 4)] ),
            "polynomial_derivatives" => case!($t, $precision, $a, $s, $o, $d; polynomial::polynomial_derivatives, rm_materialsoptical_polynomial_derivatives, rm_materialsoptical_polynomial_derivatives_f32, out3; [let rows: Vec<[$t; 2]> = $a[2..].chunks_exact(2).map(|r| r.try_into().unwrap()).collect();]; ($a[0], $a[1], &rows); ($a[0], $a[1], rows.as_ptr(), rows.len()); [("lambda", 1), ("a", 2), ("terms", 3), ("terms_len", 4)] ),
            "sellmeier" => case!($t, $precision, $a, $s, $o, $d; sellmeier::sellmeier, rm_materialsoptical_sellmeier, rm_materialsoptical_sellmeier_f32, out; [let rows: Vec<[$t; 2]> = $a[2..].chunks_exact(2).map(|r| r.try_into().unwrap()).collect();]; ($a[0], $a[1], &rows); ($a[0], $a[1], rows.as_ptr(), rows.len()); [("lambda", 1), ("a", 2), ("terms", 3), ("terms_len", 4)] ),
            "sellmeier2" => case!($t, $precision, $a, $s, $o, $d; sellmeier::sellmeier2, rm_materialsoptical_sellmeier2, rm_materialsoptical_sellmeier2_f32, out; [let rows: Vec<[$t; 2]> = $a[2..].chunks_exact(2).map(|r| r.try_into().unwrap()).collect();]; ($a[0], $a[1], &rows); ($a[0], $a[1], rows.as_ptr(), rows.len()); [("lambda", 1), ("a", 2), ("terms", 3), ("terms_len", 4)] ),
            "sellmeier_derivatives" => case!($t, $precision, $a, $s, $o, $d; sellmeier::sellmeier_derivatives, rm_materialsoptical_sellmeier_derivatives, rm_materialsoptical_sellmeier_derivatives_f32, out3; [let rows: Vec<[$t; 2]> = $a[2..].chunks_exact(2).map(|r| r.try_into().unwrap()).collect();]; ($a[0], $a[1], &rows); ($a[0], $a[1], rows.as_ptr(), rows.len()); [("lambda", 1), ("a", 2), ("terms", 3), ("terms_len", 4)] ),
            "formula4" => case!($t, $precision, $a, $s, $o, $d; polynomial::formula4, rm_materialsoptical_formula4, rm_materialsoptical_formula4_f32, out; [let rows: [$t; 17] = $a[1..].try_into().unwrap();]; ($a[0], &rows); ($a[0], &raw const rows); [("lambda", 1), ("c", 2)] ),
            "formula4_derivatives" => case!($t, $precision, $a, $s, $o, $d; polynomial::formula4_derivatives, rm_materialsoptical_formula4_derivatives, rm_materialsoptical_formula4_derivatives_f32, out3; [let rows: [$t; 17] = $a[1..].try_into().unwrap();]; ($a[0], &rows); ($a[0], &raw const rows); [("lambda", 1), ("c", 2)] ),
            "evaluate" => case!($t, $precision, $a, $s, $o, $d; formula::evaluate, rm_materialsoptical_evaluate, rm_materialsoptical_evaluate_f32, out; [let number: u8 = $s.split(',').next().unwrap().parse().unwrap(); let rows = &$a[2..];]; (number, rows, $a[1]); (number, rows.as_ptr(), rows.len(), $a[1]); [("formula", 1), ("coefficients", 2), ("coefficients_len", 3), ("lambda", 4), ("lambda", 0), ("a", 0), ("terms", 0), ("c", 0)] ),
            "refractive_index" => case!($t, $precision, $a, $s, $o, $d; materials::refractive_index, rm_materialsoptical_refractive_index, rm_materialsoptical_refractive_index_f32, out; [let index: usize = $s.split(',').next().unwrap().parse().unwrap(); let material = optical::materials::material(index).unwrap(); let record = capi::RmMaterialsopticalMaterial::from(material);]; (material, $a[1]); (&raw const record, $a[1]); [("material", 1), ("lambda_um", 2)] ),
            "interpolate_nk" => case!($t, $precision, $a, $s, $o, $d; tabulated::interpolate_nk, rm_materialsoptical_interpolate_nk, rm_materialsoptical_interpolate_nk_f32, complex; [let rows: Vec<[$t; 3]> = $a[1..].chunks_exact(3).map(|r| r.try_into().unwrap()).collect();]; ($a[0], &rows); ($a[0], rows.as_ptr(), rows.len()); [("lambda", 1), ("table", 2), ("table_len", 3)] .map(complex)),
            "kk_eps1" => case!($t, $precision, $a, $s, $o, $d; tabulated::kk_eps1, rm_materialsoptical_kk_eps1, rm_materialsoptical_kk_eps1_f32, out; [let rows: Vec<[$t; 2]> = $a[2..].chunks_exact(2).map(|r| r.try_into().unwrap()).collect();]; ($a[0], $a[1], &rows); ($a[0], $a[1], rows.as_ptr(), rows.len()); [("energy", 1), ("eps_inf", 2), ("table", 3), ("table_len", 4)] ),
            "parse_formula" => exact!($t, $precision, $s; formula, parse_formula, rm_materialsoptical_parse_formula, rm_materialsoptical_parse_formula_f32),
            "parse_tabulated" => exact!($t, $precision, $s; table, parse_tabulated, rm_materialsoptical_parse_tabulated, rm_materialsoptical_parse_tabulated_f32),
            "material" => exact!($t, $precision, $s; material, material, rm_materialsoptical_material, rm_materialsoptical_material),
            "find" => exact!($t, $precision, $s; find, find, rm_materialsoptical_find, rm_materialsoptical_find),
            _ => None,
        }
    };
}
macro_rules! case {
    ($t:ty, $precision:ident, $a:ident, $s:ident, $o:ident, $d:ident;
        $($path:ident)::+, $c64:ident, $c32:ident, $kind:ident;
        [$($setup:tt)*]; ($($core:expr),*); ($($c:expr),*); $positions:tt $(.map($convert:path))?) => {{
        let $a = $a();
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
impl<A: Bits, B: Bits> Bits for (A, B) {
    fn bits(&self) -> Vec<u64> {
        [self.0.bits(), self.1.bits()].concat()
    }
}
impl<T: Bits> Bits for Vec<T> {
    fn bits(&self) -> Vec<u64> {
        self.iter().flat_map(Bits::bits).collect()
    }
}
macro_rules! exact {
    ($t:ty, $precision:ident, $s:ident; formula, $core:ident, $c64:ident, $c32:ident) => {{
        let input = unescape($s);
        let result = optical::loader::$core::<$t>(&input).map(formula);
        let initial = F {
            formula: 0,
            range_um: [<$t>::from_f64(17.0); 2],
            coefficients: [<$t>::from_f64(19.0); 17],
            count: 0,
            references: core::ptr::null(),
            references_len: 0,
        };
        let mut out = initial;
        let mut detail = D::default();
        let invoke = pick!($precision, $c64, $c32);
        // SAFETY: input bytes are live; output and detail own disjoint writable storage.
        let code = unsafe { invoke(input.as_ptr(), input.len(), &raw mut out, &raw mut detail) };
        let positions = [
            ("text", 1),
            ("type", 0),
            ("wavelength_range", 0),
            ("coefficients", 0),
        ];
        Some(compare(result, &out, &initial, code, &detail, &positions))
    }};
    ($t:ty, $precision:ident, $s:ident; table, $core:ident, $c64:ident, $c32:ident) => {{
        let (capacity, escaped) = $s.split_once(',').unwrap();
        let input = unescape(escaped);
        let initial = (
            usize::MAX,
            vec![[<$t>::from_f64(17.0); 3]; capacity.parse().unwrap()],
        );
        let mut core_buffer = initial.1.clone();
        let result = optical::loader::$core(&input, &mut core_buffer).map(|n| (n, core_buffer));
        let mut out = initial.clone();
        let mut detail = D::default();
        // SAFETY: input bytes are live; row, count and detail outputs are aligned and disjoint.
        let code = unsafe {
            pick!($precision, $c64, $c32)(
                input.as_ptr(),
                input.len(),
                out.1.as_mut_ptr(),
                out.1.len(),
                &raw mut out.0,
                &raw mut detail,
            )
        };
        let positions = [("text", 1), ("out", 3)];
        Some(compare(result, &out, &initial, code, &detail, &positions))
    }};
    ($t:ty, $precision:ident, $s:ident; material, $core:ident, $c64:ident, $c32:ident) => {{
        let index = $s.parse().unwrap();
        let result = Ok(material(optical::materials::$core(index)));
        let initial = M {
            present: 17,
            ..M::default()
        };
        let mut out = initial;
        let mut detail = D::default();
        // SAFETY: output and detail own aligned disjoint writable storage.
        let code = unsafe { capi::$c64(index, &raw mut out, &raw mut detail) };
        Some(compare(result, &out, &initial, code, &detail, &[]))
    }};
    ($t:ty, $precision:ident, $s:ident; find, $core:ident, $c64:ident, $c32:ident) => {{
        let input = unescape($s);
        let result = Ok(material(optical::materials::$core(&input)));
        let initial = M {
            present: 17,
            ..M::default()
        };
        let mut out = initial;
        let mut detail = D::default();
        let invoke = capi::$c64;
        // SAFETY: input bytes are live; output and detail own disjoint writable storage.
        let code = unsafe { invoke(input.as_ptr(), input.len(), &raw mut out, &raw mut detail) };
        Some(compare(result, &out, &initial, code, &detail, &[]))
    }};
}
macro_rules! precision {
    ($module:ident => $t:ty, $precision:ident, $values:literal, $($data:literal),+) => {
        mod $module {
            use super::*;
            fn call(name: &str, s: &str) -> Option<Observation> {
                let a = || s.split(',').map(|v| <$t>::from_f64(v.parse().unwrap())).collect::<Vec<$t>>();
                functions!(name, $t, $precision, a, s, o, d)
            }
            fn sources() -> Vec<(&'static str, &'static str)> {
                vec![("exact.tsv", include_str!("../../tests/fixtures/exact.tsv")),
                    ($values, include_str!(concat!("../../tests/fixtures/", $values))),
                    $(($data, include_str!(concat!("../../tests/data/", $data)))),+]
            }
            // Given every fixture row, when exported calls run, then core bits and errors match.
            #[test]
            fn fixture_replay() {
                let mut failures = Vec::new();
                for (file, source) in sources() {
                    let (mut used, mut skipped, mut errors) = (0, 0, 0);
                    for (line, row) in source.lines().enumerate().filter(|(_, r)| !r.starts_with('#')).skip(1) {
                        let mut columns = row.split('\t');
                        let name = columns.next().unwrap();
                        let args = columns.next().unwrap();
                        if let Some(observation) = call(name, args) {
                            used += 1;
                            errors += usize::from(observation.0 != 0);
                            if !observation.3.is_empty() { failures.push(format!("{file}:{} {name}: {}", line + 1, observation.3)); }
                        } else { skipped += 1; }
                    }
                    println!("{} {file}: replayed={used}, errors={errors}, skipped={skipped}", stringify!($t));
                }
                assert!(failures.is_empty(), "{} differences\n{}", failures.len(), failures.iter().take(19).cloned().collect::<Vec<_>>().join("\n"));
            }
            // Given serial calls from four modules, when four threads repeat them, then codes and bits match.
            #[test]
            fn scoped_threads_match_serial() {
                let selected = ["sellmeier", "cauchy", "drude", "group_index"];
                let rows: Vec<_> = include_str!(concat!("../../tests/fixtures/", $values)).lines()
                    .filter_map(|r| r.split_once('\t')).filter(|(name, _)| selected.contains(name))
                    .map(|(name, rest)| (name, rest.split('\t').next().unwrap())).collect();
                for name in selected { assert!(rows.iter().any(|(n, _)| *n == name)); }
                let serial: Vec<_> = rows.iter().map(|(name, args)| call(name, args).unwrap()).collect();
                assert!(serial.iter().all(|o| o.3.is_empty()));
                std::thread::scope(|scope| {
                    for start in 0..4 {
                        let rows = &rows;
                        let serial = &serial;
                        scope.spawn(move || {
                            for _ in 0..3 {
                                for step in 0..rows.len() {
                                    let i = (step + start * rows.len() / 4) % rows.len();
                                    let (name, args) = rows[i];
                                    assert_eq!(call(name, args).unwrap(), serial[i], "{name} row {i}");
                                }
                            }
                        });
                    }
                });
            }
        }
    };
}
precision!(double => f64, double, "values.tsv", "cauchy_derivatives.tsv", "forms_derivatives.tsv",
    "kk_table.tsv", "optical_units.tsv", "polynomial_derivatives.tsv", "tauc_lorentz.tsv");
precision!(single => f32, single, "values_f32.tsv", "cauchy_derivatives_f32.tsv", "forms_derivatives_f32.tsv",
    "kk_table_f32.tsv", "optical_units_f32.tsv", "polynomial_derivatives_f32.tsv", "tauc_lorentz_f32.tsv");
