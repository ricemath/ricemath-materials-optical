//! Given the C `_propagate` exports, when the reference table and edge cases are replayed, then
//! values, deviations, gradients, notes and errors agree with the core crate and the reference.
//! Scenarios: replay, linked and exact inputs, range warning, seams, atomic errors, four threads.

use core::error::Error;
use core::ptr::{null, null_mut};
use ricemath_materials_optical::materials::MATERIALS;
use ricemath_materials_optical_capi::propagate::*;
use ricemath_materials_optical_capi::{RmMaterialsopticalErrorDetail, RmMaterialsopticalMaterial};

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;
#[cfg(all(unix, not(target_env = "musl")))]
use tool_present::tool_present;

type Checked<T = ()> = Result<T, Box<dyn Error>>;
type Export = unsafe extern "C" fn(
    *const f64,
    *const f64,
    *const f64,
    *mut f64,
    *mut f64,
    *mut i32,
    *mut f64,
    *mut RmMaterialsopticalErrorDetail,
) -> i32;

/// Name, export, input count and output count of every plain-input function.
const TABLE: [(&str, Export, usize, usize); 19] = [
    (
        "absorption_coefficient",
        rm_materials_optical_absorption_coefficient_propagate,
        2,
        1,
    ),
    (
        "extinction_coefficient",
        rm_materials_optical_extinction_coefficient_propagate,
        2,
        1,
    ),
    (
        "photon_energy_ev",
        rm_materials_optical_photon_energy_ev_propagate,
        1,
        1,
    ),
    (
        "wavelength_um",
        rm_materials_optical_wavelength_um_propagate,
        1,
        1,
    ),
    (
        "wavenumber_per_cm",
        rm_materials_optical_wavenumber_per_cm_propagate,
        1,
        1,
    ),
    (
        "wavelength_from_wavenumber_um",
        rm_materials_optical_wavelength_from_wavenumber_um_propagate,
        1,
        1,
    ),
    (
        "frequency_thz",
        rm_materials_optical_frequency_thz_propagate,
        1,
        1,
    ),
    (
        "wavelength_from_frequency_um",
        rm_materials_optical_wavelength_from_frequency_um_propagate,
        1,
        1,
    ),
    (
        "permittivity_from_nk",
        rm_materials_optical_permittivity_from_nk_propagate,
        2,
        2,
    ),
    (
        "nk_from_permittivity",
        rm_materials_optical_nk_from_permittivity_propagate,
        2,
        2,
    ),
    ("drude", rm_materials_optical_drude_propagate, 4, 2),
    (
        "tauc_lorentz",
        rm_materials_optical_tauc_lorentz_propagate,
        6,
        2,
    ),
    ("conrady", rm_materials_optical_conrady_propagate, 4, 1),
    (
        "conrady_derivatives",
        rm_materials_optical_conrady_derivatives_propagate,
        4,
        3,
    ),
    (
        "group_index",
        rm_materials_optical_group_index_propagate,
        3,
        1,
    ),
    (
        "group_velocity_dispersion",
        rm_materials_optical_group_velocity_dispersion_propagate,
        2,
        1,
    ),
    (
        "dispersion_parameter",
        rm_materials_optical_dispersion_parameter_propagate,
        2,
        1,
    ),
    (
        "abbe_number",
        rm_materials_optical_abbe_number_propagate,
        3,
        1,
    ),
    (
        "refractive_index",
        rm_materials_optical_absorption_coefficient_propagate,
        1,
        1,
    ),
];

type Case = (String, Option<usize>, Vec<f64>, Vec<f64>);

#[derive(Debug, Clone, PartialEq)]
struct Out {
    code: i32,
    detail: RmMaterialsopticalErrorDetail,
    value: Vec<f64>,
    sd: Vec<f64>,
    note: Vec<i32>,
    grad: Vec<f64>,
}

fn export(name: &str) -> Option<(Export, usize, usize)> {
    TABLE
        .iter()
        .find(|row| row.0 == name && name != "refractive_index")
        .map(|row| (row.1, row.2, row.3))
}

