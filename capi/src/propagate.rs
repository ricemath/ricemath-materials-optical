//! Correlated uncertainty propagation at the C boundary (`_propagate` exports).
//!
//! Each export takes `value[N]`, `std_dev[N]` and optional row-major `corr[N * N]`. It returns
//! `out_value[K]`, `out_std_dev[K]`, `out_note[K]` and optional row-major `out_grad[K * N]`.
//! The error detail comes last. Outputs are written only after the whole call succeeded.
use super::{
    Fault, RM_MATERIALSOPTICAL_INVALID_INPUT, RM_MATERIALSOPTICAL_NO_VALUE,
    RM_MATERIALSOPTICAL_NULL_POINTER, RM_MATERIALSOPTICAL_PANIC, RM_MATERIALSOPTICAL_UNKNOWN_ERROR,
    RmMaterialsopticalErrorDetail, RmMaterialsopticalMaterial, finish, material_value, positioned,
};
use optical::uncertain::{
    ComplexFields, DerivativeFields, Propagated, Unavailable, UncertainError,
};
use ricemath_materials_optical::{self as optical, Error};

/// Fault of a failed uncertain call for hosts that are not C (the WebAssembly module).
/// `first` is the position of the first measured input in the host argument list.
#[must_use]
pub fn host_fault(e: &UncertainError, names: &[&str], first: usize) -> Fault {
    uncertain_fault(e, names, first)
}

/// One output slot: a full propagated result, or an unavailable output.
type Slot<const N: usize> = Result<Propagated<f64, N>, Unavailable>;
type Call<const N: usize, const K: usize> = Result<[Slot<N>; K], UncertainError>;

fn input_position(names: &[&str], name: &str) -> usize {
    names.iter().position(|n| *n == name).unwrap_or(0)
}

/// Fault for a failed uncertain call; `first` is the C position of `value`.
fn uncertain_fault(e: &UncertainError, names: &[&str], first: usize) -> Fault {
    match *e {
        UncertainError::BadStdDev { .. } => Fault {
            code: positioned(RM_MATERIALSOPTICAL_INVALID_INPUT, Some(first + 1)),
            field: "std_dev",
            reason: "a standard deviation is negative, infinite or NaN",
        },
        UncertainError::BadCorrelation { reason } => Fault {
            code: positioned(RM_MATERIALSOPTICAL_INVALID_INPUT, Some(first + 2)),
            field: "corr",
            reason,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_MATERIALSOPTICAL_NO_VALUE,
            field: "",
            reason: u.reason,
        },
        UncertainError::Plain(Error::InvalidInput { name, reason }) => Fault {
            code: positioned(
                RM_MATERIALSOPTICAL_INVALID_INPUT,
                Some(if names.contains(&name) { first } else { 0 }),
            ),
            field: name,
            reason,
        },
        UncertainError::Plain(Error::NoValue { reason }) => Fault {
            code: RM_MATERIALSOPTICAL_NO_VALUE,
            field: "",
            reason,
        },
        _ => Fault {
            code: RM_MATERIALSOPTICAL_UNKNOWN_ERROR,
            field: "",
            reason: "unknown error",
        },
    }
}

/// The pointers of one call, in C order.
struct Pointers {
    value: *const f64,
    std_dev: *const f64,
    corr: *const f64,
    out_value: *mut f64,
    out_std_dev: *mut f64,
    out_note: *mut i32,
    out_grad: *mut f64,
    detail: *mut RmMaterialsopticalErrorDetail,
}

