//! Given the C measured exports `_u` and `_f32_u`, when the reference table and edge cases are
//! replayed, then every scoped function has both forms whose nominal bits equal the plain Rust
//! results, deviations agree with the reference, notes and errors follow the header, and a failed
//! call leaves the output memory unchanged.
//! Scenarios: complete coverage, reference replay, warnings and unavailable outputs, errors leave
//! outputs untouched, header and export inventory, C99 program with four threads.

use core::error::Error;

mod tool_present;
use core::ptr::null_mut;
use ricemath_materials_optical::materials::MATERIALS;
use ricemath_materials_optical::{self as optical, Complex, Float};
use ricemath_materials_optical_capi::measured::*;
use ricemath_materials_optical_capi::{
    RmMaterialsopticalErrorDetail, RmMaterialsopticalMaterial, rm_materialsoptical_photon_energy_ev,
};
use tool_present::tool_present;

type Checked<T = ()> = Result<T, Box<dyn Error>>;
/// Status, error detail and the flattened `(value, std_dev, note)` of every output field.
struct Ran {
    code: i32,
    detail: RmMaterialsopticalErrorDetail,
    fields: Vec<(f64, f64, i32)>,
    unchanged: bool,
}

/// Conversion of a test number to the precision of the call.
fn at(v: &[f64], i: usize) -> f64 {
    v.get(i).copied().unwrap_or(f64::NAN)
}

trait Narrow {
    fn narrow(x: f64) -> Self;
}
impl Narrow for f64 {
    fn narrow(x: f64) -> Self {
        x
    }
}
impl Narrow for f32 {
    fn narrow(x: f64) -> Self {
        <f32 as Float>::from_f64(x)
    }
}

/// A result shape that can hold sentinels and be flattened.
trait Shape<T>: Copy {
    fn sentinel() -> Self;
    fn flat(&self) -> Vec<(f64, f64, i32)>;
}
fn sent<T: From<i8>>() -> RmMeasuredOutOf<T> {
    RmMeasuredOutOf {
        value: T::from(-77),
        std_dev: T::from(-77),
        note: -777,
    }
}
fn flat1<T: Copy + Into<f64>>(o: &RmMeasuredOutOf<T>) -> (f64, f64, i32) {
    (o.value.into(), o.std_dev.into(), o.note)
}
impl<T: Copy + Into<f64> + From<i8>> Shape<T> for RmMeasuredOutOf<T> {
    fn sentinel() -> Self {
        sent()
    }
    fn flat(&self) -> Vec<(f64, f64, i32)> {
        vec![flat1(self)]
    }
}
impl<T: Copy + Into<f64> + From<i8>> Shape<T> for RmMeasuredComplexOutOf<T> {
    fn sentinel() -> Self {
        Self {
            re: sent(),
            im: sent(),
        }
    }
    fn flat(&self) -> Vec<(f64, f64, i32)> {
        vec![flat1(&self.re), flat1(&self.im)]
    }
}
impl<T: Copy + Into<f64> + From<i8>> Shape<T> for RmMeasuredDerivativesOutOf<T> {
    fn sentinel() -> Self {
        Self {
            n: sent(),
            dn: sent(),
            d2n: sent(),
        }
    }
    fn flat(&self) -> Vec<(f64, f64, i32)> {
        vec![flat1(&self.n), flat1(&self.dn), flat1(&self.d2n)]
    }
}

/// The plain result of a core function, flattened to doubles.
trait PlainFlat {
    fn flat(self) -> Vec<f64>;
}
impl PlainFlat for f64 {
    fn flat(self) -> Vec<f64> {
        vec![self]
    }
}
impl PlainFlat for f32 {
    fn flat(self) -> Vec<f64> {
        vec![f64::from(self)]
    }
}
impl PlainFlat for Complex<f64> {
    fn flat(self) -> Vec<f64> {
        vec![self.re, self.im]
    }
}
impl PlainFlat for Complex<f32> {
    fn flat(self) -> Vec<f64> {
        vec![f64::from(self.re), f64::from(self.im)]
    }
}
impl PlainFlat for [f64; 3] {
    fn flat(self) -> Vec<f64> {
        self.to_vec()
    }
}
impl PlainFlat for [f32; 3] {
    fn flat(self) -> Vec<f64> {
        self.iter().map(|x| f64::from(*x)).collect()
    }
}

