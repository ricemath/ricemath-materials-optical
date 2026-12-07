// Fresh boundary cases for D2.4, D2.7, D2.16 and D2.24. Included by tests/sverif.rs.
// Reference values come from exact powers of two and integer arithmetic, not from fixtures.

// D2.4: cauchy with fractional, zero and negative exponents. Every power is exact at lambda = 4.
fn exponent_cases<T: Float>() {
    use ricemath_materials_optical::cauchy;
    let t = T::from_f64;
    // (coefficient, exponent, exact lambda^exponent at lambda = 4)
    let cases = [(0.25, 0.5, 2.0), (0.125, 0.0, 1.0), (2.0, -0.5, 0.5), (0.5, 1.5, 8.0)];
    let terms: Vec<[T; 2]> = cases.iter().map(|c| [t(c.0), t(c.1)]).collect();
    let expected: f64 = 1.5 + cases.iter().map(|c| c.0 * c.2).sum::<f64>();
    let n = cauchy(t(4.0), t(1.5), &terms).unwrap().to_f64();
    assert!((n - expected).abs() <= 4.0 * T::EPSILON.to_f64() * expected, "{n} {expected}");
    // A zero exponent adds its coefficient at any wavelength; a zero coefficient adds nothing.
    let flat = cauchy(t(3.0), t(1.0), &[[t(0.5), t(0.0)], [t(0.0), t(-0.75)]]).unwrap();
    assert!((flat.to_f64() - 1.5).abs() <= 4.0 * T::EPSILON.to_f64());
}

#[test]
fn given_fractional_and_zero_exponents_when_cauchy_then_matches_exact_powers() {
    exponent_cases::<f64>();
    exponent_cases::<f32>();
}

// D2.7: a zero coefficient adds nothing, even where its denominator vanishes.
fn zero_coefficient_at_pole<T: Float>() {
    use ricemath_materials_optical::formula4;
    let t = T::from_f64;
    // lambda = 2 and C4^C5 = 2^2 = 4 = lambda^2: the first rational term is at its pole.
    let mut c = [t(0.0); 17];
    c[0] = t(2.25);
    c[2] = t(1.0);
    c[3] = t(2.0);
    c[4] = t(2.0);
    let n = formula4(t(2.0), &c).unwrap().to_f64();
    assert!((n - 1.5).abs() <= 4.0 * T::EPSILON.to_f64(), "{n}");
    // A second pole term with a zero coefficient is skipped as well.
    c[7] = t(2.0);
    c[8] = t(2.0);
    assert!(formula4(t(2.0), &c).is_ok());
    // The same term with a coefficient that is not zero has no value.
    c[1] = t(0.5);
    assert!(matches!(formula4(t(2.0), &c), Err(Error::NoValue { .. })));
}

#[test]
fn given_zero_coefficient_at_pole_when_formula4_then_term_is_skipped() {
    zero_coefficient_at_pole::<f64>();
    zero_coefficient_at_pole::<f32>();
}

