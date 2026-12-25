//! The guide page "Numbers with an uncertainty": each Rust example on the page runs here and its
//! printed output is compared with the output block on the page.
use ricemath_materials_optical::optical::{absorption_coefficient, absorption_coefficient_u};
use ricemath_materials_optical::uncertain::Measured;
use std::fs;

const GUIDE: &str = "docs/guide/numbers-with-an-uncertainty.md";

/// The text of the fenced block with the given opening line that follows `after` on the page.
fn block<'a>(text: &'a str, after: &str, fence: &str) -> &'a str {
    let tail = &text[text.find(after).expect(after)..];
    let start = tail.find(fence).expect(fence) + fence.len();
    let body = &tail[start..];
    &body[..body.find("```").expect("closing fence")]
}

/// The program of the page, line for line.
fn page_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_materials_optical::{optical, uncertain::Measured};
    let plain = optical::absorption_coefficient(0.1_f64, 1.0)?;
    let k = Measured::new(0.1_f64, 0.002)?;
    let lambda = Measured::new(1.0_f64, 0.01)?;
    let measured = optical::absorption_coefficient_u(k, lambda)?;
    println!("{plain}");
    println!("{} {}", measured.value, measured.std_dev);
    Ok(())
}

fn normalize(text: &str) -> String {
    text.lines().map(str::trim).collect::<Vec<_>>().join("\n")
}

// Given the Rust example on the page, when it runs, then it prints the text of the output block.
#[test]
fn rust_example_prints_the_output_on_the_page() {
    let page = fs::read_to_string(GUIDE).unwrap();
    let code = block(&page, "### Rust", "```rust\n");
    let source = normalize(include_str!("guide_uncertainty.rs"));
    for line in normalize(code).lines() {
        assert!(source.contains(line), "{line}");
    }
    page_example().unwrap();
    let mut out = String::new();
    let plain = absorption_coefficient(0.1_f64, 1.0).unwrap();
    out += &format!("{plain}\n");
    let k = Measured::new(0.1_f64, 0.002).unwrap();
    let lambda = Measured::new(1.0_f64, 0.01).unwrap();
    let measured = absorption_coefficient_u(k, lambda).unwrap();
    out += &format!("{} {}\n", measured.value, measured.std_dev);
    assert_eq!(plain.to_bits(), measured.value.to_bits());
    let expected = block(&page, "### Rust", "```text\n");
    assert_eq!(out, expected);
}

// Given the warning example on the page, when it runs, then it prints the warning text on the page.
#[test]
fn warning_example_prints_the_output_on_the_page() {
    let page = fs::read_to_string(GUIDE).unwrap();
    let k = Measured::new(0.003_f64, 0.002).unwrap();
    let lambda = Measured::new(1.0_f64, 0.01).unwrap();
    let r = absorption_coefficient_u(k, lambda).unwrap();
    let out = format!("{r}\n");
    assert_eq!(out, block(&page, "### A warning", "```text\n"));
}

// Given the JavaScript example on the page, when it is compared, then it is the example of its README.
#[test]
fn javascript_example_is_the_example_of_its_readme() {
    let page = fs::read_to_string(GUIDE).unwrap();
    let readme = fs::read_to_string("wasm/js/README.md").unwrap();
    for fence in ["```js\n", "```text\n"] {
        let mine = block(&page, "### JavaScript", fence);
        let theirs = block(&readme, "The plain call and the measured call side by side", fence);
        assert_eq!(normalize(mine), normalize(theirs));
    }
}
