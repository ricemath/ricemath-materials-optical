//! A reader for refractiveindex.info YAML files: the first formula entry and the first tabulated n
//! or nk entry.
//!
//! The specification is in `spec/loader.yaml` and the tests are in `tests/loader.rs`.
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
//! Input rules and method (design point G4):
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

use crate::error::{Rule, check, invalid};
use crate::{Error, Float};

/// The first formula entry, with zero-padded coefficients C1 through C17.
///
/// The reader requires a formula number from 1 to 9, a positive increasing range,
/// and 1 to 17 finite coefficients. References borrow the original text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FormulaEntry<'a, T> {
    /// The refractiveindex.info formula number, 1 through 9.
    pub formula: u8,
    /// The wavelength interval in micrometres, lo < hi.
    pub range_um: [T; 2],
    /// C1 through C17, padded with zeros after the supplied coefficients.
    pub coefficients: [T; 17],
    /// The number of supplied coefficients.
    pub count: usize,
    /// The first inline REFERENCES value, borrowed from the input.
    pub references: &'a str,
}

fn lines(text: &str) -> impl Iterator<Item = &str> + Clone {
    text.split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
}

fn item_start(line: &str) -> Option<&str> {
    line.trim().strip_prefix("- type: ").map(str::trim)
}

fn item(text: &str, formula: bool) -> Result<(&str, impl Iterator<Item = &str> + Clone), Error> {
    let mut all = lines(text);
    all.find(|line| line.trim_end() == "DATA:")
        .ok_or_else(|| invalid("text", "missing DATA"))?;
    let mut data = all.take_while(|line| {
        line.is_empty() || line.starts_with(char::is_whitespace) || line.starts_with('-')
    });
    let kind = data
        .find_map(|line| {
            item_start(line).filter(|kind| {
                if formula {
                    kind.starts_with("formula ")
                } else {
                    matches!(*kind, "tabulated n" | "tabulated nk")
                }
            })
        })
        .ok_or_else(|| invalid("text", "missing matching item"))?;
    Ok((kind, data.take_while(|line| item_start(line).is_none())))
}

fn key<'a>(mut body: impl Iterator<Item = &'a str>, name: &str) -> Result<&'a str, Error> {
    body.find_map(|line| line.trim().strip_prefix(name))
        .ok_or_else(|| invalid("text", "missing key"))
}

fn numbers<const N: usize>(text: &str) -> Result<([f64; N], usize), Error> {
    let mut out = [0.0; N];
    let mut count = 0;
    for word in text.split_whitespace() {
        let slot = out
            .get_mut(count)
            .ok_or_else(|| invalid("text", "too many numbers"))?;
        let value = word
            .parse::<f64>()
            .map_err(|_| invalid("text", "bad number"))?;
        *slot = check("text", value, Rule::Finite)?;
        count += 1;
    }
    Ok((out, count))
}

fn references(text: &str) -> &str {
    let value = lines(text)
        .find_map(|line| line.strip_prefix("REFERENCES:"))
        .unwrap_or("")
        .trim();
    if value.starts_with(['|', '>']) {
        ""
    } else {
        value
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .unwrap_or(value)
    }
}

/// Reads the text of a refractiveindex.info data file and gives you its formula number,
/// wavelength range and numbers. Use it to load a material that is not built in.
///
/// Read the first formula entry using the module's YAML subset grammar.
///
/// Numbers are parsed as finite f64 values and converted to `T`; the formula
/// number must be 1 through 9, the range positive and increasing, and the
/// coefficient count 1 through 17. Remaining coefficients are zero.
///
/// # Errors
/// Returns [`Error::InvalidInput`] naming `text` for malformed or missing fields.
///
/// # Examples
/// ```
/// use ricemath_materials_optical::loader::parse_formula;
/// let text = "DATA:\n- type: formula 5\n  wavelength_range: 1 2\n  coefficients: 3\n";
/// let entry = parse_formula::<f64>(text)?;
/// assert_eq!(entry.count, 1);
/// assert_eq!(entry.coefficients[0].to_bits(), 3.0_f64.to_bits());
/// # Ok::<(), ricemath_materials_optical::Error>(())
/// ```
///
/// # Usage
///
/// Use on the text of a refractiveindex.info file that you loaded yourself; pass the
/// formula number and coefficients to [`crate::formula::evaluate`].
///
/// # How it fits
///
/// Pass the formula number and the coefficients to [`evaluate`](crate::formula::evaluate). For a
/// file with a table, use [`parse_tabulated`]. Background:
/// [YAML](https://en.wikipedia.org/wiki/YAML).
///
/// # See also
///
/// - [`parse_tabulated`]: the reader for tabulated n or nk data.
/// - [`crate::formula::evaluate`]: evaluates the parsed entry.
///
/// # References
///
/// - Method: `docs/methods/loader.md#parse_formula`.
/// - Sources: Polyanskiy, M. N. (n.d.), see-also, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).
pub fn parse_formula<T: Float>(text: &str) -> Result<FormulaEntry<'_, T>, Error> {
    let (kind, body) = item(text, true)?;
    let formula = match kind.strip_prefix("formula ").map(str::trim) {
        Some("1") => 1,
        Some("2") => 2,
        Some("3") => 3,
        Some("4") => 4,
        Some("5") => 5,
        Some("6") => 6,
        Some("7") => 7,
        Some("8") => 8,
        Some("9") => 9,
        _ => return Err(invalid("text", "bad formula number")),
    };
    let (range, n) = numbers::<2>(key(body.clone(), "wavelength_range:")?)?;
    if n != 2 || range[0] <= 0.0 || range[1] <= range[0] {
        return Err(invalid("text", "bad wavelength range"));
    }
    let (coefficients, count) = numbers::<17>(key(body, "coefficients:")?)?;
    if count == 0 {
        return Err(invalid("text", "no coefficients"));
    }
    Ok(FormulaEntry {
        formula,
        range_um: range.map(T::from_f64),
        coefficients: coefficients.map(T::from_f64),
        count,
        references: references(text),
    })
}

