# Worker notes: MATOPT-PYPI-VERSION-0-1-1-IN-THE-WHOLE-TREE

Plan: bump every current-version statement of this repo's packages from 0.1.0 to 0.1.1
(Cargo.toml files, own entries in every Cargo.lock, pyproject, CITATION.cff, language packages,
gate wheel name, install docs, VERSION tests). Keep 0.1.0 history text. Add a gate check that
python/pyproject.toml version equals root Cargo.toml version. Update docs/python-release.md.

- start: grep for 0.1.0 across the tree.
