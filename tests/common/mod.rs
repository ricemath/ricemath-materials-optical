//! The fixture reader, the decoders and the replay helper, shared by every test file
//! (`mod common;`).
//!
//! [`replay`] runs one function over all its rows: the rows of `tests/fixtures/values.tsv`
//! (f64) or `values_f32.tsv` (f32) for a float function, and the rows of
//! `tests/fixtures/exact.tsv` for a text function (call it with `T = f64`). The rules of the
//! routes O, X and P are written in the header of each fixture file and in the doc of
//! [`replay`]. The helper collects every failed check and panics at the end with the text
//! `failed rows` and the list. `tests/replay_guard.rs` proves that the helper rejects wrong
//! results.
//!
//! A function under test is given as a closure of the arguments of the row: `a` (the float
//! arguments, slices flat; empty for an exact row) and `s` (the argument text of the row). A
//! float function returns [`Out::Values`] (one value per output: `n`; `n, dn, d2n`; the real
//! and imaginary parts of a complex result), made with [`one`], [`three`] or [`pair`]; a text
//! function returns [`Out::Text`] in the layout of `PLAN.md`, section "Fixture layout". The
//! decoders [`rows_of`], [`index`], [`unescape`] and [`hex`] read the arguments and write
//! the text of a result. Examples:
//! `|a, _| sellmeier(a[0], a[1], &common::rows_of::<_, 2>(&a[2..])).map(common::one)`,
//! `|_, s| Ok(Out::Text(common::hex(&[1.5])))`.
//!
//! Every item here is reachable from [`replay`] (it checks the decoders on a fixed probe), so
//! a test file that calls it uses them all (no dead code in any test crate).

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use ricemath_materials_optical::{Complex, Error, Float};

/// One data row of a fixture file.
#[derive(Clone, Debug)]
pub(crate) struct Row {
    /// The function name.
    pub(crate) function: String,
    /// The argument text of the row.
    pub(crate) text: String,
    /// The float arguments as `f64` (exact values of the type); empty in `exact.tsv`.
    pub(crate) args: Vec<f64>,
    /// `None`, or the expected error: `NoValue` or `InvalidInput:<name>`.
    pub(crate) error: Option<String>,
    /// Route O of a float row: the oracle value of each output (rounded to `f64`).
    pub(crate) o: Vec<f64>,
    /// The scale of the bound of each output of a float row.
    pub(crate) scale: Vec<f64>,
    /// The tolerance factor of the bound of a float row; NaN otherwise.
    pub(crate) k: f64,
    /// Route X of a float row, where the row has one.
    pub(crate) x: Option<Vec<f64>>,
    /// Route P of a float row: `up`, `down` or `-`.
    pub(crate) mono: String,
    /// The group of the monotonic check.
    pub(crate) group: String,
    /// Route O of an exact row: the value as text; empty otherwise.
    pub(crate) value: String,
}

/// Asserts a fixture invariant before extracting a decoded value.
fn checked<T: Default, E: core::fmt::Display>(
    result: Result<T, E>,
    context: impl core::fmt::Display,
) -> T {
    if let Err(error) = &result {
        assert!(result.is_ok(), "{context}: {error}");
    }
    // The assertion above rejects every error; the default cannot be returned.
    result.unwrap_or_default()
}

fn num(field: &str) -> f64 {
    checked(field.parse(), format_args!("bad number {field:?}"))
}

fn list(field: &str) -> Vec<f64> {
    if field == "-" {
        Vec::new()
    } else {
        field.split(',').map(num).collect()
    }
}

/// The name of the fixture file of the float type `T`.
pub(crate) fn file_of<T: Float>() -> &'static str {
    if T::MANTISSA_DIGITS == 53 {
        "values.tsv"
    } else {
        "values_f32.tsv"
    }
}

fn read(name: &str) -> String {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    checked(fs::read_to_string(&path), path.display())
}

fn float_row(name: &str, l: &str) -> Row {
    let f: Vec<&str> = l.split('\t').collect();
    assert_eq!(f.len(), 9, "{name}: bad row {l:?}");
    let [function, text, error, oracle, scale, k, x, mono, group] =
        checked(<[&str; 9]>::try_from(f.as_slice()), "float row columns");
    let value = error == "-";
    Row {
        function: function.to_string(),
        text: text.to_string(),
        args: list(text),
        error: (!value).then(|| error.to_string()),
        o: list(oracle),
        scale: list(scale),
        k: if value { num(k) } else { f64::NAN },
        x: (x != "-").then(|| list(x)),
        mono: mono.to_string(),
        group: group.to_string(),
        value: String::new(),
    }
}

