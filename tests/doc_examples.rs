//! Executable README examples and checks of the README and package metadata.

use ricemath_materials_optical::Error;

// Given the root re-exports, when a reader opens the README, then every function has a row.
#[test]
fn readme_indexes_root_functions_and_sections() {
    let readme = include_str!("../README.md");
    let test_source = include_str!("doc_examples.rs")
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n");
    for block in readme.split("```rust\n").skip(1) {
        let body = block.split("```").next().unwrap_or_default();
        let normalized = body.lines().map(str::trim).collect::<Vec<_>>().join("\n");
        assert!(test_source.contains(&normalized), "Rust block needs a test");
    }
    let root = include_str!("../src/lib.rs");
    for export in root.split("pub use ").skip(1) {
        let statement = export.split(';').next().unwrap_or_default();
        if let Some((_, names)) = statement.split_once("::{") {
            for name in names.trim_end_matches('}').split(',').map(str::trim) {
                if name.starts_with(char::is_lowercase) {
                    assert!(readme.contains(&format!("| `{name}` |")), "{name}");
                }
            }
        }
    }
    let mut remaining = readme;
    for heading in [
        "## What you can compute",
        "## Install and compute a refractive index",
        "## Find a function at the crate root",
        "## Handle errors and choose a float type",
        "## Check accuracy and validation",
        "## Cite the sources",
    ] {
        let (_, tail) = remaining.split_once(heading).unwrap_or_default();
        assert!(!tail.is_empty(), "missing or out of order: {heading}");
        remaining = tail;
    }
}

fn field<'a>(text: &'a str, key: &str) -> &'a str {
    text.lines()
        .find_map(|line| line.strip_prefix(&format!("{key} = ")))
        .unwrap_or_default()
}

fn entries(value: &str) -> Vec<&str> {
    value
        .trim_matches(['[', ']'])
        .split(',')
        .map(|entry| entry.trim().trim_matches('"'))
        .filter(|entry| !entry.is_empty())
        .collect()
}

// Given package metadata, when it is read, then the search fields meet their limits.
#[test]
fn metadata_has_bounded_search_fields() {
    let cargo = include_str!("../Cargo.toml");
    let metadata = include_str!("../docs/metadata.toml");
    for (text, limit) in [(cargo, 200), (metadata, 350)] {
        let description = field(text, "description").trim_matches('"');
        assert!(!description.is_empty() && description.chars().count() <= limit);
    }
    let keywords = entries(field(cargo, "keywords"));
    assert!(!keywords.is_empty() && keywords.len() <= 5);
    let topics = entries(field(metadata, "topics"));
    assert!(!topics.is_empty() && topics.len() <= 20);
    for term in keywords.iter().chain(&topics) {
        assert!(term.chars().all(|c| c.is_ascii_lowercase() || c == '-'));
    }
    let categories = entries(field(cargo, "categories"));
    assert_ne!(categories, Vec::<&str>::new());
    assert!(
        categories
            .iter()
            .all(|c| ["science", "mathematics", "no-std"].contains(c))
    );
    assert!((10..=20).contains(&entries(field(metadata, "search_phrases")).len()));
}

// Given test coefficients, when the README quick start runs, then it returns n and derivatives.
#[test]
fn readme_quick_start_block_1() -> Result<(), Error> {
    use ricemath_materials_optical::{Error, sellmeier, sellmeier_derivatives};
    let lambda_um = 2.0_f64;
    // Test coefficients: [dimensionless strength, resonance wavelength in um].
    let terms = [[1.25, 1.0]];
    let n = sellmeier(lambda_um, 0.0, &terms)?;
    let [same_n, dn, d2n] = sellmeier_derivatives(lambda_um, 0.0, &terms)?;
    assert_eq!(n.to_bits(), same_n.to_bits());
    assert!(n > 1.0 && dn < 0.0);
    assert!(d2n.is_finite());
    Ok::<(), Error>(())
}

// Given linked guides, when checked, then each has inputs, errors, accuracy and executable examples.
#[test]
fn guide_pages_have_tested_examples_and_input_error_accuracy_sections() {
    let normalize = |s: &str| s.lines().map(str::trim).collect::<Vec<_>>().join("\n");
    let source = normalize(include_str!("doc_examples.rs"));
    let readme = include_str!("../README.md");
    let mut count = 0;
    for link in readme.split("](docs/guide/").skip(1) {
        let path = link.split(')').next().unwrap_or_default();
        let page = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("docs/guide")
                .join(path),
        )
        .expect("README guide must exist");
        for section in [
            "## Run",
            "## Inputs",
            "## Handle errors",
            "## Check accuracy",
            "## Related",
            "| Input |",
        ] {
            assert!(page.contains(section), "{path}: {section}");
        }
        assert!(
            page.contains("```rust\n") && page.contains("println!"),
            "{path}"
        );
        for block in page.split("```rust\n").skip(1) {
            assert!(
                source.contains(&normalize(block.split("```").next().unwrap_or_default())),
                "{path}: untested block"
            );
        }
        assert!(page.lines().count() <= 70, "{path}: too long");
        count += 1;
    }
    assert_eq!(count, 6);
}

