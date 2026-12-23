//! Measured calls at the C boundary: `rm_materials_optical_<name>_u` and `_f32_u`.
//!
//! Each export keeps the plain parameter order, takes every real input as a measured pair
//! (`value`, `std_dev`), and writes one measured output or one result struct with measured fields
//! (`value`, `std_dev`, `note`). The error detail comes last. Outputs are written only after the
//! whole call succeeded; a failed call leaves the output memory unchanged.
use super::{
    Fault, RM_MATERIALSOPTICAL_INVALID_INPUT, RM_MATERIALSOPTICAL_NO_VALUE,
    RM_MATERIALSOPTICAL_NULL_POINTER, RM_MATERIALSOPTICAL_PANIC, RM_MATERIALSOPTICAL_UNKNOWN_ERROR,
    RmMaterialsopticalErrorDetail, RmMaterialsopticalMaterial, fault_of, finish, material_value,
    positioned,
};
use optical::Float;
use optical::uncertain::{
    ComplexFields, DerivativeFields, Field, Measured, Uncertain, UncertainError, Warning,
};
use ricemath_materials_optical::{self as optical};

/// Measured input: a value and its standard deviation.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmMeasuredOf<T> {
    /// Nominal value.
    pub value: T,
    /// Standard deviation: finite and not negative.
    pub std_dev: T,
}
/// Measured output: value, standard deviation and note.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmMeasuredOutOf<T> {
    /// Nominal value, with the bits of the plain call.
    pub value: T,
    /// Propagated standard deviation.
    pub std_dev: T,
    /// 0, or kind + 256 * (zero-based input position + 1).
    pub note: i32,
}
/// Result of a complex-valued measured call.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmMeasuredComplexOutOf<T> {
    /// Real part.
    pub re: RmMeasuredOutOf<T>,
    /// Imaginary part.
    pub im: RmMeasuredOutOf<T>,
}
/// Result of `conrady_derivatives`: index and wavelength derivatives.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmMeasuredDerivativesOutOf<T> {
    /// Index.
    pub n: RmMeasuredOutOf<T>,
    /// First wavelength derivative.
    pub dn: RmMeasuredOutOf<T>,
    /// Second wavelength derivative.
    pub d2n: RmMeasuredOutOf<T>,
}
/// Measured input, double precision.
pub type RmMeasured = RmMeasuredOf<f64>;
/// Measured input, single precision.
pub type RmMeasured_f32 = RmMeasuredOf<f32>;
/// Measured output, double precision.
pub type RmMeasuredOut = RmMeasuredOutOf<f64>;
/// Measured output, single precision.
pub type RmMeasuredOut_f32 = RmMeasuredOutOf<f32>;
/// Complex measured output, double precision.
pub type RmMeasuredComplexOut = RmMeasuredComplexOutOf<f64>;
/// Complex measured output, single precision.
pub type RmMeasuredComplexOut_f32 = RmMeasuredComplexOutOf<f32>;
/// Derivative measured output, double precision.
pub type RmMeasuredDerivativesOut = RmMeasuredDerivativesOutOf<f64>;
/// Derivative measured output, single precision.
pub type RmMeasuredDerivativesOut_f32 = RmMeasuredDerivativesOutOf<f32>;