// D2.16: evaluate equals the direct function of the formula number, trailing zeros padded.
fn dispatch_all_nine<T: Float>() {
    use ricemath_materials_optical as o;
    let t = T::from_f64;
    let v = |list: &[f64]| list.iter().map(|&x| t(x)).collect::<Vec<T>>();
    let pairs = |c: &[T]| -> Vec<[T; 2]> {
        c[1..]
            .chunks(2)
            .filter(|p| p.len() == 2 && p[0].to_f64() != 0.0)
            .map(|p| [p[0], p[1]])
            .collect()
    };
    let lam = t(1.25);
    let same = |direct: Result<T, Error>, formula: u8, c: &[T]| {
        let got = o::evaluate(formula, c, lam).unwrap().to_f64().to_bits();
        assert_eq!(got, direct.unwrap().to_f64().to_bits(), "formula {formula}");
        let mut padded = c.to_vec();
        padded.resize(17, t(0.0));
        assert_eq!(o::evaluate(formula, &padded, lam).unwrap().to_f64().to_bits(), got);
    };
    let c1 = v(&[0.5, 1.25, 0.75, 0.0, 9.0, 0.5, 0.25]);
    same(o::sellmeier(lam, c1[0], &pairs(&c1)), 1, &c1);
    let c2 = v(&[0.25, 1.0, 0.5, 0.125, 0.75]);
    same(o::sellmeier2(lam, c2[0], &pairs(&c2)), 2, &c2);
    let c3 = v(&[2.0, 0.5, 2.0, 0.25, -2.0]);
    same(o::polynomial(lam, c3[0], &pairs(&c3)), 3, &c3);
    let c4 = v(&[2.25, 0.5, 1.0, 0.5, 2.0, 0.125, 2.0, 0.25, 1.0, 0.25, 2.0]);
    let mut a4 = [t(0.0); 17];
    a4[..c4.len()].copy_from_slice(&c4);
    same(o::formula4(lam, &a4), 4, &c4);
    let c5 = v(&[1.5, 0.01, -2.0, 0.001, -4.0]);
    same(o::cauchy(lam, c5[0], &pairs(&c5)), 5, &c5);
    let c6 = v(&[0.0003, 0.002, 70.0]);
    same(o::gas(lam, c6[0], &pairs(&c6)), 6, &c6);
    let c7 = v(&[1.5, 0.01, 0.001, 0.0001, 0.000_01, 0.000_001]);
    same(o::herzberger(lam, &core::array::from_fn(|i| c7[i])), 7, &c7);
    let c8 = v(&[0.125, 0.0625, 0.5, 0.25]);
    same(o::retro(lam, &core::array::from_fn(|i| c8[i])), 8, &c8);
    let c9 = v(&[2.25, 0.1, 0.2, 0.3, 0.4, 1.0]);
    same(o::exotic(lam, &core::array::from_fn(|i| c9[i])), 9, &c9);
    for bad in [0_u8, 10] {
        assert!(matches!(o::evaluate(bad, &c1, lam),
            Err(Error::InvalidInput { name: "formula", .. })));
    }
    assert!(matches!(o::evaluate(1, &[t(0.0); 18], lam),
        Err(Error::InvalidInput { name: "coefficients", .. })));
}

#[test]
fn given_all_nine_formula_numbers_when_dispatched_then_each_matches_direct_function() {
    dispatch_all_nine::<f64>();
    dispatch_all_nine::<f32>();
}

// D2.24: stable formula 1 against the plain form. With resonance c = 1 and lambda = 1 + 2^-k:
// lambda^2 / (lambda^2 - 1) = (2^k + 1)^2 / (2^(k+1) + 1), exact in integers.
fn exact_q(k: u32) -> f64 {
    let n = (1_u64 << k) + 1;
    let (num, den) = (n * n, (1_u64 << (k + 1)) + 1);
    let whole = f64::from(u32::try_from(num / den).unwrap());
    let part = f64::from(u32::try_from(num % den).unwrap());
    whole + part / f64::from(u32::try_from(den).unwrap())
}

#[test]
fn given_offsets_near_resonance_when_stable_and_plain_compared_then_stable_is_not_worse() {
    use ricemath_materials_optical::sellmeier;
    let mut record = String::new();
    for k in [30_u32, 20, 10] {
        let lambda = 1.0 + 0.5_f64.powi(k.try_into().unwrap());
        let reference = (1.0 + 1.25 * exact_q(k)).sqrt();
        let stable = sellmeier(lambda, 0.0, &[[1.25, 1.0]]).unwrap();
        let plain = (1.0 + 1.25 * (lambda * lambda) / (lambda * lambda - 1.0)).sqrt();
        let e_stable = (stable - reference).abs() / reference;
        let e_plain = (plain - reference).abs() / reference;
        writeln!(record, "2^-{k}: stable {e_stable:e} plain {e_plain:e}").unwrap();
        assert!(e_stable <= 8.0 * f64::EPSILON, "{record}");
        assert!(e_stable <= e_plain + 2.0 * f64::EPSILON, "{record}");
    }
    assert_eq!(record.lines().count(), 3);
    std::eprintln!("{record}");
}

