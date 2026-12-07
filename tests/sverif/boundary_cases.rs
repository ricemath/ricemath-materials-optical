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
