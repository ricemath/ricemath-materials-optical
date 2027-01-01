//! Executable documentation examples and checks of guide coverage, links and package metadata.

#[path = "number_forms_support/mod.rs"]
mod number_forms_support;

use ricemath_materials_optical::Error;

mod tool_present;
use tool_present::tool_present;

/// The start of every absolute link of the README.
const BASE: &str = "https://github.com/ricemath/ricemath-materials-optical/blob/main/";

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
                if name.starts_with(char::is_lowercase)
                    && !number_forms_support::generated_form(env!("CARGO_MANIFEST_DIR"), name)
                {
                    assert!(
                        readme.contains(&format!("| [`{name}`](#{name}) |")),
                        "{name}"
                    );
                    assert!(readme.contains(&format!("\n### `{name}`\n")), "{name}");
                }
            }
        }
    }
    let mut remaining = readme;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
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

// Given linked guides, when checked, then each has required sections and executable examples.
#[test]
fn guide_pages_have_tested_examples_and_input_error_accuracy_sections() {
    let normalize = |s: &str| s.lines().map(str::trim).collect::<Vec<_>>().join("\n");
    let source = normalize(include_str!("doc_examples.rs"));
    let prefix = format!("]({BASE}docs/guide/");
    let links = include_str!("../README.md")
        .split(prefix.as_str())
        .skip(1)
        .filter(|link| {
            !link.starts_with("index.md)") && !link.starts_with("numbers-with-an-uncertainty.md)")
        });
    assert_eq!(links.clone().count(), 6);
    for link in links {
        let path = link.split(')').next().unwrap_or_default();
        let root = env!("CARGO_MANIFEST_DIR");
        let page =
            std::fs::read_to_string(format!("{root}/docs/guide/{path}")).expect("guide exists");
        for section in
            "## Run,## Inputs,## Handle errors,## Check accuracy,## Related,| Input |".split(',')
        {
            assert!(page.contains(section), "{path}: {section}");
        }
        assert!(
            page.contains("println!") && page.contains("```rust\n"),
            "{path}"
        );
        assert!(page.lines().count() <= 70, "{path}: too long");
        for block in page.split("```rust\n").skip(1) {
            let body = normalize(block.split("```").next().unwrap_or_default());
            assert!(source.contains(&body), "{path}: untested block");
        }
    }
}

// Given test coefficients, when each page example runs, then every call succeeds.
#[test]
fn guide_sellmeier_example() -> Result<(), Error> {
    use ricemath_materials_optical::{Error, sellmeier, sellmeier_derivatives, sellmeier2};
    fn main() -> Result<(), Error> {
        let terms = [[1.25, 1.0]]; // Strength (dimensionless), resonance (um).
        let n = sellmeier(2.0_f64, 0.0, &terms)?;
        let derivatives = sellmeier_derivatives(2.0, 0.0, &terms)?;
        let n2 = sellmeier2(2.0, 0.0, &[[1.25, 1.0]])?; // Resonance squared (um^2).
        println!("n={n}, formula 2 n={n2}, [n, dn/um, d2n/um^2]={derivatives:?}");
        Ok(())
    }
    main()
}

#[test]
fn guide_cauchy_example() -> Result<(), Error> {
    use ricemath_materials_optical::{Error, cauchy};
    fn main() -> Result<(), Error> {
        let n = cauchy(2.0_f64, 1.5, &[[0.25, -2.0]])?; // lambda in um.
        let nc = cauchy::conrady(2.0, 1.5, 0.25, 0.0)?;
        let nh = cauchy::herzberger(2.0, &[1.5, 0.0, 0.0, 0.0, 0.0, 0.0])?;
        println!("Cauchy n={n}, Conrady n={nc}, Herzberger n={nh}");
        Ok(())
    }
    main()
}

#[test]
fn guide_polynomial_example() -> Result<(), Error> {
    use ricemath_materials_optical::{Error, polynomial};
    fn main() -> Result<(), Error> {
        let n = polynomial(2.0_f64, 1.0, &[[2.0, 2.0]])?; // lambda in um.
        let mut c = [0.0_f64; 17];
        c[0] = 1.0;
        c[9] = 2.0; // C10 in um^-2.
        c[10] = 2.0; // C11, dimensionless exponent.
        let n4 = polynomial::formula4(2.0, &c)?;
        println!("Polynomial n={n}, formula 4 n={n4}");
        Ok(())
    }
    main()
}

