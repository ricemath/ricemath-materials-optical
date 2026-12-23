//! Deliberate baseline writer. Run the command in `tests/plain_api_unchanged.rs`.
#[path = "../../tests/plain_api/support.rs"]
mod support;
fn main() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::write(
        root.join("tests/data/plain_api.txt"),
        support::snapshot(root)?,
    )?;
    Ok(())
}
