//! Checks the table format of docs/benchmarks.md and the `simd` lines of README.md.

const DOC: &str = include_str!("../docs/benchmarks.md");
const README: &str = include_str!("../README.md");
const FUNCTIONS: [&str; 2] = ["absorption_coefficient_batch", "photon_energy_ev_batch"];
const SIZES: [&str; 3] = ["64", "1000", "100000"];

// Given docs/benchmarks.md, when it is read, then each batch function has one row for each of the three sizes with three numbers.
#[test]
fn table_has_three_measurements_for_each_function() {
    let rows: Vec<Vec<&str>> = DOC
        .lines()
        .filter(|l| l.starts_with("| `") && l.contains("_batch`"))
        .map(|l| l.trim_matches('|').split('|').map(str::trim).collect())
        .collect();
    assert_eq!(rows.len(), FUNCTIONS.len() * SIZES.len());
    for function in FUNCTIONS {
        for size in SIZES {
            let row = rows
                .iter()
                .find(|r| {
                    r.first() == Some(&format!("`{function}`").as_str()) && r.get(1) == Some(&size)
                })
                .unwrap_or_else(|| panic!("no row for {function} {size}"));
            assert_eq!(row.len(), 5, "{row:?}");
            for cell in row.iter().skip(2) {
                assert!(cell.parse::<f64>().is_ok_and(|v| v > 0.0), "{cell}");
            }
        }
    }
}

// Given docs/benchmarks.md, when it is read, then it has the header row and the command that makes the table.
#[test]
fn document_has_header_and_command() {
    assert!(DOC.contains("| Function | Elements | Scalar loop (ns/element) | Batch, scalar kernel (ns/element) | Batch, SIMD kernel (ns/element) |"));
    assert!(DOC.contains("cargo bench --offline --features simd --bench batch"));
    assert!(DOC.contains("Processor family"));
    assert!(DOC.contains("Compiler"));
}

// Given README.md, when it is read, then it shows the feature line and says that results have the same bits.
#[test]
fn readme_shows_feature_and_same_bits() {
    assert!(README.contains("features = [\"simd\"]"));
    assert!(README.contains("Results do not change"));
    assert!(README.contains("same bits as the scalar function"));
}