fn position(names: &[&str], name: &str) -> usize {
    names.iter().position(|n| *n == name).unwrap_or(0)
}
fn note_of(names: &[&str], warning: Option<Warning>) -> i32 {
    warning.map_or(0, |w| positioned(1, Some(position(names, w.input))))
}
fn plain_out<T: Float>(names: &[&str], u: Uncertain<T>) -> RmMeasuredOutOf<T> {
    RmMeasuredOutOf {
        value: u.value,
        std_dev: u.std_dev,
        note: note_of(names, u.warning),
    }
}
fn field_out<T: Float>(names: &[&str], f: Field<T>) -> RmMeasuredOutOf<T> {
    match f {
        Ok(u) => plain_out(names, u),
        Err(un) => RmMeasuredOutOf {
            value: T::from_f64(f64::NAN),
            std_dev: T::from_f64(f64::NAN),
            note: positioned(2, Some(position(names, un.reason))),
        },
    }
}
type Call<R> = Result<R, UncertainError>;
fn one<T: Float>(names: &[&str], r: Call<Uncertain<T>>) -> Call<RmMeasuredOutOf<T>> {
    r.map(|u| plain_out(names, u))
}
fn two<T: Float>(
    names: &[&str],
    r: Call<ComplexFields<Field<T>>>,
) -> Call<RmMeasuredComplexOutOf<T>> {
    r.map(|f| RmMeasuredComplexOutOf {
        re: field_out(names, f.re),
        im: field_out(names, f.im),
    })
}
fn three<T: Float>(
    names: &[&str],
    r: Call<DerivativeFields<Field<T>>>,
) -> Call<RmMeasuredDerivativesOutOf<T>> {
    r.map(|f| RmMeasuredDerivativesOutOf {
        n: field_out(names, f.n),
        dn: field_out(names, f.dn),
        d2n: field_out(names, f.d2n),
    })
}

fn fault_for(e: &UncertainError, lead: usize, names: &[&'static str]) -> Fault {
    match *e {
        UncertainError::Plain(ref plain) => {
            let mut params: [&[&str]; 9] = [&[]; 9];
            for (slot, name) in params.iter_mut().skip(lead).zip(names.iter()) {
                *slot = core::slice::from_ref(name);
            }
            if lead == 1 {
                params[0] = &["material"];
            }
            fault_of(plain, &params[..lead + names.len()])
        }
        UncertainError::Unavailable(u) => Fault {
            code: RM_MATERIALSOPTICAL_NO_VALUE,
            field: "",
            reason: u.reason,
        },
        UncertainError::BadStdDev { .. } | UncertainError::BadCorrelation { .. } => Fault {
            code: positioned(RM_MATERIALSOPTICAL_INVALID_INPUT, None),
            field: "std_dev",
            reason: "a standard deviation is negative, infinite or NaN",
        },
        _ => Fault {
            code: RM_MATERIALSOPTICAL_UNKNOWN_ERROR,
            field: "",
            reason: "unknown error",
        },
    }
}

/// Shared body of every measured export.
///
/// # Safety
/// `out` is null or writable and aligned; `detail` is null or writable and aligned; both are
/// disjoint from each other.
unsafe fn run<T: Float, const N: usize, R>(
    lead: usize,
    lead_null: bool,
    names: [&'static str; N],
    inputs: [RmMeasuredOf<T>; N],
    out: *mut R,
    detail: *mut RmMaterialsopticalErrorDetail,
    eval: impl FnOnce([Measured<T>; N]) -> Call<R>,
) -> i32 {
    let null = if lead_null {
        Some(("material", 0))
    } else if out.is_null() {
        Some(("out", lead + N))
    } else {
        None
    };
    if let Some((field, at)) = null {
        let fault = Fault {
            code: positioned(RM_MATERIALSOPTICAL_NULL_POINTER, Some(at)),
            field,
            reason: "the pointer is null",
        };
        // SAFETY: the caller guarantees detail storage when nonnull.
        return unsafe { finish(Err(fault), detail) };
    }
    let mut measured = [Measured::exact(T::from_f64(0.0)); N];
    for (i, (slot, m)) in measured.iter_mut().zip(inputs).enumerate() {
        match Measured::new(m.value, m.std_dev) {
            Ok(v) => *slot = v,
            Err(_) => {
                let fault = Fault {
                    code: positioned(RM_MATERIALSOPTICAL_INVALID_INPUT, Some(lead + i)),
                    field: "std_dev",
                    reason: "a standard deviation is negative, infinite or NaN",
                };
                // SAFETY: the caller guarantees detail storage when nonnull.
                return unsafe { finish(Err(fault), detail) };
            }
        }
    }
    let call = || eval(measured);
    #[cfg(feature = "std")]
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).map_err(|_| Fault {
        code: RM_MATERIALSOPTICAL_PANIC,
        field: "",
        reason: "the library had an internal error",
    });
    #[cfg(not(feature = "std"))]
    let result: Result<Call<R>, Fault> = Ok(call());
    match result {
        Ok(Ok(r)) => {
            // SAFETY: `out` is nonnull; the caller guarantees writable aligned storage.
            unsafe { out.write(r) };
            // SAFETY: the caller guarantees detail storage when nonnull.
            unsafe { finish(Ok(()), detail) }
        }
        Ok(Err(e)) => {
            let fault = fault_for(&e, lead, &names);
            // SAFETY: the caller guarantees detail storage when nonnull.
            unsafe { finish(Err(fault), detail) }
        }
        Err(fault) => {
            // SAFETY: the caller guarantees detail storage when nonnull.
            unsafe { finish(Err(fault), detail) }
        }
    }
}

macro_rules! out_ty {
    (one, $t:ty) => { RmMeasuredOutOf<$t> };
    (two, $t:ty) => { RmMeasuredComplexOutOf<$t> };
    (three, $t:ty) => { RmMeasuredDerivativesOutOf<$t> };
}
macro_rules! measured_one {
    ($doc:literal, $f:ident, $t:ty, [$($p:ident),+], $call:path, $shape:ident) => {
        #[doc = $doc]
        /// # Safety
        /// `out` must be writable and aligned; `detail` may be null, else writable; both disjoint.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(
            $($p: RmMeasuredOf<$t>),+,
            out: *mut out_ty!($shape, $t),
            detail: *mut RmMaterialsopticalErrorDetail,
        ) -> i32 {
            const NAMES: &[&str] = &[$(stringify!($p)),+];
            // SAFETY: the pointer rules above are the caller's; nulls are checked inside.
            unsafe {
                run(0, false, [$(stringify!($p)),+], [$($p),+], out, detail, |[$($p),+]| {
                    $shape(NAMES, $call($($p),+))
                })
            }
        }
    };
}
macro_rules! measured_pair {
    ($doc:literal, $f:ident, $f32:ident, [$($p:ident),+], $call:path, $shape:ident) => {
        measured_one!($doc, $f, f64, [$($p),+], $call, $shape);
        measured_one!($doc, $f32, f32, [$($p),+], $call, $shape);
    };
}