fn exact_row(l: &str) -> Row {
    let f: Vec<&str> = l.split('\t').collect();
    assert_eq!(f.len(), 5, "exact.tsv: bad row {l:?}");
    let [function, text, error, result, x] =
        checked(<[&str; 5]>::try_from(f.as_slice()), "exact row columns");
    let value = error == "-";
    assert_eq!(x, "-", "exact.tsv: route X is not used: {l:?}");
    Row {
        function: function.to_string(),
        text: text.to_string(),
        args: Vec::new(),
        error: (!value).then(|| error.to_string()),
        o: Vec::new(),
        scale: Vec::new(),
        k: f64::NAN,
        x: None,
        mono: "-".to_string(),
        group: "-".to_string(),
        value: if value {
            result.to_string()
        } else {
            String::new()
        },
    }
}

/// Reads every data row of the float fixture file of the type `T` (the `#` lines are the
/// header).
pub(crate) fn rows<T: Float>() -> Vec<Row> {
    let name = file_of::<T>();
    let text = read(name);
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = "function\targs\terror\to\tscale\tk\tx\tmono\tgroup";
    assert_eq!(lines.next(), Some(columns), "{name}: column line");
    lines.map(|l| float_row(name, l)).collect()
}

/// Reads every data row of `exact.tsv`.
pub(crate) fn exact_rows() -> Vec<Row> {
    let text = read("exact.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\targs\terror\tvalue\tx"),
        "exact.tsv: column line"
    );
    lines.map(exact_row).collect()
}

/// The rows `[T; W]` of a flat slice (the terms or oscillators of a row).
pub(crate) fn rows_of<T: Float, const W: usize>(flat: &[T]) -> Vec<[T; W]> {
    assert_eq!(
        flat.len() % W,
        0,
        "slice of {} values in rows of {W}",
        flat.len()
    );
    flat.chunks_exact(W)
        .map(|c| {
            let mut row = [T::ZERO; W];
            row.copy_from_slice(c);
            row
        })
        .collect()
}

/// The integer before the first comma of an argument text (a formula number, a material
/// index, a buffer length).
pub(crate) fn index(s: &str) -> usize {
    let head = s.split(',').next().unwrap_or("");
    checked(head.parse(), format_args!("not an index {head:?}"))
}

/// The text of a fixture text field: `\\`, `\n`, `\t` and `\r` back to their characters.
pub(crate) fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            let escaped = chars.next();
            assert!(
                matches!(escaped, Some('n' | 't' | 'r' | '\\')),
                "bad escape {escaped:?} in {s:?}"
            );
            match escaped {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('\\') => out.push('\\'),
                _ => {} // Rejected by the assertion above.
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// The comma-separated 16 hex digits of the `f64` bits of each value.
pub(crate) fn hex(values: &[f64]) -> String {
    values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}

/// The result of a function under test.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Out<T> {
    /// The outputs of a float function, in the order of the fixture columns.
    Values(Vec<T>),
    /// The text form of the result of a text function.
    Text(String),
}

/// One float output.
pub(crate) fn one<T: Float>(v: T) -> Out<T> {
    Out::Values(vec![v])
}

/// Three float outputs (`n, dn, d2n`).
pub(crate) fn three<T: Float>(v: [T; 3]) -> Out<T> {
    Out::Values(v.to_vec())
}

/// The real and imaginary parts of a complex result.
pub(crate) fn pair<T: Float>(z: Complex<T>) -> Out<T> {
    Out::Values(vec![z.re, z.im])
}