#[test]
fn guide_forms_example() -> Result<(), Error> {
    use ricemath_materials_optical::{Error, forms};
    fn main() -> Result<(), Error> {
        let n = forms::gas(2.0_f64, 0.0, &[[0.25, 1.0]])?; // lambda in um.
        let nr = forms::retro(2.0, &[0.0; 4])?;
        let ne = forms::exotic(2.0, &[4.0, 0.0, 0.0, 0.0, 0.0, 1.0])?;
        println!("Gas n={n}, retro n={nr}, exotic n={ne}");
        Ok(())
    }
    main()
}

#[test]
fn guide_oscillator_example() -> Result<(), Error> {
    use ricemath_materials_optical::{Error, oscillator};
    fn main() -> Result<(), Error> {
        let eps = oscillator::drude(1.0_f64, 1.0, 2.0, 1.0)?; // Energy parameters in eV.
        let el = oscillator::lorentz(1.0, 1.0, &[[1.0, 2.0, 0.25]])?;
        let edl = oscillator::drude_lorentz(1.0_f64, 2.0, 1.0, 1.0, &[])?;
        println!("Drude eps={eps:?}, Lorentz eps={el:?}, Drude-Lorentz eps={edl:?}");
        Ok(())
    }
    main()
}

#[test]
fn guide_brendel_bormann_example() -> Result<(), Error> {
    use ricemath_materials_optical::{Error, brendel_bormann::brendel_bormann};
    fn main() -> Result<(), Error> {
        let rows = [[0.5, 2.0, 0.25, 0.1]]; // [strength, resonance, damping, width].
        let eps = brendel_bormann(1.0_f64, 2.0, 0.5, 0.1, &rows)?; // Energies in eV.
        println!("Brendel-Bormann eps={eps:?}");
        Ok(())
    }
    main()
}

fn check_worked_example(heading: &str, output: &str) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("docs/pages");
    if !folder.is_dir() {
        println!("worked examples page folder is not in this crate archive");
        return;
    }
    let page = std::fs::read_to_string(folder.join("examples.md"))
        .expect("worked examples page exists when docs/pages exists");
    let section = page
        .split_once(heading)
        .map(|(_, tail)| tail.split("\n## ").next().unwrap_or_default())
        .expect("worked example heading exists");
    assert!(section.contains("```rust\n"), "{heading}: Rust block");
    assert!(section.contains("```python\n"), "{heading}: Python block");
    let expected = section
        .split_once("```text\n")
        .map(|(_, tail)| tail.split("```").next().unwrap_or_default().trim_end())
        .expect("worked example output block");
    assert_eq!(output, expected, "{heading}: printed output");
}

// Given a glass and wavelength, when its index is calculated, then page output matches.
#[test]
fn worked_example_fused_silica() -> Result<(), Error> {
    use ricemath_materials_optical::{find, refractive_index};
    let glass = find("fused_silica").expect("built-in record");
    let n = refractive_index(glass, 1.55_f64)?;
    check_worked_example(
        "## Check a glass at a laser wavelength",
        &format!("fused silica at 1.55 um: n = {n:.6}"),
    );
    Ok(())
}

// Given k and wavelength, when absorption is calculated, then page output matches.
#[test]
fn worked_example_absorption() -> Result<(), Error> {
    use ricemath_materials_optical::absorption_coefficient;
    let alpha = absorption_coefficient(0.00001_f64, 0.55)?;
    check_worked_example(
        "## Convert an extinction value to absorption",
        &format!("absorption at 0.55 um: alpha = {alpha:.6} 1/um"),
    );
    Ok(())
}

// Given an index slope, when group index is calculated, then page output matches.
#[test]
fn worked_example_group_index() -> Result<(), Error> {
    use ricemath_materials_optical::group_index;
    let ng = group_index(1.55_f64, 1.5, -0.02)?;
    check_worked_example(
        "## Estimate pulse travel from dispersion",
        &format!("group index at 1.55 um: ng = {ng:.6}"),
    );
    Ok(())
}

// Given README task groups, when the index is read, then each guide has a question mapping.
#[test]
fn guide_index_covers_task_groups_and_questions() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).expect("index");
    let (_, questions) = index
        .split_once("## Which function do I need?")
        .expect("map");
    for entry in std::fs::read_dir(root.join("docs/guide")).expect("guides") {
        let path = entry.expect("guide").path();
        let name = path.file_name().expect("name").to_str().expect("UTF-8");
        if name != "index.md" {
            assert!(index.contains(&format!("]({name})")), "{name}");
            assert!(questions.contains(&format!("]({name})")), "{name}");
            assert_eq!(
                index
                    .split("## Which function do I need?")
                    .next()
                    .expect("list")
                    .matches(&format!("]({name})"))
                    .count(),
                1,
                "one summary per page: {name}"
            );
        }
    }
}