fn field(d: &RmMaterialsopticalErrorDetail) -> String {
    let bytes: Vec<u8> = d
        .field
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| c.to_ne_bytes()[0])
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}
fn sentinel_detail() -> RmMaterialsopticalErrorDetail {
    RmMaterialsopticalErrorDetail {
        code: -7,
        ..Default::default()
    }
}
fn same_fields<T: Copy + Into<f64> + From<i8>, S: Shape<T>>(s: &S) -> bool {
    s.flat() == S::sentinel().flat()
}

macro_rules! call_one {
    ($f:ident, $t:ty, $shape:ident, [$($i:tt),+], $v:expr, $u:expr) => {{
        let (v, u) = ($v, $u);
        let mut out: $shape<$t> = Shape::<$t>::sentinel();
        let mut detail = sentinel_detail();
        // SAFETY: `out` and `detail` are writable, aligned and disjoint.
        let code = unsafe {
            $f($(RmMeasuredOf { value: Narrow::narrow(at(v, $i)), std_dev: Narrow::narrow(at(u, $i)) }),+, &raw mut out, &raw mut detail)
        };
        Ran { code, detail, fields: out.flat(), unchanged: same_fields::<$t, _>(&out) }
    }};
}
macro_rules! define {
    ($(($name:literal, $f:ident, $g:ident, $plain:path, $shape:ident, [$($i:tt),+]);)+) => {
        /// Names of every scoped function with a measured call.
        const NAMES: &[&str] = &[$($name),+];
        fn measured64(name: &str, v: &[f64], u: &[f64]) -> Ran {
            match name {
                $($name => call_one!($f, f64, $shape, [$($i),+], v, u),)+
                _ => unreachable!("{name}"),
            }
        }
        fn measured32(name: &str, v: &[f64], u: &[f64]) -> Ran {
            match name {
                $($name => call_one!($g, f32, $shape, [$($i),+], v, u),)+
                _ => unreachable!("{name}"),
            }
        }
        fn plain64(name: &str, v: &[f64]) -> Option<Vec<f64>> {
            match name {
                $($name => $plain($(at(v, $i)),+).ok().map(PlainFlat::flat),)+
                _ => None,
            }
        }
        fn plain32(name: &str, v: &[f64]) -> Option<Vec<f64>> {
            match name {
                $($name => $plain($(<f32 as Float>::from_f64(at(v, $i))),+).ok().map(PlainFlat::flat),)+
                _ => None,
            }
        }
    };
}
/// Plain `nk_from_permittivity` with the two parts of eps as separate arguments.
fn nk_from_eps<T: Float>(re: T, im: T) -> Result<Complex<T>, optical::Error> {
    optical::optical::nk_from_permittivity(Complex::new(re, im))
}
use m::{RmMeasuredComplexOutOf as C, RmMeasuredDerivativesOutOf as D, RmMeasuredOutOf as O};
use ricemath_materials_optical_capi::measured as m;
define! {
    ("absorption_coefficient", rm_materials_optical_absorption_coefficient_u, rm_materials_optical_absorption_coefficient_f32_u, optical::optical::absorption_coefficient, O, [0, 1]);
    ("extinction_coefficient", rm_materials_optical_extinction_coefficient_u, rm_materials_optical_extinction_coefficient_f32_u, optical::optical::extinction_coefficient, O, [0, 1]);
    ("photon_energy_ev", rm_materials_optical_photon_energy_ev_u, rm_materials_optical_photon_energy_ev_f32_u, optical::optical::photon_energy_ev, O, [0]);
    ("wavelength_um", rm_materials_optical_wavelength_um_u, rm_materials_optical_wavelength_um_f32_u, optical::optical::wavelength_um, O, [0]);
    ("wavenumber_per_cm", rm_materials_optical_wavenumber_per_cm_u, rm_materials_optical_wavenumber_per_cm_f32_u, optical::optical::wavenumber_per_cm, O, [0]);
    ("wavelength_from_wavenumber_um", rm_materials_optical_wavelength_from_wavenumber_um_u, rm_materials_optical_wavelength_from_wavenumber_um_f32_u, optical::optical::wavelength_from_wavenumber_um, O, [0]);
    ("frequency_thz", rm_materials_optical_frequency_thz_u, rm_materials_optical_frequency_thz_f32_u, optical::optical::frequency_thz, O, [0]);
    ("wavelength_from_frequency_um", rm_materials_optical_wavelength_from_frequency_um_u, rm_materials_optical_wavelength_from_frequency_um_f32_u, optical::optical::wavelength_from_frequency_um, O, [0]);
    ("permittivity_from_nk", rm_materials_optical_permittivity_from_nk_u, rm_materials_optical_permittivity_from_nk_f32_u, optical::optical::permittivity_from_nk, C, [0, 1]);
    ("nk_from_permittivity", rm_materials_optical_nk_from_permittivity_u, rm_materials_optical_nk_from_permittivity_f32_u, nk_from_eps, C, [0, 1]);
    ("drude", rm_materials_optical_drude_u, rm_materials_optical_drude_f32_u, optical::oscillator::drude, C, [0, 1, 2, 3]);
    ("tauc_lorentz", rm_materials_optical_tauc_lorentz_u, rm_materials_optical_tauc_lorentz_f32_u, optical::oscillator::tauc_lorentz, C, [0, 1, 2, 3, 4, 5]);
    ("conrady", rm_materials_optical_conrady_u, rm_materials_optical_conrady_f32_u, optical::cauchy::conrady, O, [0, 1, 2, 3]);
    ("conrady_derivatives", rm_materials_optical_conrady_derivatives_u, rm_materials_optical_conrady_derivatives_f32_u, optical::cauchy::conrady_derivatives, D, [0, 1, 2, 3]);
    ("group_index", rm_materials_optical_group_index_u, rm_materials_optical_group_index_f32_u, optical::derived::group_index, O, [0, 1, 2]);
    ("group_velocity_dispersion", rm_materials_optical_group_velocity_dispersion_u, rm_materials_optical_group_velocity_dispersion_f32_u, optical::derived::group_velocity_dispersion, O, [0, 1]);
    ("dispersion_parameter", rm_materials_optical_dispersion_parameter_u, rm_materials_optical_dispersion_parameter_f32_u, optical::derived::dispersion_parameter, O, [0, 1]);
    ("abbe_number", rm_materials_optical_abbe_number_u, rm_materials_optical_abbe_number_f32_u, optical::derived::abbe_number, O, [0, 1, 2]);
}