// D3: seeds are the valid fresh rows (error "-") of fresh_points.tsv for one precision.
fn d3_seeds<T: Float>() -> Vec<(String, String, Vec<T>)> {
    let precision = if T::MANTISSA_DIGITS == 24 { "f32" } else { "f64" };
    include_str!("generated/fresh_points.tsv")
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|f| f.len() > 3 && f[0] == precision && f[3] == "-" && f[1] != "evaluate")
        .map(|f| {
            let args = numbers(f[2]).into_iter().map(T::from_f64).collect();
            (f[1].to_string(), f[2].to_string(), args)
        })
        .collect()
}

// D3.1: the argument name of each slot in signature order; None for a slot that is not a float.
fn d3_slot_name(function: &str, slot: usize) -> Option<&'static str> {
    let base = function.trim_end_matches("_derivatives");
    let (scalars, rest): (&[&'static str], &'static str) = match base {
        "cauchy" | "polynomial" | "gas" | "sellmeier" | "sellmeier2" => (&["lambda", "a"], "terms"),
        "conrady" => (&["lambda", "a", "b", "c"], ""),
        "herzberger" | "formula4" | "retro" | "exotic" => (&["lambda"], "c"),
        "absorption_coefficient" => (&["k", "lambda"], ""),
        "photon_energy_ev" | "wavenumber_per_cm" | "frequency_thz" => (&["lambda_um"], ""),
        "wavelength_um" => (&["energy_ev"], ""),
        "extinction_coefficient" => (&["alpha", "lambda"], ""),
        "wavelength_from_wavenumber_um" => (&["wavenumber_per_cm"], ""),
        "wavelength_from_frequency_um" => (&["frequency_thz"], ""),
        "group_index" => (&["lambda", "n", "dn_dlambda"], ""),
        "group_velocity_dispersion" | "dispersion_parameter" => (&["lambda", "d2n_dlambda2"], ""),
        "abbe_number" => (&["n_d", "n_f", "n_c"], ""),
        "kk_eps1" => (&["energy", "eps_inf"], "table"),
        "interpolate_nk" => (&["lambda"], "table"),
        "drude" => (&["omega", "eps_inf", "omega_p", "gamma"], ""),
        "lorentz" => (&["omega", "eps_inf"], "oscillators"),
        "drude_lorentz" | "brendel_bormann" => {
            (&["omega", "omega_p", "f0", "gamma0"], "oscillators")
        }
        "nk_from_permittivity" => (&["eps", "eps"], ""),
        "permittivity_from_nk" => (&["n", "k"], ""),
        "tauc_lorentz" => (&["energy", "eps_inf", "a", "e0", "c", "eg"], ""),
        "refractive_index" => (&["", "lambda_um"], ""),
        _ => panic!("no slot names for {function}"),
    };
    let name = scalars.get(slot).copied().unwrap_or(rest);
    (!name.is_empty()).then_some(name)
}

fn d3_invalid_name<T>(result: &Result<T, Error>) -> Option<&'static str> {
    match result {
        Err(Error::InvalidInput { name, .. }) => Some(*name),
        _ => None,
    }
}

fn d3_first_bad_argument<T: Float>() -> usize {
    let mut bad_values = vec![
        T::from_f64(f64::NAN),
        T::from_f64(f64::INFINITY),
        T::from_f64(f64::NEG_INFINITY),
    ];
    if T::MANTISSA_DIGITS == 24 {
        // D3.7: an f64 argument that is not finite in f32 becomes an invalid f32 argument.
        bad_values.extend([T::from_f64(1e39), T::from_f64(-1e39)]);
    }
    let mut checked = 0;
    for (function, text, args) in d3_seeds::<T>() {
        assert!(fresh_call(&function, &args, &text).is_ok(), "{function} seed {text}");
        for slot in 0..args.len() {
            let Some(expected) = d3_slot_name(&function, slot) else {
                continue;
            };
            for &bad in &bad_values {
                // Every later float slot is bad as well: the first bad slot must be named.
                let mut a = args.clone();
                for (later, value) in a.iter_mut().enumerate().skip(slot) {
                    if d3_slot_name(&function, later).is_some() {
                        *value = bad;
                    }
                }
                let got = d3_invalid_name(&fresh_call(&function, &a, &text));
                assert_eq!(got, Some(expected), "{function} slot {slot} {bad:?} {text}");
                checked += 1;
            }
        }
    }
    checked
}

