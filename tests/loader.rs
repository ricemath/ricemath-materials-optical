//! Replay and property tests for the allocation-free YAML subset reader.
mod common;
use common::Out;
use ricemath_materials_optical::loader::{parse_formula, parse_tabulated};
use ricemath_materials_optical::{Error, Float};

#[test]
fn formula_replay() {
    let report = common::replay::<f64, _>("parse_formula", |_, s| {
        let text = common::unescape(s);
        parse_formula::<f64>(&text).map(|e| {
            Out::Text(format!(
                "{}|{}|{}|{}|{}",
                e.formula,
                e.count,
                common::hex(&e.range_um),
                common::hex(&e.coefficients),
                e.references
            ))
        })
    });
    assert_eq!(report.counts(), (28, 11, 0));
}

#[test]
fn tabulated_replay() {
    let report = common::replay::<f64, _>("parse_tabulated", |_, s| {
        let (len, escaped) = s.split_once(',').unwrap();
        let text = common::unescape(escaped);
        let mut out = vec![[0.0; 3]; common::index(len)];
        parse_tabulated(&text, &mut out).map(|count| {
            Out::Text(format!(
                "{count}|{}",
                common::hex(&out[..count].iter().flatten().copied().collect::<Vec<_>>())
            ))
        })
    });
    assert_eq!(report.counts(), (12, 7, 0));
}

#[test]
fn formula_rounding_crlf_and_borrowed_references() {
    for row in common::exact_rows()
        .into_iter()
        .filter(|r| r.function == "parse_formula" && r.error.is_none())
    {
        let text = common::unescape(&row.text);
        let e = parse_formula::<f64>(&text).unwrap();
        let single = parse_formula::<f32>(&text).unwrap();
        assert_eq!(single.formula, e.formula);
        assert_eq!(single.count, e.count);
        assert_eq!(
            single.range_um.map(f32::to_bits),
            e.range_um.map(<f32 as Float>::from_f64).map(f32::to_bits)
        );
        assert_eq!(
            single.coefficients.map(f32::to_bits),
            e.coefficients
                .map(<f32 as Float>::from_f64)
                .map(f32::to_bits)
        );
        assert_eq!(single.references, e.references);
        let crlf = text.replace("\r\n", "\n").replace('\n', "\r\n");
        assert_eq!(parse_formula::<f64>(&crlf).unwrap(), e);
        if !e.references.is_empty() {
            let start = text.as_bytes().as_ptr_range();
            let borrowed = e.references.as_bytes().as_ptr_range();
            assert!(borrowed.start >= start.start && borrowed.end <= start.end);
        }
    }
}

#[test]
fn exact_capacity_and_text_before_out() {
    for row in common::exact_rows()
        .into_iter()
        .filter(|r| r.function == "parse_tabulated" && r.error.is_none())
    {
        let (_, escaped) = row.text.split_once(',').unwrap();
        let text = common::unescape(escaped);
        let mut out = vec![[0.0; 3]; common::index(&row.text)];
        let count = parse_tabulated(&text, &mut out).unwrap();
        assert_eq!(parse_tabulated(&text, &mut out[..count]).unwrap(), count);
        assert!(matches!(
            parse_tabulated(&text, &mut out[..count - 1]),
            Err(Error::InvalidInput { name: "out", .. })
        ));
        let mut single = vec![[0.0_f32; 3]; count];
        assert_eq!(parse_tabulated(&text, &mut single).unwrap(), count);
        for (a, b) in single.iter().zip(&out) {
            assert_eq!(
                a.map(f32::to_bits),
                b.map(<f32 as Float>::from_f64).map(f32::to_bits)
            );
        }
        let crlf = text.replace('\n', "\r\n");
        let mut other = out.clone();
        assert_eq!(parse_tabulated(&crlf, &mut other).unwrap(), count);
        assert_eq!(out, other);
    }
    let mut out = [[9.0_f64; 3]; 1];
    let bad = "DATA:\n- type: tabulated nk\n  data: |\n    1 2 3\n    2 NaN 0\n";
    assert!(matches!(
        parse_tabulated(bad, &mut out),
        Err(Error::InvalidInput { name: "text", .. })
    ));
    assert_eq!(
        out.map(|r| r.map(f64::to_bits)),
        [[9.0_f64.to_bits(); 3]; 1]
    );
}

#[test]
fn grammar_selects_first_keys_items_and_data_section() {
    let text = "REFERENCES: \"test reference\"\nREFERENCES: ignored\nDATA:  \n- type: tabulated k\n  data: |\n    1 9\n- type: formula 5\n  wavelength_range: 1 2\n  wavelength_range: bad\n  coefficients: -0 3\n  coefficients: bad\n- type: formula 1\n  coefficients: bad\n";
    let entry = parse_formula::<f64>(text).unwrap();
    assert_eq!(entry.formula, 5);
    assert_eq!(entry.count, 2);
    assert_eq!(entry.references, "test reference");
    assert_eq!(entry.coefficients[0].to_bits(), (-0.0_f64).to_bits());
    let table = "DATA:\n- type: tabulated n\n  data: |\n    -1 -2\n    0 3\n  ignored: value\n- type: tabulated nk\n  data: |\n    bad\n";
    let mut out = [[9.0_f64; 3]; 3];
    assert_eq!(parse_tabulated(table, &mut out).unwrap(), 2);
    assert_eq!(
        out.map(|r| r.map(f64::to_bits)),
        [[-1.0_f64, -2.0, 0.0], [0.0, 3.0, 0.0], [9.0; 3]].map(|r| r.map(f64::to_bits))
    );
    for reference in ["|", "> folded"] {
        let text = format!(
            "REFERENCES: {reference}\nDATA:\n- type: formula 1\n  wavelength_range: 1 2\n  coefficients: 3\n"
        );
        assert!(parse_formula::<f64>(&text).unwrap().references.is_empty());
    }
    for text in [
        "DATA:\nNEXT:\n- type: formula 1\n  wavelength_range: 1 2\n  coefficients: 3\n",
        " DATA:\n- type: formula 1\n  wavelength_range: 1 2\n  coefficients: 3\n",
        "DATA:\n- type: formula 01\n  wavelength_range: 1 2\n  coefficients: 3\n",
        "DATA:\n- type: formula 1\n  wavelength_range: 1 2\n- type: formula 2\n  coefficients: 3\n",
    ] {
        assert!(matches!(
            parse_formula::<f64>(text),
            Err(Error::InvalidInput { name: "text", .. })
        ));
    }
}