/// `refractive_index` has a material first; `which` selects the precision.
fn material_call(index: usize, wide: bool, value: f64, sd: f64) -> Ran {
    let Some(first) = MATERIALS.get(index) else {
        return Ran {
            code: -1,
            detail: sentinel_detail(),
            fields: Vec::new(),
            unchanged: false,
        };
    };
    let record = RmMaterialsopticalMaterial::from(first);
    let mut detail = sentinel_detail();
    if wide {
        let mut out: RmMeasuredOutOf<f64> = Shape::<f64>::sentinel();
        // SAFETY: the record, `out` and `detail` are valid, aligned and disjoint.
        let code = unsafe {
            rm_materials_optical_refractive_index_u(
                &raw const record,
                RmMeasuredOf { value, std_dev: sd },
                &raw mut out,
                &raw mut detail,
            )
        };
        Ran {
            code,
            detail,
            fields: out.flat(),
            unchanged: same_fields::<f64, _>(&out),
        }
    } else {
        let mut out: RmMeasuredOutOf<f32> = Shape::<f32>::sentinel();
        // SAFETY: the record, `out` and `detail` are valid, aligned and disjoint.
        let code = unsafe {
            rm_materials_optical_refractive_index_f32_u(
                &raw const record,
                RmMeasuredOf {
                    value: Narrow::narrow(value),
                    std_dev: Narrow::narrow(sd),
                },
                &raw mut out,
                &raw mut detail,
            )
        };
        Ran {
            code,
            detail,
            fields: out.flat(),
            unchanged: same_fields::<f32, _>(&out),
        }
    }
}
fn plain_index(index: usize, value: f64, wide: bool) -> Option<f64> {
    let m = MATERIALS.get(index)?;
    if wide {
        optical::materials::refractive_index(m, value).ok()
    } else {
        optical::materials::refractive_index(m, <f32 as Float>::from_f64(value))
            .ok()
            .map(f64::from)
    }
}