#[test]
fn given_each_float_argument_when_nonfinite_then_first_bad_argument_is_named() {
    let mut names: Vec<_> = d3_seeds::<f64>().into_iter().map(|s| s.0).collect();
    names.dedup();
    assert!(names.len() >= 31, "{names:?}");
    assert!(d3_first_bad_argument::<f64>() > 300);
    assert!(d3_first_bad_argument::<f32>() > 300);
}

// D3.2, D3.3, D3.4: rule of each scalar slot (P: finite and > 0, N: finite and >= 0, F: finite).
fn d3_rule(function: &str, slot: usize) -> Option<char> {
    let name = d3_slot_name(function, slot)?;
    let base = function.trim_end_matches("_derivatives");
    Some(match (base, name) {
        ("tauc_lorentz", "c") | ("group_index", "n") => 'P',
        ("tauc_lorentz", "a") | ("permittivity_from_nk", "n") => 'N',
        // These coefficient arrays mix rules N and F; their own tests cover them.
        ("herzberger" | "formula4" | "retro" | "exotic", "c") => return None,
        ("nk_from_permittivity", "eps") if slot == 0 => 'F',
        ("nk_from_permittivity", "eps") => 'N',
        (
            _,
            "lambda" | "lambda_um" | "omega" | "energy" | "energy_ev" | "wavenumber_per_cm"
            | "frequency_thz" | "n_d" | "n_f" | "n_c" | "e0",
        ) => 'P',
        (_, "omega_p" | "gamma" | "gamma0" | "f0" | "k" | "alpha" | "eg") => 'N',
        (_, "a" | "b" | "c" | "eps_inf" | "dn_dlambda" | "d2n_dlambda2") if slot < 6 => 'F',
        _ => return None,
    })
}

fn d3_rules<T: Float>() -> usize {
    let tiny_negative = T::from_f64(if T::MANTISSA_DIGITS == 24 { -1.5e-45 } else { -1e-300 });
    assert!(tiny_negative < T::ZERO);
    let mut checked = 0;
    for (function, text, args) in d3_seeds::<T>() {
        for slot in 0..args.len() {
            let Some(rule) = d3_rule(&function, slot) else {
                continue;
            };
            let name = d3_slot_name(&function, slot);
            let with = |value: T| {
                let mut a = args.clone();
                a[slot] = value;
                d3_invalid_name(&fresh_call(&function, &a, &text))
            };
            let context = format!("{function} slot {slot} rule {rule} {text}");
            match rule {
                'P' => {
                    for value in [T::ZERO, -T::ZERO, -T::ONE, tiny_negative] {
                        assert_eq!(with(value), name, "{context} {value:?}");
                    }
                }
                'N' => {
                    assert_ne!(with(T::ZERO), name, "{context} 0");
                    assert_ne!(with(-T::ZERO), name, "{context} -0");
                    assert_eq!(with(tiny_negative), name, "{context} tiny negative");
                }
                _ => {
                    assert_ne!(with(T::ZERO), name, "{context} 0");
                    assert_ne!(with(-T::HALF), name, "{context} negative");
                }
            }
            checked += 1;
        }
    }
    checked
}

#[test]
fn given_rule_p_n_f_inputs_when_zero_or_negative_then_rule_decides() {
    assert!(d3_rules::<f64>() > 100);
    assert!(d3_rules::<f32>() > 100);
}

// D3.5, D3.6: a subnormal or the largest finite value in any float slot never gives a value that
// is not finite and never panics.
fn d3_extremes<T: Float>() {
    let subnormal = T::MIN_POSITIVE * T::EPSILON;
    assert!(subnormal > T::ZERO && subnormal < T::MIN_POSITIVE);
    for (function, text, args) in d3_seeds::<T>() {
        for slot in (0..args.len()).filter(|&s| d3_slot_name(&function, s).is_some()) {
            for value in [subnormal, T::MAX] {
                let mut a = args.clone();
                a[slot] = value;
                match fresh_call(&function, &a, &text) {
                    Ok(v) => assert!(v.iter().all(|x| x.to_f64().is_finite()), "{function} {slot}"),
                    Err(Error::NoValue { .. } | Error::InvalidInput { .. }) => {}
                    Err(other) => panic!("{function} slot {slot}: {other:?}"),
                }
            }
        }
    }
}

