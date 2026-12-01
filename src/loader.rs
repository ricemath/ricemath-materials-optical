//! A reader for refractiveindex.info YAML files: the first formula entry and the first tabulated n
//! or nk entry.
//!
//! Status: planned. Row `RII-YAML-READER` writes this module and its test file `tests/loader.rs`,
//! and sets `status: implemented` in `spec/loader.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep the signatures exactly; the spec file holds the formulas, the input rules,
//! the citations and the routes):
//!
//! ```text
//! pub struct FormulaEntry<'a, T> {
//!     pub formula: u8,
//!     pub range_um: [T; 2],
//!     pub coefficients: [T; 17],
//!     pub count: usize,
//!     pub references: &'a str,
//! }
//! pub fn parse_formula<T: Float>(text: &str) -> Result<FormulaEntry<'_, T>, Error>
//! pub fn parse_tabulated<T: Float>(text: &str, out: &mut [[T; 3]]) -> Result<usize, Error>
//! ```
//!
//! Input rules and method (the exact text for the row; design point G4 of `PLAN.md`):
//!
//! ```text
//! Rules are checked first, in the order of the signature, with crate::error::check and
//! crate::error::check_rows: P finite and greater than 0, N finite and not negative, F finite. An
//! error of a slice or array names the slice (terms, oscillators, c, table). A zero test is x.abs()
//! <= T::ZERO (no == on floats, no negated comparison).
//!
//! The reader takes the text of one file of the refractiveindex.info database (any shelf, also a
//! file that the user downloads from the `specs` shelf: the crate embeds no such data). It
//! allocates nothing: the references are a slice of the text. Derive Clone, Copy, Debug, PartialEq
//! for FormulaEntry and give each field a doc comment.
//!
//! Grammar (a subset of YAML). Lines are split at '\n'; one '\r' at the end of a line is removed.
//! REFERENCES: the first line that starts with `REFERENCES:` at column 0; the value is the rest of
//! the line, trimmed; a value that starts with `|` or `>` (a block) gives ""; one pair of enclosing
//! double quotes is removed; no such line gives "". DATA: the first line equal to `DATA:` after
//! trailing white space is removed. The data part ends at the first later line that is not empty,
//! does not start with white space and does not start with `-`. An item starts at a line whose
//! trimmed text starts with `- type: `; its type is the rest, trimmed; the item holds the lines up
//! to the next item start.
//!
//! parse_formula: the first item whose type starts with `formula `; the number after it, trimmed,
//! is exactly one of 1 to 9. In its lines the first line whose trimmed text starts with
//! `wavelength_range:` gives exactly 2 numbers lo hi with 0 < lo < hi, and the first line that
//! starts with `coefficients:` gives 1 to 17 numbers (count); coefficients holds them and zeros
//! after. Numbers are separated by white space, parsed with `str::parse::<f64>` and must be finite;
//! then T::from_f64.
//!
//! parse_tabulated: the first item whose type is exactly `tabulated nk` or `tabulated n`. In its
//! lines the first line whose trimmed text starts with `data:`; the data lines are the next lines
//! of the item while a line is not empty after trimming and is more indented (leading white space
//! characters) than the `data:` line. Each data line holds exactly 3 numbers (nk) or 2 numbers (n;
//! k = 0). Wavelengths strictly increasing, at least 1 row. Validate all rows first (no storage
//! needed); then, if out is long enough, write the rows to out and return their count.
//!
//! Errors: every fault of the text is InvalidInput with name "text" (no DATA line, no matching
//! item, a bad formula number, a missing key or data line, a bad or non-finite number, a wrong
//! number count, a bad range, wavelengths not increasing, no rows). A table longer than out is
//! InvalidInput "out"; text errors come first.
//!
//! Fixture layout (exact.tsv, T = f64): parse_formula value
//! `formula|count|lo,hi|c1,...,c17|references`; parse_tabulated args `<out.len()>,<text>`, value
//! `count|l1,n1,k1,...`; floats are the 16 hex digits of the f64 bits (common::hex); texts are
//! escaped (common::unescape).
//! ```
//!
//! Errors and values: `crate::error::no_value(reason)` and `crate::error::finite(v)` give
//! `Error::NoValue`. Copy the docs and tests of `crate::sellmeier` (seed): each public item has a
//! doc comment with the formula, the rules and an `# Errors` section.
