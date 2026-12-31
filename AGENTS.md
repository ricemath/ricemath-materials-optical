# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, scope cuts, data rules, design points G1 to G8,
fixture layout, rows).

## 1. Sources (provenance) and data

1. Read only the sources in `PROVENANCE.md`. To add a source: check its licence, then add a row to
   `PROVENANCE.md` first.
2. Data rule (hard limit, ricemathplan file 32): the crate embeds only the 13 records of
   `src/materials.rs` (paper coefficients in the layout of the CC0 refractiveindex.info database).
   A row adds no other material data: no manufacturer datasheet (the `specs` shelf: Schott, Ohara,
   Hoya, CDGM and others), no Palik or CRC table, no NIST SRD data. A user reads such files at run
   time with `crate::loader`. Numbers in tests and docs are test numbers or the 13 records.
3. Do not read, download, run or copy the code of another optics library (refractiveindex.info
   scripts, `PyTMM`, `tmm`, `miepython`, the `scipy.special.wofz` source and others). The generator
   calls numpy and scipy for route X values only; their source is not read.
4. Write the Rust code new from the formulas in the spec and the stub doc.
5. Dependencies of the library: `libm` only. No other dependency, no dev-dependency and no other ricemath
   crate without the owner's approval. Tests may call `libm`.
   Owner exception 2026-12-25: the library may also depend on the shared number crate (alias `num_core`): the
   checked copy in `vendor/generated/num-core/`, written only by the factory import step, with
   `[patch.crates-io]` until version 0.1.3 is published, then its registry version. No other dependency.
6. Code and comments name no build box, no person other than the copyright holder and the authors of cited
   sources, and no development branch.
7. Owner decision of 2026-12-25. Use only public academic papers, government publications, and open
   source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and
   others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each
   formula and number to a source that was read; a number from memory is not a source. A free paper gives us
   the formula, not the right to copy its text, tables or figures. Write "the formula is published in ...".
   A function whose only named source is a paid standard stays in the gap list (`docs/missing-citations.txt`)
   with the reason "only a paid standard; closed by the owner's decision of 2026-12-25".

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) are made by `tools/oracle/gen_fixtures.py` from the definitions in
   `tools/oracle/formulas.py` and `tools/oracle/materials.py`. Never type a fixture value. The table
   text of the stub `src/materials.rs` is the same data as the `material` rows: type the Rust table
   from the stub doc, and the test compares it with the fixture rows bit for bit.
2. Rows may not change `tests/fixtures/`, `tools/` or `tests/common/`. If a fixture looks wrong, or a
   tolerance cannot be met with a correct method, report it in the commit message as `PLAN.md` ("Fixture
   rule for the rows") says. Do not "fix" the fixture to make a test pass.
3. `tests/fixtures/MANIFEST` holds the sha256 of each fixture file and of the generator sources.
   `tools/check_fixtures.py` (standard library, in the gate) finds a hand edit.
4. A validation route must not call the code under test. Route O and route S (mpmath) and route X
   (numpy and scipy) share no code with the crate. Route P is in the test files.
5. The fixture header names the generator, its version, the Python, mpmath, numpy and scipy versions,
   the date and the rules. The tolerance of each row is in the row. The argument layout of each
   function is in `PLAN.md`, section "Fixture layout"; the decoders are in `tests/common/mod.rs`.
6. The generator needs mpmath, numpy and scipy (the oracle environment). The gate does not run it and
   needs none of them.

## 3. One file set per row

1. A function row edits only its own module file(s) (`src/<module>.rs`), makes its own test file(s)
   (`tests/<module>.rs`) and edits its own spec file(s) (`spec/<module>.yaml`). It edits no other file:
   not `src/lib.rs`, `src/float.rs`, `src/error.rs`, `src/complex.rs`, the seed module
   `src/sellmeier.rs`, `tests/common/`, `tools/`, `README.md`, `CHANGELOG.md`, `PLAN.md` or
   `Cargo.toml`. It may call the crate-internal helpers of those files (`crate::error::check`,
   `crate::error::check_rows`, `crate::error::Rule`, `crate::error::invalid`,
   `crate::error::no_value`, `crate::error::finite`) and the public items of the crate.
2. The stub module doc gives the signatures, the input rules and the method. Keep them exactly.
3. When the functions of a spec exist, set `status: implemented` in it. `tools/check_specs.py` checks this.
4. A row adds at most 800 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no
   `#[allow]` of a lint, no `todo!()`, no `unimplemented!()`, no allocation in `src/`. Exception: the crates `capi/` (the C library) and `wasm/` (the WebAssembly module) use `unsafe` only at the C boundary and the WebAssembly boundary, each time with a `// SAFETY:` comment; the core crate keeps `#![forbid(unsafe_code)]` except with the off-by-default cargo feature `simd`, whose only `unsafe` is in `src/simd/` (one `expect(unsafe_code)` on `mod simd;`).
5. A row puts each new file in a folder (`src/`, `tests/`, `spec/`, `docs/`, `examples/`). A new file in
   the repository root is not saved by the factory. Every root file of release 0.1 is in the seed.
6a. A new public function comes with its entry in `docs/bibliography/functions.toml` and its method
   section in `docs/methods/<module>.md`, or a line in `docs/missing-citations.txt`. Run
   `python3 -I tools/bibliography.py --write`; the gate runs `--check`. See `docs/bibliography/README.md`.
6. A file that `tools/gate.sh` compares (for example `docs/validation-report.json`) is committed by the row
   that makes it.
7. Start with the failing test. A new test must fail without the code of its row.
8. Unit tests inside `src/` also run in the no_std mode: they use the `Float` trait or `libm`, not the
   float methods of `std`. Test files in `tests/` may use `std`.
9. This repository has no Python tests. Prove each criterion of a row with Rust tests.

## 4. Citation rule

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read it), `via`
   (taken from another source, named in `via`) or `none` (no source text was read).