// Given README and all guides, when links and Rust blocks are checked, then files and tests exist.
#[test]
fn documentation_links_resolve_and_rust_blocks_have_tests() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut paths = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).expect("guides") {
        paths.push(entry.expect("guide").path());
    }
    let normalize = |s: &str| s.lines().map(str::trim).collect::<Vec<_>>().join("\n");
    let source = normalize(include_str!("doc_examples.rs"));
    for path in paths {
        let text = std::fs::read_to_string(&path).expect("documentation");
        // The Languages line links to pages of other languages that this test does not own.
        let text = text
            .lines()
            .filter(|line| !line.starts_with("**Languages:**"))
            .collect::<Vec<_>>()
            .join("\n");
        for link in text.split("](").skip(1) {
            let (target, _) = link.split_once(')').expect("link target");
            let target = target.split('#').next().expect("path");
            let (base, target) = match target.strip_prefix(BASE) {
                Some(rest) => (root, rest),
                None if target.starts_with("https://") => continue,
                None => (path.parent().expect("parent"), target),
            };
            let resolved = base.join(target);
            let resolved = resolved.canonicalize().expect("link resolves");
            assert!(resolved.starts_with(root), "outside repository: {target}");
        }
        for block in text.split("```rust\n").skip(1) {
            let body = normalize(block.split("```").next().expect("Rust block"));
            assert!(source.contains(&body), "untested block: {}", path.display());
        }
    }
}

// The example of the guide on numbers with an uncertainty; tests/guide_uncertainty.rs compares its output.
#[test]
fn guide_numbers_with_an_uncertainty_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_materials_optical::{optical, uncertain::Measured};
    let plain = optical::absorption_coefficient(0.1_f64, 1.0)?;
    let k = Measured::new(0.1_f64, 0.002)?;
    let lambda = Measured::new(1.0_f64, 0.01)?;
    let measured = optical::absorption_coefficient_u(k, lambda)?;
    println!("{plain}");
    println!("{} {}", measured.value, measured.std_dev);
    Ok(())
}

#[test]
fn guide_convert_optical_constants_and_compute_dispersion_block_1() -> Result<(), Error> {
    use ricemath_materials_optical::{Error, optical};
    fn main() -> Result<(), Error> {
        let eps = optical::permittivity_from_nk(2.0_f64, 0.25)?;
        let nk = optical::nk_from_permittivity(eps)?;
        let alpha = optical::absorption_coefficient(nk.im, 2.0)?; // um^-1.
        let energy = optical::photon_energy_ev(2.0_f64)?; // eV.
        let lambda = optical::wavelength_um(energy)?; // um.
        assert!((lambda - 2.0).abs() < 1e-12);
        println!("n+ik={nk:?}, alpha={alpha}, E={energy}, lambda={lambda}");
        Ok(())
    }
    main()
}

#[test]
fn guide_convert_optical_constants_and_compute_dispersion_block_2() -> Result<(), Error> {
    use ricemath_materials_optical::{Error, derived, sellmeier_derivatives};
    fn main() -> Result<(), Error> {
        let [n, dn, d2n] = sellmeier_derivatives(2.0_f64, 0.0, &[[1.25, 1.0]])?;
        let ng = derived::group_index(2.0, n, dn)?;
        let gvd = derived::group_velocity_dispersion(2.0, d2n)?;
        let d = derived::dispersion_parameter(2.0, d2n)?;
        let abbe = derived::abbe_number(1.5_f64, 1.6, 1.4)?;
        println!("ng={ng}, beta2={gvd}, D={d}, V={abbe}");
        Ok(())
    }
    main()
}

#[test]
fn guide_refractive_index_from_materials_and_tables_block_2() -> Result<(), Error> {
    use ricemath_materials_optical::{Error, tabulated};
    fn main() -> Result<(), Error> {
        let table = [[1.0_f64, 1.5, 0.0], [3.0, 2.5, 0.2]];
        let nk = tabulated::interpolate_nk(2.0, &table)?;
        assert!((nk.re - 2.0).abs() < 1e-12);
        println!("Interpolated n+ik={nk:?}");
        Ok(())
    }
    main()
}