fn csv(text: &str) -> Checked<Vec<f64>> {
    Ok(text.split(',').map(str::parse).collect::<Result<_, _>>()?)
}
fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance * expected.abs() + 1e-13,
        "{actual:e} != {expected:e}"
    );
}
fn run(name: &str, material: usize, wide: bool, v: &[f64], u: &[f64]) -> Ran {
    if name == "refractive_index" {
        material_call(material, wide, at(v, 0), at(u, 0))
    } else if wide {
        measured64(name, v, u)
    } else {
        measured32(name, v, u)
    }
}
fn plain(name: &str, material: usize, wide: bool, v: &[f64]) -> Option<Vec<f64>> {
    if name == "refractive_index" {
        plain_index(material, at(v, 0), wide).map(|x| vec![x])
    } else if wide {
        plain64(name, v)
    } else {
        plain32(name, v)
    }
}

#[test]
fn complete_measured_call_coverage_and_reference_replay() -> Checked {
    let mut seen = std::collections::BTreeSet::new();
    for line in include_str!("../../tests/data/uncertain_reference.tsv")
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
            _gradient,
            sd,
            tolerance,
        ] = cols.as_slice()
        else {
            return Err("bad row".into());
        };
        let Some(base) = name.strip_suffix("_u") else {
            continue;
        };
        let (v, u) = (csv(args)?, csv(sigma)?);
        let material: usize = material.parse()?;
        let k: usize = component.parse()?;
        let tol: f64 = tolerance.parse()?;
        for wide in [true, false] {
            let ran = run(base, material, wide, &v, &u);
            assert_eq!(ran.code, 0, "{line}");
            assert_eq!(ran.detail.code, 0, "{line}");
            let (got, spread, _) = ran.fields[k];
            let plain_bits = plain(base, material, wide, &v).ok_or("plain failed")?;
            if wide {
                // The nominal output is the plain output bit for bit.
                assert_eq!(got.to_bits(), plain_bits[k].to_bits(), "{line}");
                close(got, value.parse()?, tol);
                close(spread, sd.parse()?, tol);
            } else {
                assert_eq!(got.to_bits(), plain_bits[k].to_bits(), "{line}");
                close(got, value.parse()?, 1e-3);
                close(spread, sd.parse()?, 5e-3);
            }
            // All-exact inputs return zero deviation.
            let exact = run(base, material, wide, &v, &vec![0.0; v.len()]);
            assert_eq!(exact.code, 0, "{line}");
            assert_eq!(exact.fields[k].1, 0.0, "{line}");
        }
        seen.insert(base.to_owned());
    }
    assert_eq!(seen.len(), 19, "{seen:?}");
    for name in NAMES.iter().chain(&["refractive_index"]) {
        assert!(seen.contains(*name), "{name} has no reference row");
    }
    Ok(())
}

#[test]
fn warnings_and_unavailable_outputs() {
    for wide in [true, false] {
        // The two-standard-deviation interval of lambda reaches zero.
        let near = run(
            "absorption_coefficient",
            0,
            wide,
            &[0.1, 0.8],
            &[0.001, 0.4],
        );
        assert_eq!((near.code, near.fields[0].2), (0, 1 + 256 * 2), "{wide}");
        let quiet = run(
            "absorption_coefficient",
            0,
            wide,
            &[0.1, 0.8],
            &[0.001, 0.001],
        );
        assert_eq!((quiet.code, quiet.fields[0].2), (0, 0));
        let [lo, _] = MATERIALS[0].range_um;
        let edge = material_call(0, wide, lo + 0.01, 0.01);
        assert_eq!((edge.code, edge.fields[0].2), (0, 1 + 256), "{wide}");
    }
    // A slope that is not finite makes only the affected field unavailable.
    let part = run(
        "conrady_derivatives",
        0,
        true,
        &[1e-80, 1.5, 0.01, 0.0],
        &[1e-83, 0.0, 0.0, 0.0],
    );
    assert_eq!(part.code, 0, "{:?}", part.fields);
    assert!(!part.unchanged);
    let unavailable: Vec<_> = part.fields.iter().map(|f| f.2 % 256 == 2).collect();
    assert_eq!(unavailable, [false, false, true], "{:?}", part.fields);
    let (value, sd, note) = part.fields[2];
    assert!(value.is_nan() && sd.is_nan());
    assert_eq!(note, 2 + 256, "the note names lambda, the first input");
    // A jump that leaves no output is an error and the output memory is unchanged.
    let jump = run(
        "conrady_derivatives",
        0,
        true,
        &[1e-100, 1.5, 0.01, 0.0],
        &[1e-103, 0.0, 0.0, 0.0],
    );
    assert_eq!(jump.code & 255, 2);
    assert!(jump.unchanged);
}

