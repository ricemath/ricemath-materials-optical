//! Identify generated forms whose documentation comes from the plain function.
use std::fs;
use std::path::Path;

pub(crate) fn generated_form(name: &str) -> bool {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated");
    generated_in(&folder, name)
}

pub(crate) fn generated_in(folder: &Path, name: &str) -> bool {
    if !name.ends_with("_f32") && !name.ends_with("_ratio") {
        return false;
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    // Given generated and handwritten forms, when documentation coverage is checked,
    // then only forms declared in the generated folder inherit plain documentation.
    #[test]
    fn only_generated_number_forms_inherit_documentation() {
        let root = std::env::temp_dir().join(format!("number_forms_docs_{}", std::process::id()));
        let folder = root.join("generated");
        fs::create_dir_all(&folder).unwrap();
        fs::write(
            folder.join("a.rs"),
            "pub fn alpha_f32() {}\npub fn alpha_ratio() {}\npub fn alpha() {}\n",
        )
        .unwrap();
        fs::write(
            root.join("handwritten.rs"),
            "pub fn handwritten_ratio() {}\n",
        )
        .unwrap();
        assert!(generated_in(&folder, "alpha_f32"));
        assert!(generated_in(&folder, "alpha_ratio"));
        assert!(!generated_in(&folder, "handwritten_ratio"));
        assert!(!generated_in(&folder, "alpha"));
        fs::remove_dir_all(root).unwrap();
    }
}