#[test]
fn guide_read_and_evaluate_refractiveindex_info_yaml_block_1() -> Result<(), Error> {
    use ricemath_materials_optical::{Error, loader};
    fn main() -> Result<(), Error> {
        let text =
            "DATA:\n  - type: formula 1\n    wavelength_range: 1 3\n    coefficients: 0 1.25 1\n";
        let entry = loader::parse_formula::<f64>(text)?;
        let table_text = "DATA:\n  - type: tabulated n\n    data: |\n      1 1.5\n      3 2.5\n";
        let mut out = [[0.0_f64; 3]; 2];
        let count = loader::parse_tabulated(table_text, &mut out)?;
        println!("Formula={}, table={:?}", entry.formula, &out[..count]);
        Ok(())
    }
    main()
}

#[test]
fn guide_read_and_evaluate_refractiveindex_info_yaml_block_2() -> Result<(), Error> {
    use ricemath_materials_optical::{Error, formula, sellmeier};
    fn main() -> Result<(), Error> {
        let n = formula::evaluate(1, &[0.0_f64, 1.25, 1.0], 2.0)?;
        let direct = sellmeier(2.0_f64, 0.0, &[[1.25, 1.0]])?;
        assert_eq!(n.to_bits(), direct.to_bits());
        println!("Formula 1 n={n}");
        Ok(())
    }
    main()
}

#[test]
fn guide_refractive_index_from_materials_and_tables_block_1() -> Result<(), Error> {
    use ricemath_materials_optical::{Error, materials};
    fn main() -> Result<(), Error> {
        let record = materials::find("fused_silica").expect("built-in record");
        let n = materials::refractive_index(record, 1.0_f64)?;
        assert!(materials::material(0).is_some());
        assert!(materials::find("unknown").is_none());
        println!("{}: n={n}, range={:?}", record.name, record.range_um);
        Ok(())
    }
    main()
}

// Given public module functions, when the README is checked, then each has an access path.
#[test]
fn readme_covers_supplementary_access_paths() {
    let readme = include_str!("../README.md");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for module in [
        "batch",
        "cauchy",
        "polynomial",
        "forms",
        "oscillator",
        "optical",
        "tabulated",
    ] {
        let source =
            std::fs::read_to_string(root.join(format!("src/{module}.rs"))).expect("public module");
        let mut remaining = source.as_str();
        while let Some((declaration, function)) = remaining.split_once("\npub fn ") {
            remaining = function;
            // Hidden test controls are checked by their contract tests, not the user index.
            if declaration.lines().last() == Some("#[doc(hidden)]") {
                continue;
            }
            let name = function.split(['<', '(']).next().expect("function name");
            assert!(
                readme.contains(&format!("| [`{name}`](#{name}) |"))
                    || readme.contains(&format!("| `{module}::{name}` |")),
                "missing access path: {module}::{name}"
            );
        }
    }
    assert!(readme.contains("34 root re-exports and 15 supplementary module functions"));
}

// Given Rust records and C statuses, when documented, then record and position semantics agree.
#[test]
fn readme_distinguishes_records_indices_and_packed_status() -> Result<(), Error> {
    use ricemath_materials_optical::{MATERIALS, Material, find, material, refractive_index};
    let lookup: fn(usize) -> Option<&'static Material> = material;
    let named: fn(&str) -> Option<&'static Material> = find;
    let record = lookup(0).expect("first material");
    assert_eq!(named(record.name), Some(record));
    assert!(lookup(MATERIALS.len()).is_none());
    let midpoint = f64::midpoint(record.range_um[0], record.range_um[1]);
    assert!(refractive_index(record, midpoint)?.is_finite());
    let readme = include_str!("../README.md");
    for statement in [
        "`refractive_index(&Material, lambda_um)`",
        "The index of a record selects the record before the evaluation",
        "`kind + 256 * (position + 1)`",
        "zero-based C signature position",
        "`status & 255`",
        "`(status / 256) - 1`",
    ] {
        assert!(
            readme.contains(statement),
            "missing API distinction: {statement}"
        );
    }
    Ok(())
}