#[test]
fn errors_leave_outputs_untouched() {
    for wide in [true, false] {
        for bad in [-0.1, f64::INFINITY, f64::NAN] {
            let ran = run(
                "absorption_coefficient",
                0,
                wide,
                &[0.1, 0.8],
                &[0.001, bad],
            );
            assert_eq!(ran.code & 255, 1);
            assert_eq!(ran.code >> 8, 2, "position of the second input");
            assert_eq!(field(&ran.detail), "std_dev");
            assert!(ran.unchanged);
            let first = run(
                "conrady",
                0,
                wide,
                &[1.0, 1.5, 0.01, 0.001],
                &[bad, 0.0, 0.0, 0.0],
            );
            assert_eq!(first.code & 255, 1);
            assert_eq!(field(&first.detail), "std_dev");
            assert!(first.unchanged);
        }
        let range = MATERIALS[0].range_um;
        let outside = material_call(0, wide, range[1] + 1.0, 0.0);
        assert_eq!(outside.code & 255, 1);
        assert!(outside.unchanged);
        let negative = run("photon_energy_ev", 0, wide, &[-1.0], &[0.0]);
        assert_eq!(negative.code & 255, 1);
        assert!(negative.unchanged);
        let seam = run("abbe_number", 0, wide, &[1.5, 1.6, 1.6], &[0.0, 0.0, 0.0]);
        assert_ne!(seam.code, 0);
        assert!(seam.unchanged);
    }
}

#[test]
fn nominal_errors_equal_plain_errors() {
    let mut plain_detail = sentinel_detail();
    let mut plain_out = 5.0_f64;
    // SAFETY: the output and detail are valid and disjoint.
    let plain_code = unsafe {
        rm_materialsoptical_photon_energy_ev(-1.0, &raw mut plain_out, &raw mut plain_detail)
    };
    let ran = run("photon_energy_ev", 0, true, &[-1.0], &[0.1]);
    assert_eq!(ran.code, plain_code);
    assert_eq!(field(&ran.detail), field(&plain_detail));
    assert_eq!(ran.detail.reason, plain_detail.reason);
    assert_eq!(plain_out, 5.0);
}

#[test]
fn required_null_pointers_change_nothing() {
    let v = RmMeasuredOf {
        value: 1.0_f64,
        std_dev: 0.1,
    };
    let mut detail = sentinel_detail();
    // SAFETY: a null output is rejected before any write; detail is valid.
    let code = unsafe { rm_materials_optical_photon_energy_ev_u(v, null_mut(), &raw mut detail) };
    assert_eq!(code & 255, 3);
    assert_eq!(field(&detail), "out");
    let mut out: RmMeasuredOutOf<f64> = Shape::<f64>::sentinel();
    // SAFETY: a null detail is allowed.
    let code = unsafe { rm_materials_optical_photon_energy_ev_u(v, &raw mut out, null_mut()) };
    assert_eq!(code, 0);
    let mut out32: RmMeasuredOutOf<f32> = Shape::<f32>::sentinel();
    let mut detail = sentinel_detail();
    // SAFETY: a null material is rejected; the output and detail are valid.
    let code = unsafe {
        rm_materials_optical_refractive_index_f32_u(
            core::ptr::null(),
            RmMeasuredOf {
                value: 1.0_f32,
                std_dev: 0.0,
            },
            &raw mut out32,
            &raw mut detail,
        )
    };
    assert_eq!(code & 255, 3);
    assert_eq!(field(&detail), "material");
    assert!(same_fields::<f32, _>(&out32));
}

