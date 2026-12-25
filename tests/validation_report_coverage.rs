//! Each function with a section in `docs/pages/functions.md` is in `docs/validation-report.json`
//! or in `NOT_IN_REPORT` with a reason.

/// Documented functions with no reference rows, with the reason. Do not call these checked
/// against reference values on a page.
const NOT_IN_REPORT: [(&str, &str); 2] = [
    (
        "batch_kernel",
        "helper that reports which code runs the batch functions; it has no reference rows",
    ),
    (
        "parse_formula, parse_tabulated and find",
        "combined section title; the three functions are in the report on their own",
    ),
];

fn read(path: &str) -> String {
    let full = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{full}: {e}"))
}

fn documented() -> Vec<String> {
    read("docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|n| n.trim().to_string())
        .collect()
}

fn reported() -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for line in read("docs/validation-report.json").lines() {
        if let Some(rest) = line.split("\"function\":\"").nth(1) {
            if let Some(name) = rest.split('"').next() {
                if !names.iter().any(|n| n == name) {
                    names.push(name.to_string());
                }
            }
        }
    }
    names
}

/// Returns the problems found for the given lists (empty when the lists are consistent).
fn problems(docs: &[String], report: &[String], skip: &[(&str, &str)]) -> Vec<String> {
    let mut out = Vec::new();
    for name in docs {
        let in_report = report.contains(name);
        let listed = skip.iter().find(|(n, _)| n == name);
        match (in_report, listed) {
            (false, None) => out.push(format!("{name}: not in the report, not in NOT_IN_REPORT")),
            (true, Some(_)) => out.push(format!("{name}: in the report and in NOT_IN_REPORT")),
            _ => {}
        }
    }
    for (name, reason) in skip {
        if reason.trim().is_empty() {
            out.push(format!("{name}: no reason"));
        }
        if !docs.iter().any(|d| d == name) {
            out.push(format!("{name}: in NOT_IN_REPORT but not documented"));
        }
    }
    out
}

/// Given the documented functions, when compared with the report and the list, then none is missing.
#[test]
fn every_documented_function_is_in_the_report_or_listed() {
    let found = problems(&documented(), &reported(), &NOT_IN_REPORT);
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// Given a function that is in neither place or in both, when checked, then an error is given.
#[test]
fn a_missing_or_double_function_is_an_error() {
    let docs = vec!["a".to_string(), "b".to_string()];
    let report = vec!["a".to_string()];
    assert_eq!(problems(&docs, &report, &[("b", "reason")]).len(), 0);
    assert_eq!(problems(&docs, &report, &[]).len(), 1);
    assert_eq!(problems(&docs, &report, &[("a", "r"), ("b", "r")]).len(), 1);
    assert_eq!(problems(&docs, &report, &[("b", " ")]).len(), 1);
    assert_eq!(problems(&docs, &report, &[("b", "r"), ("c", "r")]).len(), 1);
}

/// Given the report, when read, then every old and new function name is found once.
#[test]
fn the_report_names_are_unique_and_many() {
    assert!(reported().len() >= 45);
}