#[test]
fn given_subnormal_and_largest_inputs_when_evaluated_then_finite_or_error() {
    d3_extremes::<f64>();
    d3_extremes::<f32>();
    // D3.7: a result finite in f64 but not in f32 has no value in f32.
    use ricemath_materials_optical::optical::wavenumber_per_cm;
    let tiny = f32::from_bits(1);
    assert!(wavenumber_per_cm(f64::from(tiny)).unwrap().is_finite());
    assert!(matches!(wavenumber_per_cm(tiny), Err(Error::NoValue { .. })));
}

// Reference arithmetic for D3.13 to D3.24 (route P): error-free sum and product of f64 values.
fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let bb = s - a;
    (s, (a - (s - bb)) + (b - bb))
}

fn two_product(a: f64, b: f64) -> (f64, f64) {
    let split = |x: f64| {
        let c = 134_217_729.0 * x;
        let hi = c - (c - x);
        (hi, x - hi)
    };
    let p = a * b;
    let (ah, al) = split(a);
    let (bh, bl) = split(b);
    (p, ((ah * bh - p) + ah * bl + al * bh) + al * bl)
}

// The oracle bound of the fixtures: 16 (eps scale + min_positive).
fn d3_close<T: Float>(got: f64, reference: f64, scale: f64) -> bool {
    (got - reference).abs() <= 16.0 * (T::EPSILON.to_f64() * scale + T::MIN_POSITIVE.to_f64())
}

// D3.13: formula4 with n^2 = 1 + 1 / (lambda^2 - 1) at lambda = 1 +/- 2^-25 and 1 +/- 2^-20.
fn d3_formula4_pole<T: Float>() -> usize {
    use ricemath_materials_optical::{formula4, polynomial};
    let mut values = 0;
    for offset in [25, 20].map(|k| 0.5_f64.powi(k)).into_iter().flat_map(|o| [o, -o]) {
        let lambda = T::from_f64(1.0 + offset);
        let t = lambda.to_f64() - 1.0;
        let d = t * (2.0 + t);
        let mut c = [T::ZERO; 17];
        c[0] = T::ONE;
        c[1] = T::ONE;
        c[3] = T::ONE;
        c[4] = T::TWO;
        let got = formula4(lambda, &c);
        let square = 1.0 + 1.0 / d;
        if d == 0.0 || square <= 0.0 {
            assert!(matches!(got, Err(Error::NoValue { .. })), "{offset:e} {got:?}");
        } else {
            let n = square.sqrt();
            let got = got.unwrap().to_f64();
            assert!(d3_close::<T>(got, n, n), "{offset:e}: {got} {n}");
            values += 1;
        }
    }
    for a in [T::ZERO, -T::HALF] {
        assert!(matches!(polynomial(T::ONE, a, &[]), Err(Error::NoValue { .. })));
        let mut c = [T::ZERO; 17];
        c[0] = a;
        assert!(matches!(formula4(T::ONE, &c), Err(Error::NoValue { .. })));
    }
    values
}

#[test]
fn given_formula4_pole_within_2_pow_25_when_evaluated_then_no_value_or_bound() {
    assert_eq!(d3_formula4_pole::<f64>(), 2);
    assert_eq!(d3_formula4_pole::<f32>(), 1);
}

