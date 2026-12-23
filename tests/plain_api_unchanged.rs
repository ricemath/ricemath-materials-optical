//! Plain API regression pins. Regenerate deliberately with:
//! `nice -n 10 cargo bench --offline --locked -j 2 --bench plain_snapshot`
//! The generator writes the baseline; these tests only read files.
#[path = "plain_api/support.rs"]
mod support;

use std::collections::BTreeSet;
use std::fs;

fn missing(pinned: &str, current: &str) -> Vec<String> {
    let current: BTreeSet<_> = current.lines().collect();
    pinned
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty() && !current.contains(line))
        .map(str::to_owned)
        .collect()
}

#[test]
fn plain_signatures_and_bits_are_unchanged() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let pinned = fs::read_to_string(root.join("tests/data/plain_api.txt"))?;
    let current = support::snapshot(root)?;
    let changed = missing(&pinned, &current);
    assert!(
        changed.is_empty(),
        "Changed or missing plain API:\n{}",
        changed.join("\n")
    );
    Ok(())
}

#[test]
fn changed_signature_bits_and_missing_function_name_the_function() {
    let baseline = "rust\toptical::photon_energy_ev\tpub fn photon_energy_ev(x: T) -> T\nbits\tf64\tphoton_energy_ev\t0\t3ff0000000000000\n";
    for changed in [
        baseline.replace("x: T", "x: f64"),
        baseline.replace("3ff0000000000000", "3ff0000000000001"),
        String::new(),
    ] {
        let errors = missing(baseline, &changed);
        assert_ne!(errors.len(), 0);
        assert!(errors.iter().all(|s| s.contains("photon_energy_ev")));
    }
    assert_eq!(
        missing(
            baseline,
            &format!("{baseline}rust\tnew_function\tnew signature\n")
        ),
        Vec::<String>::new()
    );
}

#[test]
fn uncertainty_table_covers_public_functions() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let table = fs::read_to_string(root.join("docs/uncertainty-scope.md"))?;
    for line in support::signatures(root)?
        .lines()
        .filter(|line| line.starts_with("rust\t"))
    {
        let name = line.split('\t').nth(1).unwrap_or_default();
        let prefix = format!("| `{name}` | ");
        let rows: Vec<_> = table
            .lines()
            .filter(|row| row.starts_with(&prefix))
            .collect();
        assert_eq!(rows.len(), 1, "scope table must name {name} exactly once");
        for row in rows {
            assert!(
                row.contains("| In scope |") || row.contains("| Out: "),
                "{name}: missing decision"
            );
            assert_eq!(
                row.split('|').count(),
                7,
                "{name}: expected function, scope, limits, seams, source"
            );
        }
    }
    Ok(())
}