/// Shared body of every `_propagate` export; all outputs are computed before any is written.
///
/// # Safety
/// Nonnull pointers must be aligned and valid for `N` inputs, `N * N` correlation entries,
/// `K` outputs and `K * N` gradient entries; outputs and detail must not overlap inputs.
unsafe fn propagate<const N: usize, const K: usize>(
    lead: usize,
    lead_null: Option<&'static str>,
    names: [&'static str; N],
    p: &Pointers,
    eval: impl FnOnce([f64; N], [f64; N], Option<[[f64; N]; N]>) -> Call<N, K>,
) -> i32 {
    let first = lead;
    let checks = [
        ("value", p.value.is_null(), 0),
        ("std_dev", p.std_dev.is_null(), 1),
        ("out_value", p.out_value.is_null(), 3),
        ("out_std_dev", p.out_std_dev.is_null(), 4),
        ("out_note", p.out_note.is_null(), 5),
    ];
    let null = lead_null
        .map(|n| (n, 0))
        .or_else(|| checks.iter().find(|c| c.1).map(|c| (c.0, first + c.2)));
    if let Some((field, at)) = null {
        let fault = Fault {
            code: positioned(RM_MATERIALSOPTICAL_NULL_POINTER, Some(at)),
            field,
            reason: "the pointer is null",
        };
        // SAFETY: the caller guarantees detail storage when nonnull.
        return unsafe { finish(Err(fault), p.detail) };
    }
    // SAFETY: the pointer is nonnull; the caller guarantees `N` readable values.
    let value = unsafe { core::slice::from_raw_parts(p.value, N) };
    // SAFETY: the pointer is nonnull; the caller guarantees `N` readable values.
    let spread = unsafe { core::slice::from_raw_parts(p.std_dev, N) };
    let v: [f64; N] = core::array::from_fn(|i| value.get(i).copied().unwrap_or(f64::NAN));
    let u: [f64; N] = core::array::from_fn(|i| spread.get(i).copied().unwrap_or(f64::NAN));
    let r = (!p.corr.is_null()).then(|| {
        // SAFETY: a nonnull correlation has `N * N` readable row-major entries.
        let flat = unsafe { core::slice::from_raw_parts(p.corr, N * N) };
        core::array::from_fn(|i| {
            core::array::from_fn(|j| flat.get(i * N + j).copied().unwrap_or(f64::NAN))
        })
    });
    let call = || eval(v, u, r);
    #[cfg(feature = "std")]
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).map_err(|_| Fault {
        code: RM_MATERIALSOPTICAL_PANIC,
        field: "",
        reason: "the library had an internal error",
    });
    #[cfg(not(feature = "std"))]
    let result: Result<Call<N, K>, Fault> = Ok(call());
    let slots = match result {
        Ok(Ok(slots)) => slots,
        Ok(Err(e)) => {
            let fault = uncertain_fault(&e, &names, first);
            // SAFETY: the caller guarantees detail storage when nonnull.
            return unsafe { finish(Err(fault), p.detail) };
        }
        Err(fault) => {
            // SAFETY: the caller guarantees detail storage when nonnull.
            return unsafe { finish(Err(fault), p.detail) };
        }
    };
    // SAFETY: the caller guarantees the output counts documented above.
    unsafe { commit::<N, K>(&slots, &names, p) };
    // SAFETY: the caller guarantees detail storage when nonnull.
    unsafe { finish(Ok(()), p.detail) }
}

/// Write every slot of a successful call; nothing is written before this point.
///
/// # Safety
/// Required output pointers are nonnull and valid for `K` entries; a nonnull gradient is valid
/// for `K * N` entries.
unsafe fn commit<const N: usize, const K: usize>(
    slots: &[Slot<N>; K],
    names: &[&str; N],
    p: &Pointers,
) {
    let mut values = [0.0_f64; K];
    let mut spreads = [0.0_f64; K];
    let mut notes = [0_i32; K];
    let mut gradients = [[0.0_f64; N]; K];
    for (k, slot) in slots.iter().enumerate() {
        let (value, sd, note, grad) = match slot {
            Ok(s) => (
                s.output.value,
                s.output.std_dev,
                s.output
                    .warning
                    .map_or(0, |w| positioned(1, Some(input_position(names, w.input)))),
                s.gradient,
            ),
            Err(un) => (
                f64::NAN,
                f64::NAN,
                positioned(2, Some(input_position(names, un.reason))),
                [f64::NAN; N],
            ),
        };
        if let (Some(a), Some(b), Some(c), Some(d)) = (
            values.get_mut(k),
            spreads.get_mut(k),
            notes.get_mut(k),
            gradients.get_mut(k),
        ) {
            (*a, *b, *c, *d) = (value, sd, note, grad);
        }
    }
    // SAFETY: the pointer is nonnull; the caller guarantees `K` writable entries.
    unsafe { core::slice::from_raw_parts_mut(p.out_value, K) }.copy_from_slice(&values);
    // SAFETY: the pointer is nonnull; the caller guarantees `K` writable entries.
    unsafe { core::slice::from_raw_parts_mut(p.out_std_dev, K) }.copy_from_slice(&spreads);
    // SAFETY: the pointer is nonnull; the caller guarantees `K` writable entries.
    unsafe { core::slice::from_raw_parts_mut(p.out_note, K) }.copy_from_slice(&notes);
    if !p.out_grad.is_null() {
        // SAFETY: a nonnull gradient has `K * N` writable row-major entries.
        let out = unsafe { core::slice::from_raw_parts_mut(p.out_grad, K * N) };
        for (row, grad) in out.chunks_mut(N.max(1)).zip(gradients) {
            row.copy_from_slice(&grad);
        }
    }
}