// D3.18: one oscillator (strength 1, resonance 1) at omega = 1 +/- 2^-30 and 1 +/- 2^-20.
fn d3_resonance<T: Float>() -> usize {
    use ricemath_materials_optical::{drude, drude_lorentz, lorentz};
    let mut values = 0;
    for damping in [T::from_f64(0.5_f64.powi(10)), T::ZERO] {
        let g = damping.to_f64();
        for offset in [30, 20].map(|k| 0.5_f64.powi(k)).into_iter().flat_map(|o| [o, -o]) {
            let omega = T::from_f64(1.0 + offset);
            let w = omega.to_f64();
            let t = w - 1.0;
            // q = 1 - omega^2 - i g omega; both parts are exact here.
            let (re_q, im_q) = (-(t * (2.0 + t)), -(g * w));
            let norm = re_q * re_q + im_q * im_q;
            let (re, im, size) = (re_q / norm, -im_q / norm, 1.0 / norm.sqrt());
            let row = [[T::ONE, T::ONE, damping]];
            let results = [
                (2.0, lorentz(omega, T::TWO, &row)),
                (1.0, drude_lorentz(omega, T::ONE, T::ZERO, T::ZERO, &row)),
            ];
            for (base, got) in results {
                if norm == 0.0 {
                    assert!(matches!(got, Err(Error::NoValue { .. })), "{offset:e}");
                    continue;
                }
                let z = got.unwrap();
                let scale = base + size;
                assert!(d3_close::<T>(z.re.to_f64(), base + re, scale), "{offset:e} {g}");
                assert!(d3_close::<T>(z.im.to_f64(), im, scale), "{offset:e} {g}");
                values += 1;
            }
            // drude: 1 - 1 / (omega^2 + i g omega), the real part cancels at omega = omega_p.
            let (dr, di) = (w * w, g * w);
            let dn = dr * dr + di * di;
            let z = drude(omega, T::ONE, T::ONE, damping).unwrap();
            let scale = 1.0 + 1.0 / dn.sqrt();
            assert!(d3_close::<T>(z.re.to_f64(), 1.0 - dr / dn, scale), "drude {offset:e}");
            assert!(d3_close::<T>(z.im.to_f64(), di / dn, scale), "drude {offset:e}");
        }
    }
    values
}

#[test]
fn given_oscillators_near_resonance_when_evaluated_then_bound_or_no_value() {
    // f64: 4 offsets x 2 dampings x 2 models; f32: 1 + 2^-30 rounds to the resonance.
    assert_eq!(d3_resonance::<f64>(), 16);
    assert_eq!(d3_resonance::<f32>(), 12);
}

// D3.21 and D3.24: cancellation in (n - k)(n + k) and in n - lambda dn.
fn d3_cancellation<T: Float>() {
    use ricemath_materials_optical::{group_index, permittivity_from_nk};
    let eps = T::EPSILON.to_f64();
    let tiny = T::MIN_POSITIVE.to_f64();
    for (k, offset) in [(1.0, 30), (1.0, -30), (1.1, 30), (1.1, 20), (0.7, -20_i32)] {
        let step = 0.5_f64.powi(offset.abs()) * f64::from(offset.signum());
        let (n, kk) = (T::from_f64(k + step), T::from_f64(k));
        let (nf, kf) = (n.to_f64(), kk.to_f64());
        let (s, s_err) = two_sum(nf, kf);
        let re = (nf - kf) * s + (nf - kf) * s_err;
        let (p, p_err) = two_product(2.0 * nf, kf);
        let z = permittivity_from_nk(n, kk).unwrap();
        let context = format!("n {nf} k {kf}");
        assert!((z.re.to_f64() - re).abs() <= 4.0 * eps * re.abs() + tiny, "{context}");
        assert!(d3_close::<T>(z.re.to_f64(), re, nf * nf + kf * kf), "{context}");
        assert!((z.im.to_f64() - (p + p_err)).abs() <= 2.0 * eps * p, "{context}");
    }
    let cases = [(3.0, 1.5, 0.5 + 0.5_f64.powi(30)), (3.0, 1.5, 0.5 + 0.5_f64.powi(20))];
    for (lambda, n, dn) in cases.into_iter().chain([(1.3, 1.5, 1.5 / 1.3), (0.75, 1.0, 4.0 / 3.0)]) {
        let (lambda, n, dn) = (T::from_f64(lambda), T::from_f64(n), T::from_f64(dn));
        let (l, nf, d) = (lambda.to_f64(), n.to_f64(), dn.to_f64());
        let (p, p_err) = two_product(l, d);
        let reference = (nf - p) - p_err;
        let got = group_index(lambda, n, dn).unwrap().to_f64();
        assert!((got - reference).abs() <= 2.0 * eps * reference.abs() + tiny, "{got} {reference}");
        assert!(d3_close::<T>(got, reference, nf + p.abs()), "{got} {reference}");
    }
}