fn indentation(line: &str) -> usize {
    line.chars().take_while(|c| c.is_whitespace()).count()
}

fn table_rows<'a>(
    mut body: impl Iterator<Item = &'a str> + Clone,
) -> Result<impl Iterator<Item = &'a str> + Clone, Error> {
    let header = body
        .find(|line| line.trim().starts_with("data:"))
        .ok_or_else(|| invalid("text", "missing data"))?;
    let indent = indentation(header);
    Ok(body.take_while(move |line| !line.trim().is_empty() && indentation(line) > indent))
}

fn table_row(line: &str, nk: bool) -> Result<[f64; 3], Error> {
    let (row, count) = numbers::<3>(line)?;
    if count != if nk { 3 } else { 2 } {
        return Err(invalid("text", "wrong column count"));
    }
    Ok(row)
}

/// Reads the text of a data file that holds a table of wavelength, `n` and `k`. Use it to load
/// measured data for `interpolate_nk`.
///
/// Read the first tabulated n or nk item into caller-provided rows `[lambda, n, k]`.
///
/// Every row has exactly two (n) or three (nk) finite numbers. Wavelengths
/// strictly increase; at least one row is required. For n tables, k is zero.
/// The whole text is validated before any output is written.
///
/// # Errors
/// Returns [`Error::InvalidInput`] naming `text` for malformed input, including
/// missing rows or non-increasing wavelengths, or `out` for insufficient capacity.
/// Text errors take precedence over capacity errors.
///
/// # Usage
///
/// Use on the text of a refractiveindex.info file that you loaded yourself. The return
/// value is the number of rows written to `out`; pass that part to
/// [`crate::tabulated::interpolate_nk`].
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::loader::parse_tabulated;
/// let text = "DATA:\n- type: tabulated n\n  data: |\n    0.5 1.5\n    0.6 1.75\n";
/// let mut rows = [[0.0_f64; 3]; 4];
/// let count = parse_tabulated(text, &mut rows)?;
/// assert_eq!(count, 2);
/// assert_eq!(rows[1][1].to_bits(), 1.75_f64.to_bits());
/// # Ok::<(), ricemath_materials_optical::Error>(())
/// ```
///
/// # How it fits
///
/// Pass the rows to [`interpolate_nk`](crate::tabulated::interpolate_nk). For a file with a
/// formula, use [`parse_formula`]. Background:
/// [YAML](https://en.wikipedia.org/wiki/YAML).
///
/// # See also
///
/// - [`parse_formula`]: the reader for formula entries.
/// - [`crate::tabulated::interpolate_nk`]: interpolates the rows.
///
/// # References
///
/// - Method: `docs/methods/loader.md#parse_tabulated`.
/// - Sources: Polyanskiy, M. N. (n.d.), see-also, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).
pub fn parse_tabulated<T: Float>(text: &str, out: &mut [[T; 3]]) -> Result<usize, Error> {
    let (kind, body) = item(text, false)?;
    let nk = kind == "tabulated nk";
    let rows = table_rows(body)?;
    let mut previous = None;
    let mut count = 0;
    for line in rows.clone() {
        let row = table_row(line, nk)?;
        if previous.is_some_and(|last| row[0] <= last) {
            return Err(invalid("text", "wavelengths must increase"));
        }
        previous = Some(row[0]);
        count += 1;
    }
    if count == 0 {
        return Err(invalid("text", "no rows"));
    }
    if out.len() < count {
        return Err(invalid("out", "buffer too short"));
    }
    for (line, slot) in rows.zip(out.iter_mut()) {
        *slot = table_row(line, nk)?.map(T::from_f64);
    }
    Ok(count)
}