fn one<const N: usize>(r: Result<Propagated<f64, N>, UncertainError>) -> Call<N, 1> {
    r.map(|p| [Ok(p)])
}
fn two<const N: usize>(r: Result<ComplexFields<Slot<N>>, UncertainError>) -> Call<N, 2> {
    r.map(|f| [f.re, f.im])
}
fn three<const N: usize>(r: Result<DerivativeFields<Slot<N>>, UncertainError>) -> Call<N, 3> {
    r.map(|f| [f.n, f.dn, f.d2n])
}

macro_rules! propagate_export {
    ($doc:literal, $f:ident, $n:literal, $k:literal, $names:expr, $call:path, $shape:ident) => {
        #[doc = $doc]
        /// # Safety
        /// Nonnull pointers must be aligned and valid for their stated counts; outputs and detail must be writable and disjoint from all inputs. A null detail, `corr` or `out_grad` is allowed.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(
            value: *const f64,
            std_dev: *const f64,
            corr: *const f64,
            out_value: *mut f64,
            out_std_dev: *mut f64,
            out_note: *mut i32,
            out_grad: *mut f64,
            detail: *mut RmMaterialsopticalErrorDetail,
        ) -> i32 {
            let p = Pointers {
                value,
                std_dev,
                corr,
                out_value,
                out_std_dev,
                out_note,
                out_grad,
                detail,
            };
            // SAFETY: the caller guarantees the pointer rules above; nulls are checked inside.
            unsafe { propagate::<$n, $k>(0, None, $names, &p, |v, u, r| $shape($call(v, u, r))) }
        }
    };
}