// Given test coefficients, when the page example runs, then its result assertions pass.
#[test]
fn guide_sellmeier_example() -> Result<(), Error> {
    use ricemath_materials_optical::{Error, sellmeier, sellmeier_derivatives, sellmeier2};
    fn main() -> Result<(), Error> {
        let terms = [[1.25, 1.0]]; // Strength (dimensionless), resonance (um).
        let n = sellmeier(2.0_f64, 0.0, &terms)?;
        let derivatives = sellmeier_derivatives(2.0, 0.0, &terms)?;
        let n2 = sellmeier2(2.0, 0.0, &[[1.25, 1.0]])?; // Resonance squared (um^2).
        assert_eq!(n.to_bits(), derivatives[0].to_bits());
        println!("n={n}, formula 2 n={n2}, [n, dn/um, d2n/um^2]={derivatives:?}");
        Ok(())
    }
    main()
}

// Given test coefficients, when the page example runs, then its result assertions pass.
#[test]
fn guide_cauchy_example() -> Result<(), Error> {
    use ricemath_materials_optical::{
        Error,
        cauchy::{cauchy, conrady, herzberger},
    };
    fn main() -> Result<(), Error> {
        let n = cauchy(2.0_f64, 1.5, &[[0.25, -2.0]])?; // lambda in um.
        let nc = conrady(2.0, 1.5, 0.25, 0.0)?;
        let nh = herzberger(2.0, &[1.5, 0.0, 0.0, 0.0, 0.0, 0.0])?;
        assert!(n > 1.5 && nc > 1.5);
        println!("Cauchy n={n}, Conrady n={nc}, Herzberger n={nh}");
        Ok(())
    }
    main()
}

// Given test coefficients, when the page example runs, then its result assertions pass.
#[test]
fn guide_polynomial_example() -> Result<(), Error> {
    use ricemath_materials_optical::{
        Error,
        polynomial::{formula4, polynomial},
    };
    fn main() -> Result<(), Error> {
        let n = polynomial(2.0_f64, 1.0, &[[2.0, 2.0]])?; // lambda in um.
        let mut c = [0.0; 17];
        c[0] = 1.0;
        c[9] = 2.0; // C10 in um^-2.
        c[10] = 2.0; // C11, dimensionless exponent.
        let n4 = formula4(2.0, &c)?;
        assert_eq!(n.to_bits(), n4.to_bits());
        println!("Polynomial n={n}, formula 4 n={n4}");
        Ok(())
    }
    main()
}

// Given test coefficients, when the page example runs, then its result assertions pass.
#[test]
fn guide_forms_example() -> Result<(), Error> {
    use ricemath_materials_optical::{
        Error,
        forms::{exotic, gas, retro},
    };
    fn main() -> Result<(), Error> {
        let n = gas(2.0_f64, 0.0, &[[0.25, 1.0]])?; // lambda in um.
        let nr = retro(2.0, &[0.0; 4])?;
        let ne = exotic(2.0, &[4.0, 0.0, 0.0, 0.0, 0.0, 1.0])?;
        assert!(n > 1.0);
        println!("Gas n={n}, retro n={nr}, exotic n={ne}");
        Ok(())
    }
    main()
}

// Given test coefficients, when the page example runs, then its result assertions pass.
#[test]
fn guide_oscillator_example() -> Result<(), Error> {
    use ricemath_materials_optical::{
        Error,
        oscillator::{drude, drude_lorentz, lorentz},
    };
    fn main() -> Result<(), Error> {
        let eps = drude(1.0_f64, 1.0, 2.0, 1.0)?; // Energy parameters in eV.
        let el = lorentz(1.0, 1.0, &[[1.0, 2.0, 0.25]])?;
        let edl = drude_lorentz(1.0, 2.0, 1.0, 1.0, &[])?;
        assert_eq!(eps.re.to_bits(), edl.re.to_bits());
        println!("Drude eps={eps:?}, Lorentz eps={el:?}, Drude-Lorentz eps={edl:?}");
        Ok(())
    }
    main()
}

// Given test coefficients, when the page example runs, then its result assertions pass.
#[test]
fn guide_brendel_bormann_example() -> Result<(), Error> {
    use ricemath_materials_optical::{Error, brendel_bormann::brendel_bormann};
    fn main() -> Result<(), Error> {
        let rows = [[0.5, 2.0, 0.25, 0.1]]; // [strength, resonance, damping, width].
        let eps = brendel_bormann(1.0_f64, 2.0, 0.5, 0.1, &rows)?; // Energies in eV.
        assert!(eps.re.is_finite() && eps.im > 0.0);
        println!("Brendel-Bormann eps={eps:?}");
        Ok(())
    }
    main()
}
