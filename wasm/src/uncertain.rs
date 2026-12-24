//! Measured calls of the WebAssembly module: values and standard deviations in, values,
//! standard deviations, notes and full gradients out. The inputs are independent
//! (identity correlation). The module has no formula of its own.
use super::{Fault, uint};
use ricemath_materials_optical::uncertain::{
    ComplexFields, DerivativeFields, Propagated, Unavailable, UncertainError,
};
use ricemath_materials_optical::{self as optical, Error, Float};
use ricemath_materials_optical_capi::propagate::host_fault;

type Slot<T, const N: usize> = Result<Propagated<T, N>, Unavailable>;
type Call<T, const N: usize, const K: usize> = Result<[Slot<T, N>; K], UncertainError>;

fn position(names: &[&str], name: &str) -> usize {
    names.iter().position(|n| *n == name).unwrap_or(0)
}

fn note_value(kind: usize, at: usize) -> f64 {
    f64::from(u32::try_from(kind + 256 * (at + 1)).unwrap_or(0))
}

/// Append `[value, std_dev, note, gradient...]` for each output; fail when none remains.
fn emit<T: Float, const N: usize, const K: usize>(
    names: [&'static str; N],
    r: Call<T, N, K>,
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let slots = r.map_err(|e| Fault::Core(host_fault(&e, &names, 0)))?;
    if slots.iter().all(Result::is_err) {
        if let Some(Err(first)) = slots.first() {
            let e = UncertainError::Unavailable(*first);
            return Err(Fault::Core(host_fault(&e, &names, 0)));
        }
    }
    for slot in &slots {
        match slot {
            Ok(p) => {
                let note = p
                    .output
                    .warning
                    .map_or(0.0, |w| note_value(1, position(&names, w.input)));
                out.push(p.output.value.to_f64());
                out.push(p.output.std_dev.to_f64());
                out.push(note);
                out.extend(p.gradient.iter().map(|g| g.to_f64()));
            }
            Err(un) => {
                out.extend([
                    f64::NAN,
                    f64::NAN,
                    note_value(2, position(&names, un.reason)),
                ]);
                out.extend(core::iter::repeat_n(f64::NAN, N));
            }
        }
    }
    Ok(())
}

fn one<T: Float, const N: usize>(r: Result<Propagated<T, N>, UncertainError>) -> Call<T, N, 1> {
    r.map(|p| [Ok(p)])
}
fn two<T: Float, const N: usize>(
    r: Result<ComplexFields<Slot<T, N>>, UncertainError>,
) -> Call<T, N, 2> {
    r.map(|f| [f.re, f.im])
}
fn three<T: Float, const N: usize>(
    r: Result<DerivativeFields<Slot<T, N>>, UncertainError>,
) -> Call<T, N, 3> {
    r.map(|f| [f.n, f.dn, f.d2n])
}

/// Split `args` into `N` values and `N` standard deviations.
fn split<T: Float, const N: usize>(args: &[f64]) -> Result<([T; N], [T; N]), Fault> {
    if args.len() != 2 * N {
        return Err(Fault::BadCall("wrong number of arguments"));
    }
    let (v, u) = args.split_at(N);
    let at = |s: &[f64], i: usize| T::from_f64(s.get(i).copied().unwrap_or(f64::NAN));
    Ok((
        core::array::from_fn(|i| at(v, i)),
        core::array::from_fn(|i| at(u, i)),
    ))
}

macro_rules! run {
    ($args:expr, $out:expr, $names:expr, $shape:ident, $call:path) => {{
        let (v, u) = split($args)?;
        emit($names, $shape($call(v, u, None)), $out)
    }};
}

/// Call a measured function by number. `args` holds the `N` nominal values, then the `N`
/// standard deviations. The results are appended to `out`.
///
/// # Errors
/// `Fault::BadCall` for a wrong count or a function without a measured call; `Fault::Core`
/// for a core error, a bad standard deviation, or no remaining output.
pub fn call_u<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        2 => run!(
            args,
            out,
            ["lambda", "a", "b", "c"],
            one,
            optical::cauchy::conrady_propagate::<T>
        ),
        5 => run!(
            args,
            out,
            ["lambda", "a", "b", "c"],
            three,
            optical::cauchy::conrady_derivatives_propagate::<T>
        ),
        7 => run!(
            args,
            out,
            ["lambda", "n", "dn_dlambda"],
            one,
            optical::derived::group_index_propagate::<T>
        ),
        8 => run!(
            args,
            out,
            ["lambda", "d2n_dlambda2"],
            one,
            optical::derived::group_velocity_dispersion_propagate::<T>
        ),
        9 => run!(
            args,
            out,
            ["lambda", "d2n_dlambda2"],
            one,
            optical::derived::dispersion_parameter_propagate::<T>
        ),
        10 => run!(
            args,
            out,
            ["n_d", "n_f", "n_c"],
            one,
            optical::derived::abbe_number_propagate::<T>
        ),
        20..=43 => call_optical::<T>(function, args, out),
        _ => Err(Fault::BadCall("the function has no measured call")),
    }
}