propagate_export!(
    "Propagated uncertainty of `absorption_coefficient(k, lambda)`.",
    rm_materials_optical_absorption_coefficient_propagate,
    2,
    1,
    ["k", "lambda"],
    optical::optical::absorption_coefficient_propagate,
    one
);
propagate_export!(
    "Propagated uncertainty of `extinction_coefficient(alpha, lambda)`.",
    rm_materials_optical_extinction_coefficient_propagate,
    2,
    1,
    ["alpha", "lambda"],
    optical::optical::extinction_coefficient_propagate,
    one
);
propagate_export!(
    "Propagated uncertainty of `photon_energy_ev(lambda_um)`.",
    rm_materials_optical_photon_energy_ev_propagate,
    1,
    1,
    ["lambda_um"],
    optical::optical::photon_energy_ev_propagate,
    one
);
propagate_export!(
    "Propagated uncertainty of `wavelength_um(energy_ev)`.",
    rm_materials_optical_wavelength_um_propagate,
    1,
    1,
    ["energy_ev"],
    optical::optical::wavelength_um_propagate,
    one
);
propagate_export!(
    "Propagated uncertainty of `wavenumber_per_cm(lambda_um)`.",
    rm_materials_optical_wavenumber_per_cm_propagate,
    1,
    1,
    ["lambda_um"],
    optical::optical::wavenumber_per_cm_propagate,
    one
);
propagate_export!(
    "Propagated uncertainty of `wavelength_from_wavenumber_um(wavenumber_per_cm)`.",
    rm_materials_optical_wavelength_from_wavenumber_um_propagate,
    1,
    1,
    ["wavenumber_per_cm"],
    optical::optical::wavelength_from_wavenumber_um_propagate,
    one
);
propagate_export!(
    "Propagated uncertainty of `frequency_thz(lambda_um)`.",
    rm_materials_optical_frequency_thz_propagate,
    1,
    1,
    ["lambda_um"],
    optical::optical::frequency_thz_propagate,
    one
);
propagate_export!(
    "Propagated uncertainty of `wavelength_from_frequency_um(frequency_thz)`.",
    rm_materials_optical_wavelength_from_frequency_um_propagate,
    1,
    1,
    ["frequency_thz"],
    optical::optical::wavelength_from_frequency_um_propagate,
    one
);
propagate_export!(
    "Propagated uncertainty of `permittivity_from_nk(n, k)`; outputs are re, im.",
    rm_materials_optical_permittivity_from_nk_propagate,
    2,
    2,
    ["n", "k"],
    optical::optical::permittivity_from_nk_propagate,
    two
);
propagate_export!(
    "Propagated uncertainty of `nk_from_permittivity(eps)`; inputs are eps.re and eps.im, outputs are n, k.",
    rm_materials_optical_nk_from_permittivity_propagate,
    2,
    2,
    ["eps_re", "eps_im"],
    optical::optical::nk_from_permittivity_propagate,
    two
);
propagate_export!(
    "Propagated uncertainty of `drude`; outputs `re` and `im`.",
    rm_materials_optical_drude_propagate,
    4,
    2,
    ["omega", "eps_inf", "omega_p", "gamma"],
    optical::oscillator::drude_propagate,
    two
);
propagate_export!(
    "Propagated uncertainty of `tauc_lorentz`; outputs `re` and `im`.",
    rm_materials_optical_tauc_lorentz_propagate,
    6,
    2,
    ["energy", "eps_inf", "a", "e0", "c", "eg"],
    optical::oscillator::tauc_lorentz_propagate,
    two
);
propagate_export!(
    "Propagated uncertainty of `conrady(lambda, a, b, c)`.",
    rm_materials_optical_conrady_propagate,
    4,
    1,
    ["lambda", "a", "b", "c"],
    optical::cauchy::conrady_propagate,
    one
);
propagate_export!(
    "Propagated uncertainty of `conrady_derivatives`; outputs `n`, `dn` and `d2n`.",
    rm_materials_optical_conrady_derivatives_propagate,
    4,
    3,
    ["lambda", "a", "b", "c"],
    optical::cauchy::conrady_derivatives_propagate,
    three
);
propagate_export!(
    "Propagated uncertainty of `group_index(lambda, n, dn_dlambda)`.",
    rm_materials_optical_group_index_propagate,
    3,
    1,
    ["lambda", "n", "dn_dlambda"],
    optical::derived::group_index_propagate,
    one
);
propagate_export!(
    "Propagated uncertainty of `group_velocity_dispersion(lambda, d2n_dlambda2)`.",
    rm_materials_optical_group_velocity_dispersion_propagate,
    2,
    1,
    ["lambda", "d2n_dlambda2"],
    optical::derived::group_velocity_dispersion_propagate,
    one
);
propagate_export!(
    "Propagated uncertainty of `dispersion_parameter(lambda, d2n_dlambda2)`.",
    rm_materials_optical_dispersion_parameter_propagate,
    2,
    1,
    ["lambda", "d2n_dlambda2"],
    optical::derived::dispersion_parameter_propagate,
    one
);
propagate_export!(
    "Propagated uncertainty of `abbe_number(n_d, n_f, n_c)`.",
    rm_materials_optical_abbe_number_propagate,
    3,
    1,
    ["n_d", "n_f", "n_c"],
    optical::derived::abbe_number_propagate,
    one
);

/// Propagated uncertainty of `refractive_index(material, lambda_um)`; the material comes first.
///
/// # Safety
/// Nonnull pointers must be aligned and valid for their stated counts, and the material record
/// with its borrowed storage must stay valid for the call. Outputs and detail must be writable
/// and disjoint from all inputs. A null detail, `corr` or `out_grad` is allowed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_materials_optical_refractive_index_propagate(
    material: *const RmMaterialsopticalMaterial,
    value: *const f64,
    std_dev: *const f64,
    corr: *const f64,
    out_value: *mut f64,
    out_std_dev: *mut f64,
    out_note: *mut i32,
    out_grad: *mut f64,
    detail: *mut RmMaterialsopticalErrorDetail,
) -> i32 {
    let p = Pointers {
        value,
        std_dev,
        corr,
        out_value,
        out_std_dev,
        out_note,
        out_grad,
        detail,
    };
    let lead = material.is_null().then_some("material");
    let record = if material.is_null() {
        Err(Error::NoValue {
            reason: "null material",
        })
    } else {
        // SAFETY: the pointer is nonnull; the caller guarantees the record and its borrowed storage.
        unsafe { material_value(material) }
    };
    // SAFETY: the caller guarantees the pointer rules above; nulls are checked inside.
    unsafe {
        propagate::<1, 1>(1, lead, ["lambda_um"], &p, |v, u, r| {
            let m = record?;
            one(optical::materials::refractive_index_propagate(&m, v, u, r))
        })
    }
}
