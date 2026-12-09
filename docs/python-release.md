# Release of the Python package pyrmathmaterialsoptical

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI when a tag
`py-v*` is pushed. It uses PyPI trusted publishing: there is no token and no secret.

## Version

The Python version follows the crate version: `version` in `python/pyproject.toml` equals
`version` in the root `Cargo.toml`, and `tools/gate.sh` fails when they differ. The first PyPI
release is `0.1.1`, the version of the crate, and its tag is `py-v0.1.1`.

## Steps

1. Bump `version` in `python/pyproject.toml` and in the root `Cargo.toml` to the new version,
   for example `0.1.1`.
2. Merge the change to the main branch.
3. Push the tag `py-v<version>` on the main branch, for example `py-v0.1.1`.
   The publish job stops when the tag and the `version` of `python/pyproject.toml` differ.

The Rust tag `v*` does not start this workflow.

## Trusted publisher (set up once, before the first release)

On PyPI, add a trusted publisher to the project `pyrmathmaterialsoptical` with these fields:

- PyPI project: `pyrmathmaterialsoptical`
- Owner: `ricemath`
- Repository: `ricemath-materials-optical`
- Workflow: `wheels.yml`
- Environment: `pypi`
