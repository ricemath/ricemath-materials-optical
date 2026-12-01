//! Linear interpolation of a table of n and k over the wavelength.
//!
//! Status: planned. Row `TABULATED-NK` writes this module and its test file `tests/tabulated.rs`,
//! and sets `status: implemented` in `spec/tabulated.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep the signatures exactly; the spec file holds the formulas, the input rules,
//! the citations and the routes):
//!
//! ```text
//! pub fn interpolate_nk<T: Float>(lambda: T, table: &[[T; 3]]) -> Result<Complex<T>, Error>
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
//! The rows of table are [lambda_i, n_i, k_i] (for example from crate::loader::parse_tabulated).
//! Rules, in this order: lambda P; each row [P, N, N] (name "table"); at least 2 rows ("table");
//! lambda_i strictly increasing ("table"); lambda_1 <= lambda <= lambda_last ("lambda", no
//! extrapolation).
//!
//! Method: lambda = lambda_last gives (n_last, k_last); else the first i with lambda_i <= lambda <
//! lambda_i+1: t = (lambda - lambda_i) / (lambda_i+1 - lambda_i); n = (n_i+1 - n_i).fma(t, n_i); k
//! = (k_i+1 - k_i).fma(t, k_i). Result Complex::new(n, k). A node gives its own row exactly.
//! Iterate with windows or zip, no indexing.
//! ```
//!
//! Errors and values: `crate::error::no_value(reason)` and `crate::error::finite(v)` give
//! `Error::NoValue`. Copy the docs and tests of `crate::sellmeier` (seed): each public item has a
//! doc comment with the formula, the rules and an `# Errors` section.
