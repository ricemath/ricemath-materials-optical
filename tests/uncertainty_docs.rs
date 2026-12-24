//! Plain-first user documentation: plain calls come first with no uncertainty terms; a later
//! section shows plain and uncertain calls and says that plain calls do not change.
use std::fs;

const PAGES: [&str; 3] = ["python/README.md", "r/README.md", "docs/python.md"];

#[test]
fn plain_calls_come_first_and_uncertainty_has_its_own_section() {
    for page in PAGES {
        let text = fs::read_to_string(page).unwrap();
        let section = text.find("## Uncertain values").expect(page);
        let before = text[..section].to_lowercase();
        for word in ["uncertain", "std_dev", "standard deviation"] {
            assert!(!before.contains(word), "{page}: {word} before the section");
        }
        let after = &text[section..];
        let end = after[3..].find("\n## ").map_or(after.len(), |n| n + 3);
        let body = &after[..end];
        assert!(
            body.contains("do not change") || body.contains("does not change"),
            "{page}"
        );
        assert!(body.contains("group_index(0.8, 1.5, -0.1)"), "{page}");
        assert!(
            body.contains("group_index(") && body.matches("group_index(").count() >= 2,
            "{page}"
        );
    }
}

#[test]
fn r_and_python_pages_show_the_plain_call_before_the_uncertain_one() {
    for page in ["python/README.md", "r/README.md"] {
        let text = fs::read_to_string(page).unwrap();
        let section = text.find("## Uncertain values").unwrap();
        let body = &text[section..];
        let plain = body.find("group_index(0.8, 1.5, -0.1)").unwrap();
        let measured = body.rfind("group_index(").unwrap();
        assert!(plain < measured, "{page}");
    }
}