// Given public function specs, when the README is read, then units, rules and policy are reachable.
#[test]
fn readme_covers_function_specs_and_computation_policy() {
    let readme = include_str!("../README.md");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for entry in std::fs::read_dir(root.join("spec")).expect("spec directory") {
        let path = entry.expect("spec entry").path();
        if path.extension().is_some_and(|ext| ext == "yaml") {
            let spec = std::fs::read_to_string(&path).expect("spec");
            let filename = path.file_name().expect("filename").to_str().expect("UTF-8");
            assert!(
                readme.contains(&format!("]({BASE}spec/{filename})")),
                "{filename}"
            );
            for key in ["range_note:", "citations:", "read:", "locator:"] {
                assert!(spec.contains(key), "{filename}: {key}");
            }
        }
    }
    for statement in [
        "caller type",
        "round once",
        "converts published f64 coefficients to T before evaluation",
        "read: none",
        "locator: missing",
    ] {
        assert!(readme.contains(statement), "missing policy: {statement}");
    }
}

/// Runs each README example and compares its printed text with the output block after it.
mod readme_examples {
    use super::Error;
    use core::cell::RefCell;

    thread_local! {
        static OUT: RefCell<String> = const { RefCell::new(String::new()) };
    }

    // The examples call `println!`: inside this module it writes to a buffer.
    macro_rules! println {
        ($($arg:tt)*) => {
            OUT.with(|out| {
                use core::fmt::Write as _;
                let _ = writeln!(out.borrow_mut(), $($arg)*);
            })
        };
    }

    const README: &str = include_str!("../README.md");

