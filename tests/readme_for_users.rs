//! Checks that README.md, the crate page on crates.io, is written for users of the crate.

const README: &str = include_str!("../README.md");

/// The byte offset of a heading line that is exactly `heading`, or `None`.
fn heading_at(heading: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == heading {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

// Given the README, when its first line is read, then it is the crate name heading.
#[test]
fn first_line_is_the_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-materials-optical"));
}

// Given the README, when the paragraph after the title is read, then it describes the calculation.
#[test]
fn introduction_describes_the_calculation() {
    let intro = README
        .split("\n\n")
        .nth(1)
        .expect("a paragraph after the title");
    assert!(
        !intro.starts_with('#'),
        "the introduction must not be a heading"
    );
    assert!(intro.contains("refractive index"), "{intro}");
    assert!(intro.contains("permittivity"), "{intro}");
}

// Given the README, when the headings are read, then Install, Example and Citations are in order.
#[test]
fn main_headings_are_in_order() {
    let install = heading_at("## Install").expect("## Install");
    let example = heading_at("## Example").expect("## Example");
    let citations = heading_at("## Citations and licence").expect("## Citations and licence");
    assert!(install < example && example < citations);
    if let Some(other) = heading_at("## Other languages") {
        assert!(
            example < other,
            "## Other languages must come after ## Example"
        );
        assert!(other < citations);
    }
}

// Given the README, when the install section is read, then it gives the cargo add command.
#[test]
fn install_section_has_cargo_add() {
    let install = heading_at("## Install").expect("## Install");
    let example = heading_at("## Example").expect("## Example");
    let section = &README[install..example];
    assert!(section.contains("cargo add ricemath-materials-optical"));
    assert!(section.contains("ricemath-materials-optical = \"0.1\""));
}

// Given the README, when it is searched, then it has no text about the work on the repository.
#[test]
fn no_repository_work_text() {
    for forbidden in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(forbidden), "README contains {forbidden:?}");
    }
}

// Given the README, when Other languages is read, then each language has a status and a link.
#[test]
fn each_language_has_a_header_status_and_link() {
    let start = heading_at("## Other languages").expect("## Other languages");
    let end = heading_at("## Citations and licence").expect("## Citations and licence");
    let section = &README[start..end];
    let mut last = 0;
    for (heading, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let at = heading_at(heading).expect(heading);
        assert!(at > start + last, "{heading} is out of order");
        last = at - start;
        let body = section[last..]
            .split_once("\n\n")
            .and_then(|(_, rest)| rest.split("\n\n").next())
            .unwrap_or_default();
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{heading}: status"
        );
        assert!(body.contains(&format!("]({document})")), "{heading}: link");
    }
}