fn call_optical<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        20 => run!(
            args,
            out,
            ["n", "k"],
            two,
            optical::optical::permittivity_from_nk_propagate::<T>
        ),
        21 => run!(
            args,
            out,
            ["k", "lambda"],
            one,
            optical::optical::absorption_coefficient_propagate::<T>
        ),
        22..=28 => call_conversion::<T>(function, args, out),
        29 => run!(
            args,
            out,
            ["omega", "eps_inf", "omega_p", "gamma"],
            two,
            optical::oscillator::drude_propagate::<T>
        ),
        30 => run!(
            args,
            out,
            ["energy", "eps_inf", "a", "e0", "c", "eg"],
            two,
            optical::oscillator::tauc_lorentz_propagate::<T>
        ),
        43 => material_call::<T>(args, out),
        _ => Err(Fault::BadCall("the function has no measured call")),
    }
}

fn call_conversion<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        22 => run!(
            args,
            out,
            ["lambda_um"],
            one,
            optical::optical::photon_energy_ev_propagate::<T>
        ),
        23 => run!(
            args,
            out,
            ["energy_ev"],
            one,
            optical::optical::wavelength_um_propagate::<T>
        ),
        24 => run!(
            args,
            out,
            ["alpha", "lambda"],
            one,
            optical::optical::extinction_coefficient_propagate::<T>
        ),
        25 => run!(
            args,
            out,
            ["lambda_um"],
            one,
            optical::optical::wavenumber_per_cm_propagate::<T>
        ),
        26 => run!(
            args,
            out,
            ["wavenumber_per_cm"],
            one,
            optical::optical::wavelength_from_wavenumber_um_propagate::<T>
        ),
        27 => run!(
            args,
            out,
            ["lambda_um"],
            one,
            optical::optical::frequency_thz_propagate::<T>
        ),
        28 => run!(
            args,
            out,
            ["frequency_thz"],
            one,
            optical::optical::wavelength_from_frequency_um_propagate::<T>
        ),
        _ => Err(Fault::BadCall("the function has no measured call")),
    }
}

/// `refractive_index`: the material index first (exact), then lambda and its standard deviation.
fn material_call<T: Float>(args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let [index, lambda, sd] =
        <[f64; 3]>::try_from(args).map_err(|_| Fault::BadCall("wrong number of arguments"))?;
    let found = uint(index)
        .and_then(|n| usize::try_from(n).ok())
        .and_then(optical::material);
    let unknown = UncertainError::Plain(Error::InvalidInput {
        name: "material",
        reason: "unknown material index",
    });
    let m = found.ok_or_else(|| Fault::Core(host_fault(&unknown, &["material"], 0)))?;
    let r = optical::materials::refractive_index_propagate(
        m,
        [T::from_f64(lambda)],
        [T::from_f64(sd)],
        None,
    );
    emit(["lambda_um"], one(r), out)
}