    /// The text block that follows the first Rust block after `heading`.
    fn expected(heading: &str) -> &'static str {
        let (_, section) = README.split_once(heading).expect("heading");
        let (_, after) = section.split_once("```rust\n").expect("example block");
        let (_, after) = after.split_once("```\n").expect("end of example");
        let (_, output) = after.split_once("```text\n").expect("output block");
        output.split_once("```").expect("end of output").0
    }

    fn run(heading: &str, example: fn() -> Result<(), Error>) {
        OUT.with(|out| out.borrow_mut().clear());
        example().expect("the example runs");
        let got = OUT.with(RefCell::take);
        assert_eq!(got.trim_end(), expected(heading).trim_end(), "{heading}");
    }

    // Given the first quick start program, when it runs, then it prints the index.
    #[test]
    fn quick_start_result() {
        run("\n### A program that gives a result\n", || {
            use ricemath_materials_optical::{Error, find, refractive_index};
            fn main() -> Result<(), Error> {
                let glass = find("fused_silica").expect("built-in record");
                let n = refractive_index(glass, 0.55_f64)?;
                println!("fused_silica at 0.55 um: n = {n:.6}");
                Ok(())
            }
            main()
        });
    }

    // Given the uncertainty section, when its example runs, then it prints the block.
    #[test]
    fn uncertainty_section() {
        run("\n## Numbers with an uncertainty\n", || {
            use ricemath_materials_optical::{optical, uncertain::Measured};
            let plain = optical::photon_energy_ev(0.55_f64).expect("valid");
            let lambda = Measured::new(0.55_f64, 0.001).expect("valid std_dev");
            let r = optical::photon_energy_ev_u(lambda).expect("valid");
            println!("{plain:.6}");
            println!("{:.6} {:.6}", r.value, r.std_dev);
            Ok(())
        });
    }

    // Given the second quick start program, when it runs, then it prints the error.
    #[test]
    fn quick_start_error() {
        run("\n### A program that shows an error\n", || {
            use ricemath_materials_optical::sellmeier;
            fn main() {
                match sellmeier(-1.0_f64, 0.0, &[[0.7, 0.07]]) {
                    Ok(n) => println!("n = {n}"),
                    Err(error) => println!("error: {error}"),
                }
            }
            main();
            Ok(())
        });
    }

    // Given each dispersion formula, when its README example runs, then it prints the block.
    #[test]
    fn dispersion_formulas() {
        run("\n### `sellmeier`\n", || {
            use ricemath_materials_optical::sellmeier;
            // Test numbers, not a material fit.
            let n = sellmeier(0.55_f64, 0.0, &[[0.7, 0.07], [0.4, 0.1]])?;
            println!("n = {n:.6}");
            Ok(())
        });
        run("\n### `sellmeier2`\n", || {
            use ricemath_materials_optical::sellmeier2;
            let n = sellmeier2(0.55_f64, 0.0, &[[0.7, 0.005]])?;
            println!("n = {n:.6}");
            Ok(())
        });
        #[rustfmt::skip]
        run("\n### `sellmeier_derivatives`\n", || {
            use ricemath_materials_optical::sellmeier_derivatives;
            let [n, dn, d2n] =
                sellmeier_derivatives(0.55_f64, 0.0, &[[0.7, 0.07]])?;
            println!("n = {n:.6}, dn = {dn:.6}, d2n = {d2n:.6}");
            Ok(())
        });
        run("\n### `polynomial`\n", || {
            use ricemath_materials_optical::polynomial;
            let n = polynomial(0.55_f64, 2.0, &[[0.1, 2.0], [0.01, -2.0]])?;
            println!("n = {n:.6}");
            Ok(())
        });
        #[rustfmt::skip]
        run("\n### `formula4`\n", || {
            use ricemath_materials_optical::formula4;
            let c = [
                2.0, 0.5, 2.0, 0.1, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0,
                0.0, 0.0, 0.0, 0.0,
            ];
            let n = formula4(0.55_f64, &c)?;
            println!("n = {n:.6}");
            Ok(())
        });
        run("\n### `cauchy`\n", || {
            use ricemath_materials_optical::cauchy;
            let n = cauchy(0.55_f64, 1.5, &[[0.004, -2.0]])?;
            println!("n = {n:.6}");
            Ok(())
        });
        run("\n### `conrady`\n", || {
            use ricemath_materials_optical::conrady;
            let n = conrady(0.55_f64, 1.5, 0.004, 0.0001)?;
            println!("n = {n:.6}");
            Ok(())
        });
        run("\n### `herzberger`\n", || {
            use ricemath_materials_optical::herzberger;
            let n = herzberger(0.55_f64, &[1.5, 0.004, 0.0001, 0.0, 0.0, 0.0])?;
            println!("n = {n:.6}");
            Ok(())
        });
        run("\n### `gas`\n", || {
            use ricemath_materials_optical::gas;
            let n = gas(0.55_f64, 0.0, &[[0.0006, 100.0]])?;
            println!("n = {n:.8}");
            Ok(())
        });
        run("\n### `retro`\n", || {
            use ricemath_materials_optical::retro;
            let n = retro(0.55_f64, &[0.2, 0.1, 0.01, 0.0])?;
            println!("n = {n:.6}");
            Ok(())
        });
        run("\n### `exotic`\n", || {
            use ricemath_materials_optical::exotic;
            let n = exotic(0.55_f64, &[2.0, 0.1, 0.01, 0.1, 0.3, 0.1])?;
            println!("n = {n:.6}");
            Ok(())
        });
        run("\n### `evaluate`\n", || {
            use ricemath_materials_optical::evaluate;
            let n = evaluate(1, &[0.0, 0.7, 0.07, 0.4, 0.1], 0.55_f64)?;
            println!("n = {n:.6}");
            Ok(())
        });
    }

    // Given the material and table functions, when their README examples run, then they print.
    #[test]
    fn materials_and_tables() {
        run("\n### `material`\n", || {
            use ricemath_materials_optical::material;
            let record = material(0).expect("record 0");
            println!("{} uses formula {}", record.name, record.formula);
            Ok(())
        });
        run("\n### `find`\n", || {
            use ricemath_materials_optical::find;
            let record = find("silicon").expect("built-in record");
            println!(
                "{} works from {} um to {} um",
                record.name, record.range_um[0], record.range_um[1]
            );
            Ok(())
        });
        run("\n### `refractive_index`\n", || {
            use ricemath_materials_optical::{find, refractive_index};
            let glass = find("fused_silica").expect("built-in record");
            let n = refractive_index(glass, 0.55_f64)?;
            println!("n = {n:.6}");
            Ok(())
        });
        run("\n### `interpolate_nk`\n", || {
            use ricemath_materials_optical::interpolate_nk;
            let table = [[1.0_f64, 1.50, 0.0], [2.0, 1.40, 0.1]];
            let nk = interpolate_nk(1.5, &table)?;
            println!("n = {:.6}, k = {:.6}", nk.re, nk.im);
            Ok(())
        });
        #[rustfmt::skip]
        run("\n### `parse_formula`\n", || {
            use ricemath_materials_optical::parse_formula;
            let text = concat!(
                "DATA:\n- type: formula 1\n",
                "  wavelength_range: 0.2 2.0\n",
                "  coefficients: 0 0.7 0.07\n",
            );
            let entry = parse_formula::<f64>(text)?;
            println!(
                "formula {}, {} coefficients, range {:?}",
                entry.formula, entry.count, entry.range_um
            );
            Ok(())
        });
        #[rustfmt::skip]
        run("\n### `parse_tabulated`\n", || {
            use ricemath_materials_optical::parse_tabulated;
            let text = concat!(
                "DATA:\n- type: tabulated nk\n",
                "  data: |\n",
                "    1 1.5 0\n",
                "    2 1.4 0.1\n",
            );
            let mut rows = [[0.0_f64; 3]; 4];
            let count = parse_tabulated(text, &mut rows)?;
            println!("{count} rows, first row {:?}", rows[0]);
            Ok(())
        });
    }

    // Given the model, conversion and derived functions, when their examples run, then they print.
    #[test]
    fn models_conversions_and_derived_numbers() {
        run("\n### `drude`\n", || {
            use ricemath_materials_optical::drude;
            let eps = drude(2.0_f64, 1.0, 9.0, 0.07)?;
            println!("re = {:.6}, im = {:.6}", eps.re, eps.im);
            Ok(())
        });
        run("\n### `lorentz`\n", || {
            use ricemath_materials_optical::lorentz;
            let eps = lorentz(2.0_f64, 1.0, &[[1.0, 3.0, 0.1]])?;
            println!("re = {:.6}, im = {:.6}", eps.re, eps.im);
            Ok(())
        });
        run("\n### `drude_lorentz`\n", || {
            use ricemath_materials_optical::drude_lorentz;
            let eps = drude_lorentz(2.0_f64, 9.0, 0.8, 0.07, &[[0.5, 3.0, 0.1]])?;
            println!("re = {:.6}, im = {:.6}", eps.re, eps.im);
            Ok(())
        });
        #[rustfmt::skip]
        run("\n### `brendel_bormann`\n", || {
            use ricemath_materials_optical::brendel_bormann;
            let eps =
                brendel_bormann(2.0_f64, 9.0, 0.8, 0.07, &[[0.5, 3.0, 0.1, 0.5]])?;
            println!("re = {:.6}, im = {:.6}", eps.re, eps.im);
            Ok(())
        });
        run("\n### `nk_from_permittivity`\n", || {
            use ricemath_materials_optical::{Complex, nk_from_permittivity};
            let nk = nk_from_permittivity(Complex::new(2.25_f64, 0.1))?;
            println!("n = {:.6}, k = {:.6}", nk.re, nk.im);
            Ok(())
        });
        run("\n### `permittivity_from_nk`\n", || {
            use ricemath_materials_optical::permittivity_from_nk;
            let eps = permittivity_from_nk(1.5_f64, 0.01)?;
            println!("re = {:.6}, im = {:.6}", eps.re, eps.im);
            Ok(())
        });
        run("\n### `absorption_coefficient`\n", || {
            use ricemath_materials_optical::absorption_coefficient;
            let alpha = absorption_coefficient(0.01_f64, 0.55)?;
            println!("alpha = {alpha:.6} per um");
            Ok(())
        });
        run("\n### `photon_energy_ev`\n", || {
            use ricemath_materials_optical::photon_energy_ev;
            let energy = photon_energy_ev(0.55_f64)?;
            println!("{energy:.6} eV");
            Ok(())
        });
        run("\n### `wavelength_um`\n", || {
            use ricemath_materials_optical::wavelength_um;
            let lambda = wavelength_um(2.25_f64)?;
            println!("{lambda:.6} um");
            Ok(())
        });
        run("\n### `group_index`\n", || {
            use ricemath_materials_optical::group_index;
            let ng = group_index(0.55_f64, 1.46, -0.03)?;
            println!("group index = {ng:.6}");
            Ok(())
        });
        run("\n### `group_velocity_dispersion`\n", || {
            use ricemath_materials_optical::group_velocity_dispersion;
            let gvd = group_velocity_dispersion(0.55_f64, 0.12)?;
            println!("{gvd:.4} ps^2/km");
            Ok(())
        });
        run("\n### `dispersion_parameter`\n", || {
            use ricemath_materials_optical::dispersion_parameter;
            let d = dispersion_parameter(1.55_f64, 0.002)?;
            println!("{d:.4} ps/(nm km)");
            Ok(())
        });
        run("\n### `abbe_number`\n", || {
            use ricemath_materials_optical::abbe_number;
            let v = abbe_number(1.5168_f64, 1.5224, 1.5143)?;
            println!("Abbe number = {v:.2}");
            Ok(())
        });
    }
}