fn offdiagonal(n: usize, r: f64) -> Vec<f64> {
    (0..n * n)
        .map(|i| if i / n == i % n { 1.0 } else { r })
        .collect()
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

/// Call an export with sentinel-filled outputs; `material` selects `refractive_index`.
fn call(
    name: &str,
    material: Option<usize>,
    v: &[f64],
    u: &[f64],
    corr: Option<&[f64]>,
    grad: bool,
) -> Out {
    let k = match name {
        "conrady_derivatives" => 3,
        "permittivity_from_nk" | "nk_from_permittivity" | "drude" | "tauc_lorentz" => 2,
        _ => 1,
    };
    let mut out = Out {
        code: -1,
        detail: RmMaterialsopticalErrorDetail {
            code: -7,
            ..Default::default()
        },
        value: vec![-777.0; k],
        sd: vec![-777.0; k],
        note: vec![-777; k],
        grad: vec![-777.0; k * v.len()],
    };
    let c = corr.map_or(null(), <[f64]>::as_ptr);
    let g = if grad {
        out.grad.as_mut_ptr()
    } else {
        null_mut()
    };
    let record = material
        .and_then(|i| MATERIALS.get(i))
        .map(RmMaterialsopticalMaterial::from);
    if let Some(record) = record {
        // SAFETY: all arrays have the lengths the export documents and outlive the call.
        out.code = unsafe {
            rm_materials_optical_refractive_index_propagate(
                &raw const record,
                v.as_ptr(),
                u.as_ptr(),
                c,
                out.value.as_mut_ptr(),
                out.sd.as_mut_ptr(),
                out.note.as_mut_ptr(),
                g,
                &raw mut out.detail,
            )
        };
    } else if let Some((f, _, _)) = export(name) {
        // SAFETY: all arrays have the lengths the export documents and outlive the call.
        out.code = unsafe {
            f(
                v.as_ptr(),
                u.as_ptr(),
                c,
                out.value.as_mut_ptr(),
                out.sd.as_mut_ptr(),
                out.note.as_mut_ptr(),
                g,
                &raw mut out.detail,
            )
        };
    }
    out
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

#[test]
fn propagation_reference_replay() -> Checked {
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
            gradient,
            sd,
            tolerance,
        ] = cols.as_slice()
        else {
            return Err("bad row".into());
        };
        let Some(base) = name.strip_suffix("_propagate") else {
            continue;
        };
        let (v, u) = (csv(args)?, csv(sigma)?);
        let corr = offdiagonal(v.len(), 0.25);
        let material: usize = material.parse()?;
        let out = call(
            base,
            (base == "refractive_index").then_some(material),
            &v,
            &u,
            Some(&corr),
            true,
        );
        assert_eq!(out.code, 0, "{line}");
        let k: usize = component.parse()?;
        let tol: f64 = tolerance.parse()?;
        close(out.value[k], value.parse()?, tol);
        close(out.sd[k], sd.parse()?, tol);
        for (got, want) in out.grad[k * v.len()..].iter().zip(csv(gradient)?) {
            close(*got, want, tol);
        }
        seen.insert(base.to_owned());
    }
    assert_eq!(seen.len(), 19, "{seen:?}");
    Ok(())
}

#[test]
fn linked_and_exact_inputs() {
    let (v, u) = ([0.1, 0.8], [0.002, 0.01]);
    let r = [1.0, 0.5, 0.5, 1.0];
    let linked = call("absorption_coefficient", None, &v, &u, Some(&r), true);
    let independent = call("absorption_coefficient", None, &v, &u, None, true);
    let identity = call(
        "absorption_coefficient",
        None,
        &v,
        &u,
        Some(&[1.0, 0.0, 0.0, 1.0]),
        true,
    );
    assert_eq!(independent, identity);
    let g = &linked.grad;
    let variance = g[0] * g[0] * u[0] * u[0]
        + g[1] * g[1] * u[1] * u[1]
        + 2.0 * g[0] * g[1] * u[0] * u[1] * 0.5;
    close(linked.sd[0] * linked.sd[0], variance, 1e-12);
    let exact = call("absorption_coefficient", None, &v, &[0.0, 0.01], None, true);
    assert_eq!(exact.grad, linked.grad);
    let none = call("absorption_coefficient", None, &v, &[0.0, 0.0], None, true);
    assert_eq!((none.code, none.sd[0], none.note[0]), (0, 0.0, 0));
    assert_eq!(none.grad, linked.grad);
}

#[test]
fn input_range_warning() {
    let index = 0;
    let [lo, hi] = MATERIALS[index].range_um;
    let touching = call(
        "refractive_index",
        Some(index),
        &[lo + 0.2],
        &[0.1],
        None,
        true,
    );
    assert_eq!((touching.code, touching.note[0]), (0, 0));
    let crossing = call(
        "refractive_index",
        Some(index),
        &[lo + 0.2],
        &[0.11],
        None,
        true,
    );
    assert_eq!((crossing.code, crossing.note[0]), (0, 1 + 256));
    assert!(crossing.sd[0] > 0.0);
    let upper = call(
        "refractive_index",
        Some(index),
        &[hi - 0.01],
        &[0.01],
        Some(&[1.0]),
        false,
    );
    assert_eq!((upper.code, upper.note[0]), (0, 1 + 256));
}