#[test]
fn header_matches_exports() -> Checked {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let header =
        std::fs::read_to_string(root.join("capi/include/ricemath_materials_optical_uncertain.h"))?;
    let source = std::fs::read_to_string(root.join("capi/src/measured.rs"))?;
    let names = |text: &str, prefix: &str| {
        let mut set = std::collections::BTreeSet::new();
        for word in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
            if word.starts_with("rm_materials_optical_")
                && (word.ends_with("_u") || word.ends_with("_f32_u"))
                && word.contains(prefix)
            {
                set.insert(word.to_owned());
            }
        }
        set
    };
    let declared = names(&header, "");
    let exported = names(&source, "");
    assert_eq!(declared, exported);
    assert_eq!(declared.len(), 38);
    let plain_header =
        std::fs::read_to_string(root.join("capi/include/ricemath_materialsoptical.h"))?;
    assert!(!plain_header.contains("RmMeasured"));
    Ok(())
}

#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn c99_four_thread_program() -> Checked {
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| root.join("target"), std::path::PathBuf::from);
    let library = target
        .join("release")
        .join("libricemath_materials_optical_capi.a");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let status = std::process::Command::new(cargo)
        .args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ricemath-materials-optical-capi",
        ])
        .current_dir(&root)
        .status()?;
    assert!(status.success(), "cargo build of the C library failed");
    let binary = std::env::temp_dir().join(format!("rm_measured_c_{}", std::process::id()));
    let build = std::process::Command::new("cc")
        .args([
            "-std=c99",
            "-D_POSIX_C_SOURCE=200809L",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
            "-I",
        ])
        .arg(root.join("capi/include"))
        .arg(root.join("capi/tests/measured.c"))
        .arg(&library)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&binary)
        .output()?;
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = std::process::Command::new(&binary).output()?;
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stdout)
    );
    Ok(())
}

#[test]
fn documentation_is_plain_first_and_its_example_runs() -> Checked {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let page = std::fs::read_to_string(root.join("docs/c-api.md"))?;
    let at = |needle: &str| page.find(needle).ok_or_else(|| format!("missing {needle}"));
    let section = at("## Numbers with an uncertainty")?;
    assert!(at("## Functions")? < section);
    assert!(section < at("## Technical notes")?);
    let heads = [
        "### Read the note first",
        "### Units and temperature differences",
        "### Lower-level form",
    ];
    let places: Vec<_> = heads.iter().map(|h| at(h)).collect::<Result<_, _>>()?;
    assert!(section < places[0] && places[0] < places[1] && places[1] < places[2]);
    assert!(places[2] < at("## Technical notes")?);
    assert!(page[section..].contains("rm_materialsoptical_absorption_coefficient("));
    assert!(page[section..].contains("rm_materials_optical_absorption_coefficient_u("));
    assert!(page[section..].contains("_f32_u"));
    let fence = page[section..].find("```c\n").ok_or("no C example")? + section + 5;
    let end = page[fence..].find("```").ok_or("open fence")? + fence;
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    let dir = std::env::temp_dir().join(format!("rm_measured_doc_{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join("doc.c"), &page[fence..end])?;
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| root.join("target"), std::path::PathBuf::from);
    let library = target.join("release/libricemath_materials_optical_capi.a");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let status = std::process::Command::new(cargo)
        .args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ricemath-materials-optical-capi",
        ])
        .current_dir(&root)
        .status()?;
    assert!(status.success(), "cargo build of the C library failed");
    let build = std::process::Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root.join("capi/include"))
        .arg(dir.join("doc.c"))
        .arg(&library)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(dir.join("doc"))
        .output()?;
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = std::process::Command::new(dir.join("doc")).output()?;
    assert!(run.status.success());
    let text = String::from_utf8_lossy(&run.stdout);
    assert!(text.starts_with("alpha="), "{text}");
    Ok(())
}