/// Checks the decoders on a fixed probe (this keeps every decoder in use in each test crate).
fn check_decoders() {
    let r = rows_of::<f64, 2>(&[1.0, 2.0, 3.0, 4.0]);
    assert_eq!(r.len(), 2);
    assert_eq!(
        r.get(1).and_then(|row| row.first()).map(|v| v.to_bits()),
        Some(3.0_f64.to_bits())
    );
    assert_eq!(index("12,a,b"), 12);
    assert_eq!(unescape(r"a\nb\tc\\d\re"), "a\nb\tc\\d\re");
    assert_eq!(hex(&[1.0, -0.0]), "3ff0000000000000,8000000000000000");
    let kinds: [Out<f64>; 4] = [
        one(1.0),
        three([1.0, 2.0, 3.0]),
        pair(Complex::new(1.0, 2.0)),
        Out::Text("1".to_string()),
    ];
    let [one, three, pair, text] = kinds;
    assert_ne!(one, text);
    assert_ne!(three, pair);
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue` or `InvalidInput`).
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest error of route O of a float function, in units of `eps * scale + tiny` of
    /// its output (the bound is `k`); 0 for a text function.
    pub(crate) worst: f64,
}

impl Report {
    /// `(rows, error_rows, x_rows)`: the counts that a test compares with the fixture.
    pub(crate) fn counts(&self) -> (usize, usize, usize) {
        (self.rows, self.error_rows, self.x_rows)
    }
}

/// `err <= bound`, false for NaN: the form of every bound check of the helper.
fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

fn error_matches<T>(want: &str, got: &Result<Out<T>, Error>) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name),
        None => matches!(got, Err(Error::NoValue { .. })),
    }
}

/// The checks of one float value row; failures go to `failures`.
fn float_checks<T: Float>(
    r: &Row,
    y: &[f64],
    report: &mut Report,
    last: &mut HashMap<String, (f64, f64)>,
    failures: &mut Vec<String>,
    at: &str,
) {
    if y.len() != r.o.len() {
        failures.push(format!(
            "{at}: {} outputs, the fixture has {}",
            y.len(),
            r.o.len()
        ));
        return;
    }
    let mut bounds = Vec::with_capacity(y.len());
    for (i, ((&yi, &oi), &si)) in y.iter().zip(&r.o).zip(&r.scale).enumerate() {
        let unit = T::EPSILON.to_f64() * si + T::MIN_POSITIVE.to_f64();
        let bound = r.k * unit;
        bounds.push(bound);
        report.worst = report.worst.max((yi - oi).abs() / unit);
        if !within((yi - oi).abs(), bound) {
            failures.push(format!(
                "{at}: route O, output {i}: got {yi:e}, oracle {oi:e}, error {:e}, bound {bound:e}",
                (yi - oi).abs()
            ));
        }
    }
    if let Some(x) = &r.x {
        report.x_rows += 1;
        for (i, ((&yi, &xi), (&oi, &bound))) in
            y.iter().zip(x).zip(r.o.iter().zip(&bounds)).enumerate()
        {
            if !within((yi - xi).abs(), bound + (xi - oi).abs()) {
                failures.push(format!(
                    "{at}: route X, output {i}: got {yi:e}, float64 {xi:e}"
                ));
            }
        }
    }
    let sign = match r.mono.as_str() {
        "up" => 1.0,
        "down" => -1.0,
        _ => return,
    };
    let Some((&first, &bound)) = y.first().zip(bounds.first()) else {
        failures.push(format!("{at}: route P: missing first output or bound"));
        return;
    };
    if let Some(&(py, pb)) = last.get(&r.group) {
        if !within(sign * (py - first), 2.0 * bound.max(pb)) {
            failures.push(format!(
                "{at}: route P: not {}: {py:e} then {:e}",
                r.mono, first
            ));
        }
    }
    last.insert(r.group.clone(), (first, bound));
}

/// Replays every row of `function` through `f(a, s)`, in the type `T`.
///
/// - Column `error`: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
///   `Error::InvalidInput` with that name.
/// - A float row (`values.tsv` or `values_f32.tsv`), per output: route O: `|y - o| <= k *
///   (eps * scale + tiny)` (`tiny` the smallest normal value of `T`); route X: `|y - x| <=
///   bound + |x - o|` where the row has an `x`; route P, column `mono` `up` (`down`): over
///   the rows of one `group` in the order of the file, the first output takes no step down
///   (up) larger than `2 * bound` (the larger bound of the two rows).
/// - An exact row (`exact.tsv`, used when the float file has no row of `function`): route O:
///   the text equals the column `value`.
pub(crate) fn replay<T, F>(function: &str, f: F) -> Report
where
    T: Float,
    F: Fn(&[T], &str) -> Result<Out<T>, Error>,
{
    check_decoders();
    let mut all: Vec<Row> = rows::<T>()
        .into_iter()
        .filter(|r| r.function == function)
        .collect();
    let file = if all.is_empty() {
        all = exact_rows()
            .into_iter()
            .filter(|r| r.function == function)
            .collect();
        "exact.tsv"
    } else {
        file_of::<T>()
    };
    let mut report = Report::default();
    let mut failures = Vec::new();
    let mut last: HashMap<String, (f64, f64)> = HashMap::new();
    for r in &all {
        report.rows += 1;
        let at = format!("{file} {function}({})", r.text);
        let a: Vec<T> = r.args.iter().map(|&v| T::from_f64(v)).collect();
        let got = f(&a, &r.text);
        if let Some(want) = &r.error {
            report.error_rows += 1;
            if !error_matches(want, &got) {
                failures.push(format!("{at}: expected {want}, got {got:?}"));
            }
            continue;
        }
        match got {
            Ok(Out::Values(y)) if r.value.is_empty() => {
                let y: Vec<f64> = y.iter().map(|v| v.to_f64()).collect();
                float_checks::<T>(r, &y, &mut report, &mut last, &mut failures, &at);
            }
            Ok(Out::Text(s)) if !r.value.is_empty() => {
                if s != r.value {
                    failures.push(format!("{at}: route O: got {s:?}, oracle {:?}", r.value));
                }
            }
            other => failures.push(format!("{at}: wrong kind of result: {other:?}")),
        }
    }
    assert!(report.rows > 0, "{file}: no rows of {function}");
    assert!(
        failures.is_empty(),
        "{file} {function}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    report
}