measured_pair!("Measured `absorption_coefficient(k, lambda)`.",
    rm_materials_optical_absorption_coefficient_u, rm_materials_optical_absorption_coefficient_f32_u,
    [k, lambda], optical::optical::absorption_coefficient_u, one);
measured_pair!("Measured `extinction_coefficient(alpha, lambda)`.",
    rm_materials_optical_extinction_coefficient_u, rm_materials_optical_extinction_coefficient_f32_u,
    [alpha, lambda], optical::optical::extinction_coefficient_u, one);
measured_pair!("Measured `photon_energy_ev(lambda_um)`.",
    rm_materials_optical_photon_energy_ev_u, rm_materials_optical_photon_energy_ev_f32_u,
    [lambda_um], optical::optical::photon_energy_ev_u, one);
measured_pair!("Measured `wavelength_um(energy_ev)`.",
    rm_materials_optical_wavelength_um_u, rm_materials_optical_wavelength_um_f32_u,
    [energy_ev], optical::optical::wavelength_um_u, one);
measured_pair!("Measured `wavenumber_per_cm(lambda_um)`.",
    rm_materials_optical_wavenumber_per_cm_u, rm_materials_optical_wavenumber_per_cm_f32_u,
    [lambda_um], optical::optical::wavenumber_per_cm_u, one);
measured_pair!("Measured `wavelength_from_wavenumber_um(wavenumber_per_cm)`.",
    rm_materials_optical_wavelength_from_wavenumber_um_u, rm_materials_optical_wavelength_from_wavenumber_um_f32_u,
    [wavenumber_per_cm], optical::optical::wavelength_from_wavenumber_um_u, one);
measured_pair!("Measured `frequency_thz(lambda_um)`.",
    rm_materials_optical_frequency_thz_u, rm_materials_optical_frequency_thz_f32_u,
    [lambda_um], optical::optical::frequency_thz_u, one);
measured_pair!("Measured `wavelength_from_frequency_um(frequency_thz)`.",
    rm_materials_optical_wavelength_from_frequency_um_u, rm_materials_optical_wavelength_from_frequency_um_f32_u,
    [frequency_thz], optical::optical::wavelength_from_frequency_um_u, one);
