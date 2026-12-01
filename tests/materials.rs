//! Replay and property checks for the 13 built-in material records.
mod common;

use common::Out;
use ricemath_materials_optical::materials::{MATERIALS, find, material, refractive_index};
use ricemath_materials_optical::{Error, Float};

#[test]
fn material_replays() {
    let replay = common::replay::<f64, _>("material", |_, s| {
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
        Ok(Out::Text(text))
    });
    assert_eq!(replay.counts(), (14, 0, 0));
}

#[test]
fn find_replays() {
    let replay = common::replay::<f64, _>("find", |_, s| {
        let text = find(&common::unescape(s))
            .and_then(|m| MATERIALS.iter().position(|record| record == m))
            .map_or_else(|| "none".to_string(), |i| i.to_string());
        Ok(Out::Text(text))
    });
    assert_eq!(replay.counts(), (18, 0, 0));
}

fn index_row<T: Float>(a: &[T], s: &str) -> Result<Out<T>, Error> {
    refractive_index(&MATERIALS[common::index(s)], a[1]).map(common::one)
}

#[test]
fn refractive_index_replays() {
    assert_eq!(
        common::replay::<f64, _>("refractive_index", index_row).counts(),
        (105, 27, 78)
    );
    assert_eq!(
        common::replay::<f32, _>("refractive_index", index_row).counts(),
        (105, 33, 72)
    );
}

/// Route P: every name and index selects its record; spelling and whitespace count.
#[test]
fn lookup_round_trips() {
    assert_eq!(MATERIALS.len(), 13);
    for (i, m) in MATERIALS.iter().enumerate() {
        assert_eq!(material(i), Some(m));
        assert_eq!(find(m.name), Some(m));
        assert!(find(&m.name.to_uppercase()).is_none());
        assert!(find(&format!(" {}", m.name)).is_none());
        assert!(find(&format!("{} ", m.name)).is_none());
        assert_eq!(
            MATERIALS
                .iter()
                .filter(|other| other.name == m.name)
                .count(),
            1
        );
    }
    assert!(material(MATERIALS.len()).is_none());
    assert!(material(usize::MAX).is_none());
    assert!(find("").is_none());
}

/// Route P: the solid records have normal dispersion in both supported types.
fn normal_dispersion<T: Float>() {
    for m in MATERIALS.iter().filter(|m| !m.name.starts_with("air_")) {
        let [lo, hi] = m.range_um;
        let mut previous = T::MAX;
        for step in 1..10 {
            let lambda = T::from_f64(lo + (hi - lo) * f64::from(step) / 10.0);
            let n = refractive_index(m, lambda).unwrap();
            assert!(n > T::ONE && n < previous, "{} at {lambda}", m.name);
            previous = n;
        }
    }
}

#[test]
fn solids_have_normal_dispersion() {
    normal_dispersion::<f64>();
    normal_dispersion::<f32>();
}

/// Route P: endpoints are inclusive; out-of-range and nonfinite inputs name `lambda_um`.
#[test]
fn range_checks_use_original_endpoints() {
    for m in &MATERIALS {
        let [lo, hi] = m.range_um;
        assert!(refractive_index(m, lo).is_ok());
        assert!(refractive_index(m, hi).is_ok());
        for lambda in [
            lo - f64::EPSILON * lo,
            hi + f64::EPSILON * hi,
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            0.0,
            -1.0,
        ] {
            assert!(matches!(
                refractive_index(m, lambda),
                Err(Error::InvalidInput {
                    name: "lambda_um",
                    ..
                })
            ));
        }
        for lambda in [<f32 as Float>::from_f64(lo), <f32 as Float>::from_f64(hi)] {
            let inside = (lo..=hi).contains(&f64::from(lambda));
            assert_eq!(refractive_index(m, lambda).is_ok(), inside);
        }
    }
}
