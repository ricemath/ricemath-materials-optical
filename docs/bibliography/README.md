# Bibliography register

Every public function shows its sources and its method. Three files hold the facts, and the tool
`tools/bibliography.py` writes the rest.

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper,
  book, standard, report, dataset, web, code), `authors` (list), `title`, `year`, and when they exist
  `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`. `checked` tells where the
  publication data were checked and the date, or "no". It does not tell that the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`;
  `["Type::*"]` covers the plain accessors of a type. Keys: `kind`; `method` =
  `docs/methods/<module>.md#<heading>`; `refs` = list of `{work, locator, read, via, role}`; `note`.
  `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `role` is
  formula, algorithm, constants, range or see-also.
- `kind` is one of: published (a correlation or standard), textbook, derived (this repository derives it),
  definition (a definition or simple helper), algorithm, constants, same-as (a bulk, `_u`, `_batch`,
  `_propagate` or typed form; `of` is the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the
  equation with symbols and units, the steps that the code does, the valid range and errors, and the
  derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
  `first-gaps.txt` holds the names at the start; the gap list may only get shorter.

A function is complete when it is: definition or derived, with the definition or a full derivation from
stated starting equations in its method section; or another kind with one ref that has a locator and
`read` direct or via; or same-as a complete function. Fitted coefficients cannot be derived.

## Rules

- Use only public academic papers, government publications and open source works whose licence fits
  MIT OR Apache-2.0. A free paper gives the formula, not the right to copy its text, tables or figures.
- Write "the formula is published in ...". Never write that a paper makes a work public domain.
- Never invent a reference, a page or an equation. A work that nobody read has `read = "none"` and
  `locator = "missing"`, and its function stays in the gap list.
- A spec citation of a publication has a `work:` line with the key (or keys, separated by commas); its
  `read` may not say more than the register.
- A function whose only named source is a paid standard stays in the gap list with the reason "only a
  paid standard; closed by the owner's decision of 2026-12-25". None is in the list now.

## Tool

```sh
python3 -I tools/bibliography.py --write   # works.bib, docs/pages/bibliography.md, rustdoc, pages, README line
python3 -I tools/bibliography.py --check   # the gate runs this
python3 -I tools/bibliography.py --self-test
```