// Given the README examples, when the tests run, then each example runs and gives the printed result.
#[test]
fn readme_examples_print_the_documented_result() {
    use std::fs;
    use std::path::PathBuf;
    use std::process::Command;

    let readme = include_str!("../README.md");
    let mut cases: Vec<(String, String)> = Vec::new();
    for part in readme.split("```rust\n").skip(1) {
        let (code, rest) = part.split_once("```").expect("closed Rust block");
        let Some((between, after)) = rest.split_once("```text\n") else {
            continue;
        };
        // The text block must follow the example directly (only prose between).
        if between.contains("```") {
            continue;
        }
        let expected = after.split("```").next().expect("closed text block");
        let program = if code.contains("fn main") {
            code.to_string()
        } else {
            let (uses, body): (Vec<&str>, Vec<&str>) =
                code.lines().partition(|line| line.starts_with("use "));
            format!(
                "{}\nfn main() -> Result<(), ricemath_materials_optical::Error> {{\n{}\nOk(())\n}}\n",
                uses.join("\n"),
                body.join("\n")
            )
        };
        cases.push((program, expected.trim().to_string()));
    }
    assert!(cases.len() >= 30, "only {} examples found", cases.len());

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let work = root.join("target").join("readme_examples");
    let bins = work.join("src").join("bin");
    fs::create_dir_all(&bins).expect("create dir");
    fs::write(
        work.join("Cargo.toml"),
        format!(
            "[package]\nname = \"readme_examples\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[dependencies]\nricemath-materials-optical = {{ path = {:?} }}\n\n[patch.crates-io]\nricemath-core = {{ path = {:?} }}\n\n[workspace]\n",
            root.display().to_string(),
            root.join("vendor").join("generated").join("num-core").display().to_string()
        ),
    )
    .expect("write manifest");
    for (index, (program, _)) in cases.iter().enumerate() {
        fs::write(bins.join(format!("example_{index}.rs")), program).expect("write example");
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let build = Command::new(&cargo)
        .args(["build", "--offline", "--bins", "--manifest-path"])
        .arg(work.join("Cargo.toml"))
        .output()
        .expect("run cargo build");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    for (index, (program, expected)) in cases.iter().enumerate() {
        let exe = work
            .join("target")
            .join("debug")
            .join(format!("example_{index}"));
        let run = Command::new(exe).output().expect("run example");
        assert!(run.status.success(), "example {index} failed:\n{program}");
        let printed = String::from_utf8_lossy(&run.stdout).trim().to_string();
        assert_eq!(&printed, expected, "example {index}:\n{program}");
    }
}

// Given scalar fixtures, when specs are checked, then only the explicit batch aliases pass.
#[test]
fn spec_checker_requires_explicit_scalar_rows() {
    if !tool_present("python3", "--version") {
        return;
    }
    let spawned = std::process::Command::new("python3")
        .args(["-I", "-c", r#"
import pathlib, sys
from unittest.mock import patch
sys.path.insert(0, str(pathlib.Path.cwd() / "tools"))
import check_specs as c
rows = c.keys_of("values.tsv")
for missing in [None, "unknown_batch", *c.BATCH_SCALAR_FIXTURES.values()]:
    names = list(c.BATCH_SCALAR_FIXTURES) + ([missing] if missing == "unknown_batch" else [])
    with patch.object(c, "keys_of", return_value=rows - {missing}):
        state = c.Specs()
        state.fixture(pathlib.Path("spec/batch.yaml"), "values.tsv wavelength_um", names)
    expected = [] if missing is None else [f"spec/batch.yaml: {missing.removesuffix('_batch')}_batch has no rows in values.tsv"]
    assert state.errors == expected, state.errors
"#])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output();
    let result = spawned.expect("python3 starts");
    assert!(result.status.success(), "{result:?}");
}

// Given the repository user-text checker, when its regression cases run, then forbidden claims fail with the page path.
#[test]
fn user_text_checker_rejects_registry_absence_claims_with_page_path() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let checker = root.join("tools/check_user_text.py");
    if !checker.is_file() {
        println!("SKIP: tools/check_user_text.py is absent from the packaged crate");
        return;
    }
    if !tool_present("python3", "--version") {
        return;
    }
    let result = std::process::Command::new("python3")
        .arg("-I")
        .arg(&checker)
        .arg("--self-test")
        .current_dir(root)
        .output()
        .expect("python3 starts");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stdout)
    );
}