measured_pair!("Measured `permittivity_from_nk(n, k)`.",
    rm_materials_optical_permittivity_from_nk_u, rm_materials_optical_permittivity_from_nk_f32_u,
    [n, k], optical::optical::permittivity_from_nk_u, two);
measured_pair!("Measured `drude(omega, eps_inf, omega_p, gamma)`.",
    rm_materials_optical_drude_u, rm_materials_optical_drude_f32_u,
    [omega, eps_inf, omega_p, gamma], optical::oscillator::drude_u, two);
measured_pair!("Measured `tauc_lorentz(energy, eps_inf, a, e0, c, eg)`.",
    rm_materials_optical_tauc_lorentz_u, rm_materials_optical_tauc_lorentz_f32_u,
    [energy, eps_inf, a, e0, c, eg], optical::oscillator::tauc_lorentz_u, two);
measured_pair!("Measured `conrady(lambda, a, b, c)`.",
    rm_materials_optical_conrady_u, rm_materials_optical_conrady_f32_u,
    [lambda, a, b, c], optical::cauchy::conrady_u, one);
measured_pair!("Measured `conrady_derivatives(lambda, a, b, c)`; fields n, dn, d2n.",
    rm_materials_optical_conrady_derivatives_u, rm_materials_optical_conrady_derivatives_f32_u,
    [lambda, a, b, c], optical::cauchy::conrady_derivatives_u, three);
measured_pair!("Measured `group_index(lambda, n, dn_dlambda)`.",
    rm_materials_optical_group_index_u, rm_materials_optical_group_index_f32_u,
    [lambda, n, dn_dlambda], optical::derived::group_index_u, one);
measured_pair!("Measured `group_velocity_dispersion(lambda, d2n_dlambda2)`.",
    rm_materials_optical_group_velocity_dispersion_u, rm_materials_optical_group_velocity_dispersion_f32_u,
    [lambda, d2n_dlambda2], optical::derived::group_velocity_dispersion_u, one);
measured_pair!("Measured `dispersion_parameter(lambda, d2n_dlambda2)`.",
    rm_materials_optical_dispersion_parameter_u, rm_materials_optical_dispersion_parameter_f32_u,
    [lambda, d2n_dlambda2], optical::derived::dispersion_parameter_u, one);
measured_pair!("Measured `abbe_number(n_d, n_f, n_c)`.",
    rm_materials_optical_abbe_number_u, rm_materials_optical_abbe_number_f32_u,
    [n_d, n_f, n_c], optical::derived::abbe_number_u, one);

macro_rules! measured_material {
    ($f:ident, $t:ty) => {
        /// Measured `refractive_index(material, lambda_um)`; the material comes first.
        ///
        /// # Safety
        /// `material` must be readable with its borrowed storage valid for the call; `out` must be
        /// writable and aligned; `detail` may be null, else writable; all disjoint.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(
            material: *const RmMaterialsopticalMaterial,
            lambda_um: RmMeasuredOf<$t>,
            out: *mut RmMeasuredOutOf<$t>,
            detail: *mut RmMaterialsopticalErrorDetail,
        ) -> i32 {
            const NAMES: &[&str] = &["lambda_um"];
            let record = if material.is_null() {
                None
            } else {
                // SAFETY: the pointer is nonnull; the caller guarantees the record and its storage.
                Some(unsafe { material_value(material) })
            };
            // SAFETY: the pointer rules above are the caller's; nulls are checked inside.
            unsafe {
                run(1, record.is_none(), ["lambda_um"], [lambda_um], out, detail, |[l]| {
                    let m = record
                        .ok_or(UncertainError::Plain(optical::Error::NoValue {
                            reason: "null material",
                        }))?
                        .map_err(UncertainError::Plain)?;
                    one(NAMES, optical::materials::refractive_index_u(&m, l))
                })
            }
        }
    };
}
measured_material!(rm_materials_optical_refractive_index_u, f64);
measured_material!(rm_materials_optical_refractive_index_f32_u, f32);
