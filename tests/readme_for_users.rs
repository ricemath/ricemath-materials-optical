//! Checks that README.md, the crate page on crates.io, is written for users of the crate.

#[path = "number_forms_support/mod.rs"]
mod number_forms_support;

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

// Given the README, when its start is read, then the Languages line and the description come before Install.
#[test]
fn introduction_describes_the_calculation() {
    let mut paragraphs = README.split("\n\n");
    let languages = paragraphs.nth(1).expect("the Languages line");
    assert!(
        languages.starts_with("**Languages:** [Rust]("),
        "{languages}"
    );
    let intro = paragraphs
        .next()
        .expect("a paragraph after the Languages line");
    assert!(
        heading_at("## Install").expect("## Install") > README.find(intro).expect("intro"),
        "the description must come before Install"
    );
    assert!(
        !intro.starts_with('#'),
        "the introduction must not be a heading"
    );
    assert!(intro.contains("refractive index"), "{intro}");
    assert!(intro.contains("refractiveindex.info"), "{intro}");
}

// Given the README, when the headings are read, then they are in the order of the plan.
#[test]
fn main_headings_are_in_order() {
    let mut last = 0;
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
        let at = heading_at(heading).expect(heading);
        assert!(at > last, "{heading} is out of order");
        last = at;
    }
    assert!(heading_at("## Other languages").is_none());
}

// Given the README, when it is searched, then the old status text is gone.
#[test]
fn no_unpublished_status_text() {
    assert!(!README.contains("Status: complete"));
}

// Given the README, when the release notes are read, then they have dates and the footer is last.
#[test]
fn release_notes_have_dates_and_the_footer_is_last() {
    assert!(README.contains("### 0.1.2 (2026-12-14)"));
    assert!(README.contains("### 0.1.1 (2026-12-08)"));
    assert!(README.contains("### 0.1.0 (2026-12-08)"));
    assert!(README.contains("blob/main/CHANGELOG.md"));
    assert!(README.contains("justanyone.com"));
    assert!(README.contains("Copyright (c) 2026"));
    assert!(README.contains("MIT licence"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

// Given the README, when its tables are read, then none has four or more columns.
#[test]
fn no_table_has_four_or_more_columns() {
    let mut fenced = false;
    for line in README.lines() {
        fenced ^= line.starts_with("```");
        if !fenced && line.starts_with('|') {
            assert!(line.matches(" | ").count() < 3, "wide table: {line}");
        }
    }
}

// Given the README, when its Rust blocks are measured, then no line is over 72 characters.
#[test]
fn rust_lines_fit_a_narrow_column() {
    for block in README.split("\n```rust").skip(1) {
        let body = block.split("\n```").next().unwrap_or_default();
        for line in body.lines().skip(1) {
            assert!(line.chars().count() <= 72, "long line: {line}");
        }
    }
}

// Given the README, when each function is searched, then its section has all the parts.
#[test]
fn each_function_has_a_full_section() {
    let lib = include_str!("../src/lib.rs");
    let mut count = 0;
    for statement in lib.split("pub use ").skip(1) {
        let statement = statement.split(';').next().unwrap_or_default();
        let Some((_, names)) = statement.split_once("::{") else {
            continue;
        };
        for name in names.trim_end_matches('}').split(',').map(str::trim) {
            if !name.starts_with(char::is_lowercase)
                || number_forms_support::generated_form(env!("CARGO_MANIFEST_DIR"), name)
            {
                continue;
            }
            count += 1;
            let at = heading_at(&format!("### `{name}`")).expect(name);
            let section = README[at + 1..].split("\n### ").next().unwrap_or_default();
            for part in [
                "- **In plain words:**",
                "- **Call:**",
                "- **Inputs:**",
                "- **Result:**",
                "- **Errors:**",
                "- **Example:**",
                "- **Method:**",
            ] {
                assert!(section.contains(part), "{name}: {part}");
            }
            let inputs = section.split("- **Inputs:**").nth(1).unwrap_or_default();
            let inputs = inputs.split("- **Result:**").next().unwrap_or_default();
            let mut items = inputs.lines().filter(|l| l.starts_with("  - ")).peekable();
            assert!(items.peek().is_some(), "{name}: no input items");
            for item in items {
                for fact in [": type ", "; unit: ", " Limits: "] {
                    assert!(item.contains(fact), "{name}: {fact:?} not in {item}");
                }
            }
        }
    }
    assert!(count >= 28, "only {count} functions found");
    for name in ["brendel_bormann", "photon_energy_ev", "abbe_number"] {
        assert!(heading_at(&format!("### `{name}`")).is_some(), "{name}");
    }
}

// Given the README, when the install section is read, then it gives the cargo add command.
#[test]
fn install_section_has_cargo_add() {
    let install = heading_at("## Install").expect("## Install");
    let example = heading_at("## Quick start").expect("## Quick start");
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