#[test]
fn seams_and_jumps_follow_the_core_crate() {
    use ricemath_materials_optical::oscillator::tauc_lorentz_propagate;
    let v = [2.0, 1.0, 50.0, 4.0, 1.5, 2.0];
    let u = [0.01, 0.0, 0.0, 0.0, 0.0, 0.01];
    let out = call("tauc_lorentz", None, &v, &u, None, true);
    let core = tauc_lorentz_propagate(v, u, None);
    match core {
        Ok(f) => {
            assert_eq!(out.code, 0);
            for (k, slot) in [f.re, f.im].into_iter().enumerate() {
                if let Ok(p) = slot {
                    assert_eq!(out.value[k].to_bits(), p.output.value.to_bits());
                    assert_eq!(out.sd[k].to_bits(), p.output.std_dev.to_bits());
                    assert_eq!(out.note[k] % 256, i32::from(p.output.warning.is_some()));
                    assert_eq!(out.grad[k * 6..(k + 1) * 6], p.gradient);
                } else {
                    assert!(out.value[k].is_nan() && out.sd[k].is_nan());
                    assert_eq!(out.note[k] % 256, 2);
                }
            }
        }
        Err(_) => assert_ne!(out.code, 0),
    }
}

#[test]
fn atomic_errors_and_optional_pointers() {
    let (v, u) = ([0.1, 0.8], [0.001, 0.001]);
    let good = call("absorption_coefficient", None, &v, &u, None, false);
    assert_eq!(good.code, 0);
    assert!(
        good.grad
            .iter()
            .all(|g| g.to_bits() == (-777.0_f64).to_bits())
    );
    for bad in [-0.1, f64::INFINITY, f64::NAN] {
        let out = call(
            "absorption_coefficient",
            None,
            &v,
            &[0.001, bad],
            None,
            true,
        );
        assert_eq!(out.code & 255, 1);
        assert_eq!(field(&out.detail), "std_dev");
        assert_eq!(
            (out.value[0], out.sd[0], out.note[0]),
            (-777.0, -777.0, -777)
        );
        assert!(
            out.grad
                .iter()
                .all(|g| g.to_bits() == (-777.0_f64).to_bits())
        );
    }
    let outside = call("absorption_coefficient", None, &[0.1, -0.8], &u, None, true);
    assert_ne!(outside.code, 0);
    assert_eq!(outside.value[0], -777.0);
    let range = MATERIALS[0].range_um;
    let material = call(
        "refractive_index",
        Some(0),
        &[range[1] + 1.0],
        &[0.0],
        None,
        true,
    );
    assert_ne!(material.code, 0);
    assert_eq!(material.value[0], -777.0);
    let asymmetric = call(
        "absorption_coefficient",
        None,
        &v,
        &u,
        Some(&[1.0, 0.2, 0.3, 1.0]),
        true,
    );
    assert_eq!(field(&asymmetric.detail), "corr");
}

#[test]
fn required_null_pointers_change_nothing() {
    let (v, u) = ([0.1, 0.8], [0.001, 0.001]);
    // A required null pointer is reported before any write.
    let mut value = [-777.0];
    // SAFETY: only the null checks run; no pointer is dereferenced.
    let code = unsafe {
        rm_materials_optical_photon_energy_ev_propagate(
            v.as_ptr(),
            u.as_ptr(),
            null(),
            value.as_mut_ptr(),
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
        )
    };
    assert_eq!(code & 255, 3);
    assert_eq!(value[0], -777.0);
    // SAFETY: the null material is reported before any other pointer is used.
    let code = unsafe {
        rm_materials_optical_refractive_index_propagate(
            null(),
            v.as_ptr(),
            u.as_ptr(),
            null(),
            value.as_mut_ptr(),
            value.as_mut_ptr(),
            null_mut(),
            null_mut(),
            null_mut(),
        )
    };
    assert_eq!(code, 3 + 256);
}

#[test]
fn four_concurrent_propagation_callers() {
    let cases: Vec<Case> = vec![
        (
            "absorption_coefficient".into(),
            None,
            vec![0.1, 0.8],
            vec![0.001, 0.002],
        ),
        (
            "refractive_index".into(),
            Some(0),
            vec![MATERIALS[0].range_um[0] + 0.01],
            vec![0.02],
        ),
        (
            "drude".into(),
            None,
            vec![1.0, 2.0, 3.0, 0.5],
            vec![0.01; 4],
        ),
        (
            "abbe_number".into(),
            None,
            vec![1.5, 1.6, 1.4],
            vec![-1.0; 3],
        ),
    ];
    let serial: Vec<Out> = cases
        .iter()
        .map(|c| call(&c.0, c.1, &c.2, &c.3, None, true))
        .collect();
    std::thread::scope(|scope| {
        for (case, want) in cases.iter().zip(&serial) {
            scope.spawn(move || {
                for _ in 0..200 {
                    assert_eq!(&call(&case.0, case.1, &case.2, &case.3, None, true), want);
                }
            });
        }
    });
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
    if !library.is_file() {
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
    }
    let binary = std::env::temp_dir().join(format!("rm_propagate_c_{}", std::process::id()));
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
        .arg(root.join("capi/tests/propagate.c"))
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