#[test]
fn given_cancellation_in_permittivity_and_group_index_when_evaluated_then_bound_holds() {
    d3_cancellation::<f64>();
    d3_cancellation::<f32>();
}

// D3.10, D3.11, D3.14: sellmeier without a resonance, herzberger and gas near their poles.
fn d3_forms<T: Float>() -> bool {
    use ricemath_materials_optical::{gas, herzberger, sellmeier};
    let t = T::from_f64;
    for lambda in [t(5e-4), t(1.25)] {
        let plain = sellmeier(lambda, t(1.25), &[]).unwrap().to_f64();
        assert!(d3_close::<T>(plain, 2.25_f64.sqrt(), 1.5), "no term {plain}");
        let flat = sellmeier(lambda, t(1.25), &[[t(1.0), t(0.0)]]).unwrap().to_f64();
        assert!(d3_close::<T>(flat, 3.25_f64.sqrt(), 2.0), "c = 0 {flat}");
    }
    // Herzberger: n = 1.5 + 0.001 / (lambda^2 - 0.028); the reference denominator is error free.
    let pole = t(0.028).to_f64();
    let coefficients = [t(1.5), t(0.001), T::ZERO, T::ZERO, T::ZERO, T::ZERO];
    for offset in [0.5_f64.powi(20), -0.5_f64.powi(20)] {
        let lambda = t(0.028_f64.sqrt() * (1.0 + offset));
        let l = lambda.to_f64();
        let (p, e) = two_product(l, l);
        let n = 1.5 + 0.001 / ((p - pole) + e);
        let got = herzberger(lambda, &coefficients);
        if n <= 0.0 {
            assert!(matches!(got, Err(Error::NoValue { .. })), "herzberger {offset:e} {n}");
            continue;
        }
        let got = got.unwrap().to_f64();
        assert!(d3_close::<T>(got, n, 1.5 + n.abs()), "herzberger {offset:e} {got} {n}");
    }
    // At the pole: search the floats next to sqrt(0.028) for lambda^2 = 0.028 without error.
    let mut at_pole = false;
    let mut lambda = t(0.028_f64.sqrt() * (1.0 - 8.0 * T::EPSILON.to_f64()));
    for _ in 0..64 {
        let l = lambda.to_f64();
        let (p, e) = two_product(l, l);
        if (p - pole) + e == 0.0 {
            let got = herzberger(lambda, &coefficients);
            assert!(matches!(got, Err(Error::NoValue { .. })), "herzberger at the pole {l}");
            at_pole = true;
        }
        lambda = t(l * (1.0 + T::EPSILON.to_f64() / 2.0));
    }
    // Gas: n = 1 + b / (c - lambda^-2) with lambda = 2; c = 1/4 is the pole.
    assert!(matches!(gas(t(2.0), T::ZERO, &[[t(1e-8), t(0.25)]]), Err(Error::NoValue { .. })));
    for offset in [0.5_f64.powi(20), -0.5_f64.powi(20)] {
        let (b, c) = (t(1e-8), t(0.25 + offset));
        let n = 1.0 + b.to_f64() / (c.to_f64() - 0.25);
        let got = gas(t(2.0), T::ZERO, &[[b, c]]).unwrap().to_f64();
        assert!(d3_close::<T>(got, n, 1.0 + (n - 1.0).abs()), "gas {offset:e}");
    }
    at_pole
}

#[test]
fn given_sellmeier_herzberger_and_gas_boundaries_when_evaluated_then_spec_holds() {
    let found = (d3_forms::<f64>(), d3_forms::<f32>());
    std::eprintln!("herzberger exact pole found: f64 {}, f32 {}", found.0, found.1);
}