2. Never write an equation number, page, section, table, DOI or locator that you did not read. A missing
   locator is written `missing`. In the seed every citation is `read: none`.

## 5. Lint standard v1

1. This crate follows lint standard v1 (`tools/lint/`): the lint tables of `Cargo.toml`,
   `.cargo/config.toml`, `tools/lint/clippy.toml`, `tools/lint/ruff.toml` and the checker
   `tools/lint/check_lints.py`. New code passes it. No row weakens `tools/lint/` or the lint tables.
2. An exception is an item-level `#[expect(<lint>, reason = "...")]`, never `#[allow]`. Each exception is
   counted in `tools/lint/baseline.d/` (today: `src/float.rs 1`, the f64 to f32 narrowing). A row that
   adds an exception changes its count in the same commit; the aim is an empty baseline.
3. Python files have no `# noqa`. Python exceptions are pairs in `tools/lint/ruff-baseline.toml` (today:
   `tools/lint/check_lints.py` S603, the call of ruff; `tools/oracle/gen_fixtures.py` E402, the imports
   after the `sys.path` line that `python3 -I` needs).

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio` (integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to `src/generated/` and the list to `docs/number-forms/MODULE.tsv`. Edit only the columns formula, example and reason of that list. Never edit a generated file. When you change a public function, run `--write` for its module, then `--join` when `docs/number-forms.tsv` exists.

## 6. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with warnings as errors, standard names and layout.
2. The crate is `no_std` without the default feature `std`. It allocates nothing. All float math that is
   not plain IEEE arithmetic goes through `libm` (through the `Float` trait).
3. Every public function has a spec in `spec/` with the routes O, X and P, all three tested through
   `tests/common/` and the test file of the spec.
4. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo `--offline
   --locked` and needs only cargo and python3 (standard library); ruff, gcc and node steps print SKIPPED
   when the tool is missing.
5. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other project's
   tests.
6. Do not publish, push, or create remote repositories. The owner does the first publish.
7. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.
8. The Perl dist `perl/` (Math::RiceMath::MaterialsOptical) binds the C library with FFI::Platypus (its only runtime dependency; tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.
9. The MATLAB/Octave functions (`ricemath.materialsoptical`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

10. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `MATOPTICAL`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.
11. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

12. Ada rows edit only `ada/` (the document row also `docs/ada.md` and `README.md`),
    keep the Ada gate steps green, and use `pragma Annotate (Gnatcheck, Exempt_On,
    "Rule_Name", "reason");` with a matching `Exempt_Off` for a lint exception.
    Give each recursion exception a reason. Use Ada 2022, no library dependency,
    and AUnit only for tests. Put build outputs under `target/ada`.

13. Java rows edit only `java/`, `tools/gate.sh`, the page checker and user pages.
    Use Java 22 FFM, no third-party dependency, and confined per-call arenas.
    Tests are plain Java main programs; compilation and Javadoc must have no warnings.
14. C# rows edit only `csharp/`, `tools/gate.sh`, the page checker and user pages.
    Use source-generated P/Invoke (`LibraryImport`), no third-party package, tests as a console
    program, and build output under `target/csharp`.

## 7. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, scope cuts, design points, ranges, routes, rows, later work |
| `src/float.rs`, `src/complex.rs`, `src/error.rs` | The shared API: the float trait, the complex type, the error type and the input rules (seed; rows do not edit) |
| `src/sellmeier.rs` | The seed module: formulas 1 and 2 and the derivatives; the model for a function, its docs and its tests |
| `src/<module>.rs` | One module per row; the stub doc names its row, signatures, input rules and method |
| `tests/common/` | Fixture reader and replay helper (seed; rows do not edit) |
| `tests/fixtures/` | Generated reference values (`values.tsv`, `values_f32.tsv`, `exact.tsv`) and their MANIFEST |
| `tools/oracle/` | The oracle and float mirror (mpmath), the 13 records (`materials.py`) and the fixture generator (route X with numpy and scipy) |
| `tools/lint/` | Lint standard v1 |
| `spec/` | One spec per module |
| `docs/` | Generated reports (made by rows) |

## C library error details

The last argument is caller-owned error detail storage; null is allowed.
The fixed kind, kind-name and version functions have no detail argument.
`Fault` holds a failure; `finish` writes the whole detail once and returns its code.
Write outputs once on success, then detail; on failure write only detail.
Preserve core field names; a null-pointer fault names the C argument.
Unused numeric fields and presence bits are zero; no error state is stored.

## Language folders

- `kotlin/`, `php/`, `swift/` and `vb/` each have a package, its tests, its page and its own `gate.sh`. A task of one language changes only its folder and its generator in `tools/`. The Languages lines, `tools/check_pages.py` and `tools/gate.sh` already name all four.

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.
In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal.
A task that adds a source file with new functions adds its path to tools/exact_scope.txt.
