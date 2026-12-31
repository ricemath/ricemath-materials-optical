//! Identify generated forms whose documentation comes from the plain function.
use std::fs;
use std::path::Path;

pub(crate) fn generated_form(name: &str) -> bool {
    if !name.ends_with("_f32") && !name.ends_with("_ratio") {
        return false;
    }
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated");
    fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "rs"))
        .filter_map(|entry| fs::read_to_string(entry.path()).ok())
        .any(|source| {
            source.lines().any(|line| {
                line.strip_prefix("pub fn ")
                    .and_then(|rest| rest.split(['(', '<']).next())
                    == Some(name)
            })
        })
}
